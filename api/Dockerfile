FROM rust:1-slim-trixie AS builder

WORKDIR /src

RUN apt-get update && apt-get install -y --no-install-recommends \
    libpq-dev \
    pkg-config \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Cache dependencies separately from app code.
COPY Cargo.toml Cargo.lock build.rs ./
RUN mkdir -p src migrations && \
    echo "pub fn dummy() {}" > src/lib.rs && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release --locked --bin agriculture-api && \
    rm -rf src migrations

COPY src ./src
COPY migrations ./migrations
RUN touch src/lib.rs src/main.rs && \
    cargo build --release --locked --bin agriculture-api && \
    strip target/release/agriculture-api && \
    cp target/release/agriculture-api /agriculture-api

FROM debian:trixie-slim AS runner

RUN apt-get update && apt-get install -y --no-install-recommends \
    libpq5 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 1001 --user-group --no-create-home --shell /usr/sbin/nologin agri

COPY --from=builder /agriculture-api /usr/local/bin/agriculture-api

USER agri
ENV PORT=8080 \
    RUST_LOG=info
EXPOSE 8080

CMD ["agriculture-api"]
