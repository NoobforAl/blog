# syntax=docker/dockerfile:1
#
# Stage 1 builds the static site with Trunk; stage 2 serves it with
# static-web-server on a scratch base (no shell, no package manager, runs as a
# non-root user). Override versions with `--build-arg`.

ARG RUST_VERSION=1.100.1
ARG TRUNK_VERSION=0.22.3
ARG SWS_VERSION=2.44.4

# ---- builder ---------------------------------------------------------------
# The output (HTML/JS/WASM/CSS) is architecture independent, so always build on
# the builder's native platform: multi-arch images need no QEMU emulation.
FROM --platform=$BUILDPLATFORM rust:${RUST_VERSION}-slim-bookworm AS builder

ARG TRUNK_VERSION
ARG BUILDARCH

RUN rustup target add wasm32-unknown-unknown

# Pinned, checksum-verified, statically linked (musl) Trunk binary.
RUN set -eux; \
    apt-get update; \
    apt-get install -y --no-install-recommends curl; \
    rm -rf /var/lib/apt/lists/*; \
    case "${BUILDARCH}" in \
        amd64) arch=x86_64 ;; \
        arm64) arch=aarch64 ;; \
        *) echo "unsupported build arch: ${BUILDARCH}" >&2; exit 1 ;; \
    esac; \
    file="trunk-${arch}-unknown-linux-musl.tar.gz"; \
    url="https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}"; \
    curl -fsSL -o "/tmp/${file}" "${url}/${file}"; \
    curl -fsSL -o "/tmp/${file}.sha256" "${url}/${file}.sha256"; \
    echo "$(cat "/tmp/${file}.sha256")  /tmp/${file}" | sha256sum -c -; \
    tar -xzf "/tmp/${file}" -C /usr/local/bin trunk; \
    rm -f /tmp/trunk-*; \
    trunk --version

WORKDIR /app
COPY . .

# Baked into canonical tags, sitemap.xml, robots.txt and feed.xml.
ARG SITE_URL=http://localhost:3000
ENV SITE_URL=${SITE_URL}

# Cache mounts: cargo registry + git index, build artifacts, and Trunk's tool
# downloads (tailwindcss, wasm-bindgen, wasm-opt) survive across builds.
# Trunk's pre_build hook (Trunk.toml) runs build.rs before the asset pipeline so
# the generated static/sitemap.xml, robots.txt and feed.xml land in dist/.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    --mount=type=cache,target=/root/.cache/trunk \
    trunk build --release

# ---- runtime ---------------------------------------------------------------
FROM joseluisq/static-web-server:${SWS_VERSION} AS runtime

# Own the content as the unprivileged user the server runs as (65534 = nobody).
COPY --from=builder --chown=65534:65534 /app/dist /public
COPY --chown=65534:65534 docker/sws.toml /etc/sws.toml

# Serves /public over plain HTTP on port 80 (put a reverse proxy in front of it
# to terminate TLS). Docker >= 20.10 lets non-root users bind port 80; if your
# runtime does not, set SERVER_PORT=8080 and publish that port instead.
#
# CORS defaults to any origin (fine for a public static blog / RSS feed). To
# restrict it, override SERVER_CORS_ALLOW_ORIGINS at run time with a
# comma-separated list, e.g.
#   -e SERVER_CORS_ALLOW_ORIGINS="https://example.com,https://www.example.com"
#
# SERVER_HEALTH exposes GET /health for reverse-proxy / orchestrator probes (the
# scratch image has no shell or curl, so a Docker HEALTHCHECK is not possible).
ENV SERVER_ROOT=/public \
    SERVER_PORT=80 \
    SERVER_CONFIG_FILE=/etc/sws.toml \
    SERVER_FALLBACK_PAGE=/public/index.html \
    SERVER_COMPRESSION=true \
    SERVER_CACHE_CONTROL_HEADERS=true \
    SERVER_HEALTH=true \
    SERVER_CORS_ALLOW_ORIGINS=* \
    SERVER_CORS_ALLOW_HEADERS="origin, content-type, accept, range" \
    SERVER_CORS_EXPOSE_HEADERS="content-length, content-range"

USER 65534:65534

EXPOSE 80

ARG SWS_VERSION
LABEL org.opencontainers.image.title="blog" \
      org.opencontainers.image.description="Leptos/WebAssembly blog served by static-web-server" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.base.name="docker.io/joseluisq/static-web-server:${SWS_VERSION}"
