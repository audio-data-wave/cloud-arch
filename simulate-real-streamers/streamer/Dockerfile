# STAGE 1: BASE (chef)
FROM rust:1.100.1-trixie@sha256:d8efef4176c256ac3b3a94cb964ce570e37906df5a818b4e8a0993a886b5932f AS chef

# Values are set in docker-compose.yml (build.args)
ARG CARGO_BUILD_JOBS=2
ARG CARGO_PROFILE_RELEASE_CODEGEN_UNITS=2

# cmake: needed by the native C/C++ dependencies
RUN apt-get update && apt-get install -y \
    cmake \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install cargo-chef@0.1.79 --locked

WORKDIR /app


# 2. PLAN (dependency graph)
FROM chef AS planner

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo chef prepare --recipe-path recipe.json


# 3. BUILD DEPS (heavy cache layer)
FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo chef cook --release --recipe-path recipe.json


# 4. FINAL BUILD
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release && \
    cp target/release/sim-audio-opus-streamer /app/sim-audio-opus-streamer


# 5. RUNTIME (on glibc)
FROM debian:trixie-20261218-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979

RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/sim-audio-opus-streamer .

CMD ["sh", "-c", "./sim-audio-opus-streamer; echo 'The executable has stopped. Keeping the container running....'; tail -f /dev/null"]
