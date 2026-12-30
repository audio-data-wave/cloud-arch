# ADR-008: Derive the CI build matrix from `docker-compose.build.yml`

## Status
Accepted

## Date
2026-12-29

## Context
The GitHub Actions workflow `.github/workflows/CI-build-push-ghcr.yml` builds one image per service and pushes them
all to GHCR, tagged with the commit SHA. It was copied from another repository, where the service names were
hard-coded in two places:
- `on.push.paths`, which decides whether the workflow runs;
- `jobs.build.strategy.matrix.service`, which decides what is built.

Every new service would need an edit in both, plus an entry in the compose file used for building.

Two constraints limit the options:
- `on.push.paths` is static. GitHub evaluates it before any job starts, so no script can generate it.
- The build and push steps call `docker compose -f docker-compose.build.yml`, so every service must be listed in
  that file whichever option is chosen.

## Decision
- `docker-compose.build.yml` is the single list of published services. It is separate from `docker-compose.yml`,
  which runs the local stack and also contains third-party images.
- A `list-services` job runs `docker compose config --services`, converts the result to a JSON array, and the
  `build` job uses that array as its matrix.
- `paths` is replaced by `paths-ignore`, which lists only paths that no image is built from.
- The compose service name must equal the last part of the image name, because the workflow saves
  `<registry>/<service>:<tag>`.

```mermaid
flowchart LR
    F["docker-compose.build.yml"] --> L["list-services"]
    L -->|"JSON array"| B["build (one job per service)"]
    B -->|"image archives"| P["push (all images)"]
    P --> G[("GHCR")]
```

To publish a new service, add it to `docker-compose.build.yml`. The workflow does not change.

## Alternatives Considered

### Hard-code service names in `paths` and `matrix`
- Pros:
  - The workflow can be read on its own, with no generated values.
  - No extra job, and unrelated changes do not trigger a build.
- Cons:
  - Three lists to keep in sync.
  - Omissions are silent. A service missing from `paths` keeps a stale image, because its changes trigger no build.
- Rejected: the cost and the risk grow with each service.

### Scan for folders that contain a `Dockerfile` and a `.dockerignore`
- Pros:
  - No list to maintain for the matrix.
- Cons:
  - Selects the wrong set today. `audio-disk-saver`, `core-backend` and `hls-server` have no committed
    `.dockerignore`, so they would be skipped. The three services under `simulate-real-streamers` would match a
    recursive scan, although they are not meant to be published.
  - Folder names would have to match compose service names, and the compose file would still be needed.
  - Cannot generate `paths`.
- Rejected: a folder layout does not say whether an image should be published.

## Consequences

### Benefits
- One file to edit for a new service.
- The list of published images is explicit and reviewable.

### Weaknesses
- **A forgotten service is still silent.** A service added to `docker-compose.yml` but not to
  `docker-compose.build.yml` is never published, and CI stays green. No check compares the two files.
- **Build settings are duplicated.** `build.context` and `build.args` exist in both compose files and can drift, so
  CI could build an image differently from the local stack.
- **Unnecessary builds.** Any change outside `paths-ignore` rebuilds every image, for example an edit to
  `docker-compose.yml` or `.gitignore`. This was accepted because the opposite mistake leaves stale images.
- **`paths-ignore` can also be wrong.** If an image starts to depend on an ignored path, changes there stop
  triggering builds, silently. Markdown is ignored everywhere, including inside service folders.
- **Cost grows with the number of services.** One changed service rebuilds all of them. Keeping one SHA tag valid for
  every image requires this. The workflow has no build cache between runs, and the Rust services compile from scratch.
- **One failure blocks every push.** `fail-fast` and the single `push` job mean that a broken service stops the
  release of the others. This behavior was inherited from the copied workflow and kept.
- **Harder to read and debug.** The service names are not visible in the workflow file, and there is one more job
  that can fail before any build starts.
- **Hidden naming rule.** If the service name and the image name differ, the build succeeds and the later
  `docker save` step fails.

### When to reconsider
- CI time or cost becomes a problem: build only the changed services. This needs a new tagging scheme, because a
  commit SHA would no longer exist for every image.
- The two compose files drift in practice: add a CI check that compares them.
