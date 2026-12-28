# CLAUDE.md

Blog written fully in Rust: Leptos (CSR, WebAssembly) compiled with Trunk. No Node.js anywhere.

## Commands

```bash
make help                  # list all targets
make dev                   # dev server on http://localhost:3000 (hot reload on file change)
make build                 # production build -> dist/ (uses SITE_URL env, default http://localhost:3000)
make check                 # fast compile check (cargo check --target wasm32-unknown-unknown)
make fmt                   # cargo fmt --all
make fix                   # format -> clippy --fix -> re-format -> strict clippy -> security audit (edits files)
make lint                  # read-only CI gate: fmt --check + clippy -D warnings + security audit
make audit                 # cargo audit --deny warnings (vulnerable/unmaintained/yanked crates in Cargo.lock)
make outdated              # scripts/check-updates.sh: advisories + outdated crates + outdated pinned tool versions (needs `gh`)
make ci                    # lint + audit + production build
make image                 # build docker image (IMAGE/TAG/SITE_URL overridable)
make clean                 # cargo clean + remove dist/
```

**Run `make fix` before committing**, and `make lint` to verify without touching files. CI runs the fmt + clippy parts of `make lint` (not the audit).

Toolchain: Rust 1.99+ (edition 2024, `rust-version` in `Cargo.toml`) with the `wasm32-unknown-unknown` target, plus the `trunk` binary (0.22.x; CI and the Dockerfile pin 0.22.3). `make audit` needs `cargo install cargo-audit --locked`. Trunk downloads Tailwind CSS v4 and wasm-bindgen automatically (Tailwind pinned in `Trunk.toml`, wasm-bindgen via `Cargo.lock`). Leptos stays on 0.8 (0.9 is only a release candidate); YAML frontmatter is parsed in `build.rs` by `yaml-rust2` (pure safe Rust; `serde_yaml`/`serde_yaml_ng` drag in the unmaintained `unsafe-libyaml`).

## Architecture

- **Posts are compiled in.** `build.rs` parses YAML frontmatter from `content/blog/*.mdx`, generates `$OUT_DIR/posts_gen.rs` (included by `src/posts.rs`), and writes `static/sitemap.xml`, `static/robots.txt`, and `static/feed.xml` (RSS 2.0) using the `SITE_URL` env var. Adding a post = drop an `.mdx` file in `content/blog/` and rebuild. The generated static files are gitignored — never edit them by hand, and always run the build (or `cargo check`) before `trunk build` so they're fresh (trunk copies assets in parallel with the cargo build; `make build` and the Dockerfile already do this). `build.rs` only rewrites a generated file when its content changed and declares them as `rerun-if-changed`, so a missing file triggers regeneration (needed for Docker cache mounts) without causing rebuild loops — keep both properties if you touch it. Posts without valid frontmatter are skipped with a `cargo:warning`. A leading `# H1` in a post body is dropped at render time (the page supplies the `<h1>`).
- `src/main.rs` — structural router (`/`, `/blog`, `/blog/:slug`, 404 via `<Routes fallback>`) and app shell (`<Router><Layout>…</Layout></Router>`).
- `src/config.rs` — site-level constants only (`SITE_NAME`, `SITE_TAGLINE`). No personal/resume content. Edit copy here, not in `pages/home.rs`.
- `src/meta.rs` — runtime SEO: per-route title, description, canonical, Open Graph/Twitter tags, `article:*` times. Every page sets its meta in an `Effect::new` hook (pure web-sys, framework-agnostic).
- `src/markdown.rs` — pulldown-cmark → HTML `String` plus h2/h3 anchors for the table of contents, injected at the call site via the Leptos `inner_html=` attribute. Element styling comes from `.markdown-body` rules in `styles/globals.css`, not per-element classes.
- Syntax highlighting: highlight.js loaded from CDN in `index.html` (SRI-pinned); `meta::highlight_code_blocks()` re-runs it from an `Effect` keyed on the post body's `NodeRef` (so it fires once the markdown is mounted, not on the route signal).
- `index.html` is the Trunk entry: Tailwind input, copied static assets (`robots.txt`, `sitemap.xml`, `.htaccess`, `static/images/`), fonts (Bricolage Grotesque display, JetBrains Mono).

## Conventions & gotchas

