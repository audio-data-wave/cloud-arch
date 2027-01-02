# How kompose converts health checks

> Concept note for the Kubernetes manifests. Not a decision record. Checked by running `kompose` 1.31.2.


## Two probes, one Compose field

Kubernetes has separate probes for two questions:

| Probe     | Question                       | After repeated failures, Kubernetes |
|-----------|--------------------------------|-------------------------------------|
| Liveness  | Is the process still working?  | Restarts the container              |
| Readiness | Can it handle requests now?    | Stops sending it traffic            |

Docker Compose has only one field, `healthcheck`. `kompose` therefore reads the probes from two places:

| In `docker-compose.server.yml`                      | In the Deployment |
|-----------------------------------------------------|-------------------|
| `healthcheck`                                       | `livenessProbe`   |
| `kompose.service.healthcheck.readiness.*` labels    | `readinessProbe`  |

`kompose` does not look at what the command does. `healthcheck ready` under `healthcheck` still becomes a
`livenessProbe`. Without the labels, there is no `readinessProbe`.


## Example

```yaml
healthcheck:
  test: ["CMD", "/app/core-backend", "healthcheck", "live"]
  interval: 30s
  timeout: 5s
  retries: 3
  start_period: 10s
labels:
  kompose.service.healthcheck.readiness.http_get_path: /health/ready
  kompose.service.healthcheck.readiness.http_get_port: 8080
  kompose.service.healthcheck.readiness.interval: 10s
  kompose.service.healthcheck.readiness.timeout: 5s
  kompose.service.healthcheck.readiness.retries: 3
```

becomes:

```yaml
livenessProbe:
  exec:
    command: ["/app/core-backend", "healthcheck", "live"]
  initialDelaySeconds: 10   # start_period
  periodSeconds: 30         # interval
  timeoutSeconds: 5         # timeout
  failureThreshold: 3       # retries
readinessProbe:
  httpGet:
    path: /health/ready
    port: 8080
  periodSeconds: 10
  timeoutSeconds: 5
  failureThreshold: 3
```


## Why never `ready` in a Compose `healthcheck`

A service waits for its dependencies, such as Postgres, by retrying forever. Meanwhile it is live but not ready. If the
liveness probe ran `healthcheck ready`, it would fail during the wait, and Kubernetes would restart a healthy service
again and again. Restarting does not bring Postgres back.


## Subcommand or HTTP request

- **Docker Compose** runs the `healthcheck` command inside the container. Distroless images have no shell, `curl` or
  `wget`, so the service binary checks itself through its `healthcheck` subcommand.
- **Kubernetes** can run a command (`exec`) or send the HTTP request itself (`httpGet`), which needs no tool in the
  image. This project uses `httpGet` for readiness. The label `kompose.service.healthcheck.readiness.test` would
  generate an `exec` probe instead.


## Why not `CMD-SHELL`

`kompose` drops the `CMD-SHELL` keyword and writes the whole command as a single `exec` item:

```yaml
command:
  - curl -f http://localhost || exit 1
```

Kubernetes does not run `exec` probes in a shell, so it looks for an executable with that entire string as its name.
The liveness probe always fails, and the container is restarted repeatedly. With `["CMD", "sh", "-c", "<command>"]`,
the shell is part of the command and survives the conversion. This works only in images that contain a shell.
