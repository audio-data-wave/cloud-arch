# ADR-009: Publish a Debian and an Alpine image for each Rust service

## Status
Accepted (the Debian base image `debian:trixie-slim` was later replaced with the distroless image
`gcr.io/distroless/cc-debian13`. The liveness and readiness health checks are now a subcommand of each service binary,
so the final image no longer needs `curl`)

## Date
2026-12-29

## Context
Each Rust service had one image, based on `debian:trixie-slim`. It's required to build an image that is as small as possible,
based on Alpine. The compressed base images on amd64 are 29.9 MB (Debian) and 3.9 MB (Alpine).

ADR-008 still applies: `docker-compose.build.yml` is the only list of published services, and the service name must
equal the last part of the image name.

## Decision
- Each Rust service has a `Dockerfile.debian` and a `Dockerfile.alpine`, created from the two templates at the
  repository root.
- The variable `DISTRO` (`debian` or `alpine`) selects both the Dockerfile and the tag suffix.
- The distro is part of the tag, after the commit SHA:

  | Tag                      | Content                          |
  |--------------------------|----------------------------------|
  | `<service>:<sha>-debian` | Debian image                     |
  | `<service>:<sha>`        | Same image as `<sha>-debian`     |
  | `<service>:<sha>-alpine` | Alpine image                     |

- CI renders `docker-compose.build.yml` for `debian`, then for `alpine`, and builds each distinct image once.
  `frontend` does not use `DISTRO`, so it has one image, tagged `<sha>`.
- The local stack uses `DISTRO` from `.env`, and falls back to `debian`.

## Alternatives Considered

### Compose profiles, with one entry per service and distro
- Pros:
  - Both variants are visible in the compose file.
- Cons:
  - Two entries per Rust service, with different names. The names are also DNS names and `depends_on` targets.
  - Both variants publish the same host port, so the two profiles cannot run together.
  - `docker compose config --services` hides services with an inactive profile, so CI could skip them silently.
- Rejected: more configuration to maintain, for no benefit over a variable.

### Distro in the image name (`<service>-alpine:<sha>`)
- Pros:
  - Each variant has its own package page in GHCR.
- Cons:
  - Two GHCR packages per service, and the naming rule of ADR-008 no longer holds.
- Rejected: a tag suffix is also the convention of the official Docker images.

## Consequences

### Benefits
- Consumers choose a variant by tag. Tags without a suffix keep working.
- A third distro needs a new Dockerfile per service and one more word in `DISTROS`.

### Weaknesses
- **More CI work.** There are nine build jobs instead of five, and each Rust service compiles twice.
- **One failure blocks every push.** A service that fails to build only on Alpine also stops the Debian release.
- **Two Dockerfiles can drift.** No check compares them.
- **Different C library.** Alpine uses musl instead of glibc. Its memory allocator can be slower under multithreaded
  load. This has not been measured for our services.

### When to reconsider
- One variant is not used in practice: stop building it.
