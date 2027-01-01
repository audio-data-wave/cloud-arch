# ADR-011: Separate liveness and readiness probes, run through a `healthcheck` subcommand

## Status
Proposed

## Date
2027-01-01

## Context
Each REST API service written in rust exposes one health endpoint,
`GET /health/check`. Docker Compose and the Kubernetes `livenessProbe` call it with
`sh -c "curl -f http://localhost:${API_PORT}/health/check || exit 1"`. No service has a readiness probe.

This has three problems:
- **Waiting looks like a failure.** Each service connects to its dependencies before it opens its port. While Postgres,
  Kafka or RustFS is down, the liveness probe gets `Connection refused`. With the current settings (first probe after
  10 s, then every 30 s, 3 failures), Kubernetes restarts the container after roughly 70 to 100 s. This defeats the rule
  in `CODING_STYLE.md` section 11: retry connections forever, and do not crash while waiting.
- **Nothing reports "not ready yet".** Kubernetes cannot tell a service that is waiting from one that can answer
  requests.
- **Images need tools only for the probe.** `curl` and a shell must be in every runtime image.

Two constraints limit the options:
- A Compose `healthcheck` can only run a command inside the container. It has no built-in HTTP check.
- The Kubernetes manifests are generated from `docker-compose.server.yml` with `kompose`, which converts the Compose
  `healthcheck` to a `livenessProbe`.

## Decision
- Every service that exposes a REST API, including `audio-disk-saver`, has two probes:

  | Probe     | Endpoint            | Subcommand          | Succeeds when                       |
  |-----------|---------------------|---------------------|-------------------------------------|
  | Liveness  | `GET /health/live`  | `healthcheck live`  | The process answers HTTP            |
  | Readiness | `GET /health/ready` | `healthcheck ready` | Every dependency was connected once |

- The service opens its port right after it validates its environment variables, before it connects to anything. Until
  every dependency is connected, readiness and all API requests return `503`.
- The liveness probe never checks a dependency, because a restart cannot fix one.
- Readiness does not change after startup. This is a deliberate simplification, to avoid optimizing early: dependencies
  are considered available once connected. If one fails anyway, the clients reconnect by themselves, and handlers return
  errors meanwhile.
- The service binary checks itself: `/app/<service> healthcheck <live|ready>` sends the request to `127.0.0.1` and
  exits with `0` only on a `200` response. It uses only the Rust standard library.
- Compose runs `healthcheck live`. Kubernetes runs `live` as `livenessProbe` and `ready` as `readinessProbe`.
- `/health/live` replaces `/health/check`, because "check" does not say which question the endpoint answers:
  - Liveness: is the process dead, so that it needs a restart?
  - Readiness: can the service take work now?

```mermaid
flowchart LR
    A["Validate env vars"] --> B["Open port"]
    B --> C["Live: API returns 503"]
    C -->|"retry forever"| D["Connect dependencies"]
    D --> E["Ready: API serves requests"]
```

The reference code is in [rust-service-structure.template.md](../../rust-service-structure.template.md).

## Alternatives Considered

### Open the port only after all dependencies are connected (current behavior)
- Pros:
  - Simplest `main`. No request can arrive before the service can handle it.
- Cons:
  - The liveness probe fails while a dependency is down, so a waiting service is restarted.
  - The shutdown handler is installed together with the server, so SIGTERM has no effect while the service waits.
- Rejected: it conflicts with the rule to wait forever.

### Keep `curl` in the image
- Pros:
  - No Rust code for the probe.
- Cons:
  - Each image carries `curl`, its libraries and a shell, which need security updates. They also help an attacker who
    can already run commands in the container. This risk is modest, not critical.
  - Rules out images without a shell, or requires copying `curl` and its libraries into them by hand.
- Rejected: mainly for the maintenance cost.

### Kubernetes `httpGet` probes
- Pros:
  - The kubelet sends the request, so the image needs no tool, and no process starts for each probe.
- Cons:
  - Does not work in Compose, which would still need a command. There would be two mechanisms to maintain.
- Not chosen: one mechanism for both platforms. It remains a good option if Compose is dropped.

### Readiness that checks the dependencies on every probe
- Pros:
  - Reports a dependency that goes down after startup.
- Cons:
  - Replicas share the same dependencies, so one outage removes all of them from traffic at once. Clients then lose
    even the error responses of the service.
  - Adds periodic load on each dependency.
- Rejected: monitoring and logs are a better place to report a dependency outage.

## Consequences

### Benefits
- A service can wait for a dependency for any length of time without being restarted.
- Kubernetes sends traffic only to services that finished starting.
- SIGTERM also works while a service waits for its dependencies.
- The probes no longer need `curl` or a shell in the image. Removing them from the images is a separate decision.

### Weaknesses
- **Duplicated code.** The services share no crate, so the probe files are copied into each one and can drift.
- **New direct dependency.** The reference code needs `tower` (feature `util`). It was already in `Cargo.lock` as an
  indirect dependency. `audio-disk-saver` does not need it, because it has no API besides the probes.
- **Outages after startup are not visible in the probes.** A service with a lost database stays ready.
- **The rename breaks existing callers.** The frontend, both Compose files, the Kubernetes manifests and the service
  documentation use `/health/check`. They must change together with the services. An old liveness probe against a new
  image gets `404`, so Kubernetes would restart the container repeatedly.
- **Liveness is shallow.** It proves that the process answers HTTP, not that its background work advances. For example,
  it would not detect a stuck Kafka consumer loop in `audio-disk-saver`.
- **Compose does not show readiness.** A service that waits for a dependency is reported as `healthy`. Using `ready` in
  Compose is not safe, because `kompose` would turn it into a `livenessProbe`.
- **The `readinessProbe` is not generated** from the Compose `healthcheck`. Regenerating the manifests can drop it.

### Validation
The startup flow and the subcommand were tested in a prototype with simulated dependencies. They have not been tested in
the real services, in Compose or in Kubernetes.

### When to reconsider
- A service must stop receiving traffic when a dependency fails, for example because another replica can still reach it.
- A consumer gets stuck in practice: add a progress check to its liveness probe.
- Compose is no longer used to run the services: switch to `httpGet`.
