#!/usr/bin/env bash
# Maintenance check: do we need to update the repo, and is anything unsafe?
#
# Used by `make outdated` and by .github/workflows/maintenance.yml (monthly).
# Writes a Markdown report to $1 (default: maintenance-report.md) and exits 1 if
# anything needs attention, 0 if everything is current.
#
# Needs: cargo, cargo-audit (cargo install cargo-audit --locked), rustup, gh
# (authenticated; in CI set GH_TOKEN).
set -uo pipefail

cd "$(dirname "$0")/.."
REPORT="${1:-maintenance-report.md}"
FINDINGS=0

: >"$REPORT"
say() { printf '%s\n' "$*" >>"$REPORT"; }
finding() { FINDINGS=$((FINDINGS + 1)); }
strip_v() { printf '%s' "${1#v}"; }

say "# Maintenance report"
say ""
say "_Generated $(date -u +%Y-%m-%dT%H:%MZ)_"
say ""

# --- 1. Security advisories ---------------------------------------------------
say "## Security advisories (RustSec)"
if ! command -v cargo-audit >/dev/null 2>&1; then
  say "- ⚠️ \`cargo-audit\` is not installed; skipped (\`cargo install cargo-audit --locked\`)."
  finding
else
  # --deny warnings: unmaintained/yanked crates fail too. Accepted advisories are
  # listed, with reasons, in .cargo/audit.toml.
  if audit_out=$(cargo audit --deny warnings 2>&1); then
    say "- ✅ No vulnerabilities, unmaintained or yanked crates in \`Cargo.lock\`."
  else
    finding
    say "- ❌ \`cargo audit\` reported problems:"
    say ""
    say '```'
    say "$(printf '%s\n' "$audit_out" | tail -n 60)"
    say '```'
  fi
fi
say ""

# --- 2. Dependency updates ----------------------------------------------------
say "## Cargo dependencies"
update_out=$(cargo update --dry-run --verbose 2>&1 || true)
compatible=$(printf '%s\n' "$update_out" | grep -cE '^\s+Updating [A-Za-z0-9_.-]+ v' || true)
if [ "$compatible" -gt 0 ]; then
  finding
  say "- ⬆️ $compatible crates have semver-compatible updates. Run \`cargo update\`, then \`make fix\`."
else
  say "- ✅ \`Cargo.lock\` is up to date with all semver-compatible versions."
fi

# Newer *incompatible* versions of the crates we depend on directly.
PY=$(command -v python3 || command -v python || true)
direct=$(cargo metadata --format-version 1 --no-deps 2>/dev/null |
  "$PY" -c 'import json,sys; m=json.load(sys.stdin); print(" ".join(d["name"] for p in m["packages"] for d in p["dependencies"]))' 2>/dev/null || true)
major=""
for dep in $direct; do
  line=$(printf '%s\n' "$update_out" | grep -E "^\s+Unchanged $dep v.*\(available: " | head -n1 || true)
  [ -n "$line" ] && major="$major\n- \`$(printf '%s' "$line" | sed -E 's/^\s+Unchanged //')\`"
done
if [ -n "$major" ]; then
  finding
  say "- ⬆️ Direct dependencies with a newer, semver-incompatible release (needs a manual bump in \`Cargo.toml\`):"
  say "$(printf '%b' "$major")"
fi
say ""

# --- 3. Pinned tool / toolchain versions -------------------------------------
say "## Pinned versions"
say ""
say "| Component | Pinned | Latest | Status |"
say "|---|---|---|---|"

row() { # name pinned latest
  local name="$1" pinned latest status
  pinned="$(strip_v "$2")"
  latest="$(strip_v "$3")"
  if [ -z "$latest" ]; then
    status="⚠️ could not determine"
  elif [ "$pinned" = "$latest" ]; then
    status="✅"
  else
    status="⬆️ update"
    finding
  fi
  say "| $name | \`${pinned:-?}\` | \`${latest:-?}\` | $status |"
}

gh_latest() { gh api "repos/$1/releases/latest" --jq .tag_name 2>/dev/null || true; }

dockerfile_arg() { sed -nE "s/^ARG $1=(.*)$/\1/p" Dockerfile | head -n1; }

rust_latest=$(rustup run stable rustc --version 2>/dev/null | awk '{print $2}')
row "Rust (Dockerfile RUST_VERSION)" "$(dockerfile_arg RUST_VERSION)" "$rust_latest"

trunk_latest=$(gh_latest trunk-rs/trunk)
row "Trunk (Dockerfile)" "$(dockerfile_arg TRUNK_VERSION)" "$trunk_latest"
row "Trunk (CI)" "$(sed -nE 's/^\s*TRUNK_VERSION:\s*(.*)$/\1/p' .github/workflows/ci.yml | head -n1)" "$trunk_latest"

row "static-web-server (Dockerfile)" "$(dockerfile_arg SWS_VERSION)" "$(gh_latest static-web-server/static-web-server)"
row "Tailwind CSS (Trunk.toml)" "$(sed -nE 's/^tailwindcss\s*=\s*"(.*)"/\1/p' Trunk.toml | head -n1)" "$(gh_latest tailwindlabs/tailwindcss)"
row "highlight.js (index.html)" "$(sed -nE 's#.*highlight\.js/([0-9.]+)/highlight\.min\.js.*#\1#p' index.html | head -n1)" "$(gh_latest highlightjs/highlight.js)"
say ""

say "_GitHub Actions versions are tracked by Dependabot (.github/dependabot.yml)._"

if [ "$FINDINGS" -gt 0 ]; then
  say ""
  say "**$FINDINGS item(s) need attention.** Update, run \`make fix\`, and push."
  echo "Maintenance: $FINDINGS item(s) need attention — see $REPORT" >&2
  cat "$REPORT"
  exit 1
fi

say ""
say "Everything is up to date."
cat "$REPORT"