- Tailwind v4 scans `src/` and `index.html` via `@source` in `styles/globals.css` — utility classes inside `view!` string literals are picked up. Custom classes (`container-responsive`, `page-title`, `btn`, `tag`, `post-row`, `rise`, …) are plain CSS in `globals.css`, inside `@layer components` so utilities can override them. Post lists share `components/post_list.rs`; the home page XOR widget is `components/xor.rs`.
- Leptos 0.8 (CSR): `#[component] fn X(...) -> impl IntoView` + the `view!` macro. Links use `<A href=…>`; active state via `use_location`, route params via `use_params_map`. Dynamic classes use a reactive closure (`attr:class=move || format!(…)`); on components, extra HTML attributes need the `attr:` prefix. Conditional markup: `cond.then(|| view!{…})` or `move || if … { a.into_any() } else { b.into_any() }`.
- Security/maintenance: `.cargo/audit.toml` lists accepted RustSec advisories — currently only `paste` (compile-time proc-macro inside Leptos 0.8), each entry needs a written reason and should be deleted once fixable. `.github/workflows/maintenance.yml` runs on the 1st of each month (and manually): `scripts/check-updates.sh` (advisories, `cargo update --dry-run`, pinned Rust/Trunk/static-web-server/Tailwind/highlight.js vs latest) opens/updates a `maintenance`-labelled GitHub issue when something needs attention, and a second job runs `cargo update` + clippy to prove the latest dependencies still build. Dependabot (`.github/dependabot.yml`) batches monthly cargo + GitHub Actions bumps. Third-party actions (anything not `actions/*`) are pinned to full commit SHAs with the tag in a trailing comment — keep it that way; `dtolnay/rust-toolchain` then needs an explicit `toolchain:` input. The maintenance workflow keeps `issues: write` in a job that runs no third-party code. When bumping a pinned version, change every place `scripts/check-updates.sh` reads (Dockerfile ARGs, `ci.yml` `TRUNK_VERSION`, `Trunk.toml`, `index.html`). Post markdown may contain raw HTML (pulldown-cmark passes it through into `inner_html`) — posts are trusted repo content; never render user-supplied markdown with `markdown::to_html`. No CSP is set (inline Trunk boot script + CDN highlight.js/fonts); baseline headers come from `docker/sws.toml` and `static/.htaccess`.
- Mobile/a11y: pages use `container-responsive` for gutters (don't add another `px-*` inside it). The layout wrapper uses `overflow-x-clip` — never `overflow-x-hidden`, which breaks the sticky header. Use `min-h-dvh`, not `min-h-screen`. The header has no mobile menu (two links fit on any width); a skip link targets `#main`. Tables/code blocks scroll horizontally inside `.markdown-body`.
- Design system: bg `#0f0f0f`, cards `#141414`/border `#262626`, single cyan accent `#1ea6d5`. Clean, readable blog layout (not a terminal). Keep it dark, accent-restrained, responsive; `.rise` adds a subtle staggered page-load fade (respects `prefers-reduced-motion`).
- CI (`.github/workflows/ci.yml`) runs `lint` first (`cargo fmt --check` + `clippy -D warnings`, both covered by `make lint` / `make fix`); then, on branches/PRs, a site `build` check, or, on a `vX.Y.Z` tag, the Docker image for linux/amd64+arm64 pushed to GHCR. The image is never built for ordinary commits, and never if lint failed. Pushing a tag `vX.Y.Z` builds and publishes a Docker image tagged `X.Y.Z` to GHCR.
- Deploy target is static hosting (cPanel/Apache): upload `dist/`; `.htaccess` handles SPA fallback. The Docker image is an alternative (`make image`): the builder stage runs on `$BUILDPLATFORM` (no QEMU for multi-arch; Rust/Trunk versions are `ARG`s at the top, Trunk is checksum-verified), and a `static-web-server` (tiny scratch-based Rust static server, final image ~13 MB, runs as non-root 65534, `/health` enabled, security headers from `docker/sws.toml`) serves `dist/` over plain HTTP on port 80, typically behind a reverse proxy (HAProxy) that terminates TLS. SPA fallback, compression, cache headers, and CORS are all set via `SERVER_*` env vars baked into the Dockerfile — notably `SERVER_CORS_ALLOW_ORIGINS` (comma-separated origin list, defaults to `*`); override any of them at run time with `docker run -e`. No docker-compose — run the image directly. `SITE_URL` (build-time, single canonical domain) is baked into canonical tags / sitemap.xml / feed.xml, so it's single-valued; serving on multiple domains is a CORS concern, not a build concern.
