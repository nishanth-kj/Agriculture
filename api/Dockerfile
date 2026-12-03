# ==============================================================================
# Multi-stage cached Dockerfile for the Agriculture Rust API and worker-service
# (same pattern as Post-Board: dependency layer cached separately from sources)
# ==============================================================================

# ------------------------------------------------------------------------------
# Stage 1: build release binaries
# ------------------------------------------------------------------------------
FROM rust:1.85-bookworm AS builder

WORKDIR /usr/src/api

RUN apt-get update && apt-get install -y --no-install-recommends \
    libpq-dev pkg-config ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# 1. Manifests + dummy sources so external dependencies compile into a cached layer
COPY Cargo.toml Cargo.lock build.rs ./
RUN mkdir -p src && \
    echo "pub fn dummy() {}" > src/lib.rs && \
    echo "fn main() {}" > src/main.rs && \
    mkdir -p src/bin && echo "fn main() {}" > src/bin/worker_service.rs

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --bin agriculture-api --bin worker-service && \
    rm -rf target/release/deps/agriculture_api* \
           target/release/deps/agriculture-api* \
           target/release/deps/worker_service* \
           target/release/agriculture-api* \
           target/release/worker-service*

# 2. Real sources (migrations are embedded into the binaries at compile time)
COPY src ./src
COPY migrations ./migrations

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --bin agriculture-api --bin worker-service

# ------------------------------------------------------------------------------
# Stage 2: minimal runtime
# ------------------------------------------------------------------------------
FROM debian:bookworm-slim AS runner

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    libpq5 ca-certificates tzdata curl \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd -g 1001 agri && useradd -u 1001 -g agri -s /bin/false -m agri

COPY --from=builder /usr/src/api/target/release/agriculture-api /app/agriculture-api
COPY --from=builder /usr/src/api/target/release/worker-service /app/worker-service

USER agri

ENV PORT=4000 \
    RUST_LOG=info

EXPOSE 4000

HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
    CMD curl -fsS http://localhost:${PORT}/health/live || exit 1

CMD ["/app/agriculture-api"]
