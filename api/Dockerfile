# syntax=docker/dockerfile:1.7
# Rust API (`agriculture-api`; the worker is `agriculture-api worker`).
# Build: dependencies compile once into a cached layer; registry and target dir are cache
# mounts, so source changes rebuild only this crate. Runtime: slim Debian with libpq only.

# ---- build ------------------------------------------------------------------
FROM rust:1.100-trixie AS builder
WORKDIR /src

RUN apt-get update \
    && apt-get install -y --no-install-recommends libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# Dependencies first (cached until Cargo.toml / Cargo.lock change).
COPY Cargo.toml Cargo.lock build.rs ./
RUN mkdir src && echo "pub fn dummy() {}" > src/lib.rs && echo "fn main() {}" > src/main.rs
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --bin agriculture-api

# Real sources (migrations are embedded at compile time).
COPY src ./src
COPY migrations ./migrations
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    touch src/lib.rs src/main.rs \
    && cargo build --release --locked --bin agriculture-api \
    && cp target/release/agriculture-api /agriculture-api

# ---- runtime ----------------------------------------------------------------
FROM debian:trixie-slim AS runner

RUN apt-get update \
    && apt-get install -y --no-install-recommends libpq5 ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 1001 --user-group --no-create-home --shell /usr/sbin/nologin agri

COPY --from=builder /agriculture-api /usr/local/bin/agriculture-api

USER agri
ENV PORT=8080 \
    RUST_LOG=info
EXPOSE 8080

HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
    CMD ["agriculture-api", "healthcheck"]

CMD ["agriculture-api"]
