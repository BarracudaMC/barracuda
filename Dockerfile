# syntax=docker/dockerfile:1.7
# Barracuda server image — multi-stage, reproducible, non-root.
# Base images are pinned to immutable version tags; pin by digest in production
# (e.g. `rust:1.83-slim-bookworm@sha256:<digest>`).

# ---- stage 1: build the Rust engine (links the C core via build.rs) ----
FROM rust:1.89-slim-bookworm AS rust-build
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential cmake ninja-build pkg-config libzstd-dev liblua5.1-0-dev lua5.1 ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY native ./native
RUN cargo build --workspace --release --locked

# ---- stage 2: build the Java launcher (fat jar, no committed binaries) ----
FROM gradle:8.5-jdk17 AS java-build
WORKDIR /src
COPY launcher ./launcher
# The fat jar bundles the native engine at the JNA resource path, so the
# freshly built cdylib must be present before gradle runs.
COPY --from=rust-build /src/target/release/libengine.so /src/target/release/libengine.so
RUN gradle -p launcher build --no-daemon

# ---- stage 3: runtime ----
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
        libzstd1 ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home barracuda
WORKDIR /app
COPY --from=rust-build /src/target/release/barracuda /app/barracuda
COPY --from=java-build /src/launcher/build/libs/server.jar /app/server.jar
COPY plugins /app/plugins
COPY web /app/web
COPY server.example.toml /app/server.toml
RUN mkdir -p /app/world /app/logs && chown -R barracuda:barracuda /app
USER barracuda
EXPOSE 25565/tcp
ENV BARRACUDA_BIND=0.0.0.0:25565 \
    BARRACUDA_CONFIG=/app/server.toml \
    RUST_LOG=info
ENTRYPOINT ["/app/barracuda"]