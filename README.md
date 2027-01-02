# README

> DO NOT take this for granted. is in development.

Clasify against acoustic events from:
<https://www.youtube.com/@dulevoz>


- Kafka topic: `audio-streams`
- S3 bucket name for audio streams: `audio-streams`
- streamer-to-server chunk duration: 1 second
- S3 `audio-streams` segment duration (for HLS): 6 seconds
- streamer-to-server uses Opus codec, with webm container
- codec used to store streams: Opus codec, fmp4 container
- codec used to server streams to users: Opus codec, fmp4 container
- streamer-to-server packet protocol: `[streamer_id 16 B UUID][session_id 16 B UUID][session_start i64 LE][session_seq u64 LE][start_timestamp i64 LE][WebM bytes]`

```sh
docker compose -f docker-compose.develop.yml up --build -d
```

## Versioning

The version of an image is the full git commit hash, so a new commit means a new version. CI publishes images for
the latest commit of each push to `develop`, except when the push changes only ignored paths, such as documentation.

Each Rust service is published in two variants:

| Tag                           | Base image                            | Status                               |
|-------------------------------|---------------------------------------|--------------------------------------|
| `<rust-service>:<sha>-debian` | `distroless/cc-debian13`              | Stable                               |
| `<rust-service>:<sha>`        | `distroless/cc-debian13`              | Stable, same image as `<sha>-debian` |
| `<rust-service>:<sha>-alpine` | `scratch`, with minimal Alpine files  | In testing                           |

`frontend` has a single variant, tagged `<sha>`.


## Manual build & push container images

> Container registry and repo source code are public. Pushing requires `docker login ghcr.io`.

Set in `.env`:

- `IMAGE_REGISTRY_URL`: `ghcr.io/audio-data-wave/cloud-arch`
- `IMAGE_SOURCE_URL`: `https://github.com/audio-data-wave/cloud-arch`
- `IMAGE_TAG`: full git commit hash (`git rev-parse HEAD`)
- `DISTRO`: `debian` / `alpine`

```sh
docker compose -f docker-compose.build.yml build
docker compose -f docker-compose.build.yml push
```

Or build and push both distros with the script, which needs only `IMAGE_REGISTRY` and sets the other two itself:

```sh
./scripts/ci-build-push.sh
```

It runs only on a clean `develop` whose latest commit is pushed.


## Check the Rust microservices

Run from the project root, with `cargo`, `rustfmt` and `clippy` installed:

```sh
./scripts/rs-test.sh
```

For every top-level folder with a `Cargo.toml`, the script runs:

- `cargo fmt --all -- --check`
- `cargo clippy -- -D warnings`
- `cargo test`

Script prints `PASS` or `FAIL` for each command. The output of failed commands is printed at the end, and the script then
exits with code 1. Script uses local Rust toolchain, while CI uses the version from each `Dockerfile.debian`, so
results can differ.


## Fix the Rust coding style

Run from the project root:

```sh
./scripts/rs-coding-style.sh
```

For every top-level folder with a `Cargo.toml`, the script runs:

- `cargo fmt`
- `cargo clippy --fix --all-targets --all-features --allow-dirty --allow-staged`

It edits source files in place, even when they have uncommitted changes, so review the result with `git diff`. Clippy
fixes only some warnings and prints the rest.


## Docker Compose files

| File                         | Purpose                             | Images                         |
|------------------------------|-------------------------------------|--------------------------------|
| `docker-compose.develop.yml` | Build and run the stack locally     | Built locally, tagged `latest` |
| `docker-compose.build.yml`   | Build images and push them to GHCR  | Built and pushed to GHCR       |
| `docker-compose.server.yml`  | Run the stack on a server (planned) | Pulled from GHCR, never built  |

- `docker-compose.develop.yml` must never affect GHCR, even if a developer runs `docker compose push` by mistake.
- `docker-compose.server.yml` is the source from which the Kubernetes manifests are derived.
- Write health checks as described in "12 Docker Compose" in `CODING_STYLE.md`. Rust services use `healthcheck live`,
  never `healthcheck ready`.
