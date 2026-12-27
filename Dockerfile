# syntax=docker/dockerfile:1

# --- Stage 1: Build Pure-Rust Axum + SQLx API server ---
FROM rust:1-bookworm AS builder

WORKDIR /src

# Cache workspace dependencies cleanly
COPY Cargo.toml Cargo.lock ./
COPY crates/taskia-shared/Cargo.toml crates/taskia-shared/Cargo.toml
COPY crates/taskia-server/Cargo.toml crates/taskia-server/Cargo.toml
COPY crates/taskia-web/Cargo.toml crates/taskia-web/Cargo.toml

RUN mkdir -p crates/taskia-shared/src crates/taskia-server/src crates/taskia-web/src \
    && echo "pub fn _stub() {}" > crates/taskia-shared/src/lib.rs \
    && echo "pub fn _stub() {}" > crates/taskia-server/src/lib.rs \
    && echo "fn main() {}" > crates/taskia-server/src/main.rs \
    && echo "fn main() {}" > crates/taskia-web/src/main.rs \
    && cargo build --release -p taskia-server \
    && rm -rf crates/taskia-shared/src crates/taskia-server/src crates/taskia-web/src \
    && rm -f target/release/taskia-server target/release/deps/libtaskia_* target/release/deps/taskia_*

# Build real application binary
COPY crates/taskia-shared crates/taskia-shared
COPY crates/taskia-server crates/taskia-server
RUN mkdir -p crates/taskia-web/src && echo "fn main() {}" > crates/taskia-web/src/main.rs \
    && touch crates/taskia-shared/src/lib.rs crates/taskia-server/src/lib.rs crates/taskia-server/src/main.rs \
    && cargo build --release -p taskia-server --locked

# --- Stage 2: Minimal hardened runtime ---
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 taskia

WORKDIR /app

COPY --from=builder /src/target/release/taskia-server /app/taskia-server
COPY data/taskia.db /app/data/taskia.db

RUN chown -R taskia:taskia /app

USER taskia

ENV TASKIA_HOST=0.0.0.0 \
    PORT=8000 \
    DATABASE_URL=sqlite:///app/data/taskia.db?mode=rwc \
    RUST_LOG=taskia_server=info,tower_http=info

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${PORT:-8000}/api/health/" || exit 1

CMD ["/app/taskia-server"]
