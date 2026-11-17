# Optional overrides from .env (see .env.example)
-include .env

IMAGE    ?= blog
TAG      ?= $(or $(shell git describe --tags --abbrev=0 2>/dev/null | sed 's/^v//'),latest)
SITE_URL ?= http://localhost:3000

WASM_TARGET := wasm32-unknown-unknown

.DEFAULT_GOAL := help
.PHONY: help dev build check fmt lint audit outdated fix ci image clean

help: ## Show this help
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z_-]+:.*## / {printf "  \033[36m%-8s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

dev: ## Dev server with hot reload on http://localhost:3000
	trunk serve

# Trunk's pre_build hook (see Trunk.toml) runs build.rs first so the generated
# sitemap/robots/feed are copied into dist/.
build: ## Production build -> dist/ (uses SITE_URL)
	SITE_URL=$(SITE_URL) trunk build --release

check: ## Fast compile check (no codegen)
	cargo check --target $(WASM_TARGET)

fmt: ## Format all Rust code
	cargo fmt --all

# Read-only: exactly what CI runs, plus the dependency audit. Never edits files.
lint: ## Check formatting + clippy (-D warnings) + security audit, without changing files
	cargo fmt --all -- --check
	cargo clippy --target $(WASM_TARGET) --all-targets -- -D warnings
	$(MAKE) --no-print-directory audit

# cargo-audit checks Cargo.lock against the RustSec advisory database
# (vulnerable, unmaintained and yanked crates; --deny warnings makes the last two
# fail too). Accepted advisories live in .cargo/audit.toml, each with a reason.
# Install once: cargo install cargo-audit --locked
audit: ## Scan dependencies for vulnerable/unmaintained crates (RustSec / cargo-audit)
	@command -v cargo-audit >/dev/null 2>&1 || { echo "cargo-audit not found. Install: cargo install cargo-audit --locked" >&2; exit 1; }
	cargo audit --deny warnings

# Same script the monthly GitHub workflow runs (needs `gh` logged in).
outdated: ## Report advisories and outdated crates / pinned tool versions
	bash scripts/check-updates.sh

# One-shot "make my tree clean": rewrite what can be rewritten automatically,
# then fail loudly on whatever still needs a human.
#   1. format everything
#   2. apply clippy's machine-applicable fixes
#   3. re-format (clippy --fix can leave code unformatted)
#   4. strict clippy pass (-D warnings), the same gate as CI
#   5. dependency security audit
fix: ## Format, auto-fix lints, then lint strictly and run the security audit
	cargo fmt --all
	cargo clippy --fix --allow-dirty --allow-staged --target $(WASM_TARGET) --all-targets
	cargo fmt --all
	cargo clippy --target $(WASM_TARGET) --all-targets -- -D warnings
	$(MAKE) --no-print-directory audit

ci: lint build ## Everything CI runs: lint + audit + production build

image: ## Build the Docker image (IMAGE:TAG, defaults blog:<latest-git-tag>)
	docker build --build-arg SITE_URL=$(SITE_URL) -t $(IMAGE):$(TAG) .

clean: ## Remove build artifacts (target/ and dist/)
	cargo clean
	rm -rf dist
