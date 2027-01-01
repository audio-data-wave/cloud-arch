# Rust Code Style Guide

> Standards and conventions for writing clean, consistent, and maintainable Rust code in this
> project.

## 01 Purpose

This document defines the coding standards, conventions, and best practices to keep our Rust
codebase clean, consistent, and easy to maintain. It applies to all contributors, including human
developers and AI coding agents.

## 02 General Principles

- Write clean, readable, and self-explanatory code
- Keep it simple and avoid premature optimization
- Follow consistency over personal preference
- Prefer clarity over cleverness
- Make code easy to maintain and scale
- Follow this guide and existing code patterns

## 03 Technology & Stack

- [ ] Use Rust (Edition 2024) for all backend services
- [ ] Tokio as the async runtime
- [ ] Axum for HTTP and WebSocket services
- [ ] `utoipa` for OpenAPI / Swagger UI documentation
- [ ] `tracing` / `tracing-subscriber` and `log` for structured logging
- [ ] `rustfmt` and `clippy` for formatting and linting

## 04 File & Folder Structure

- [ ] Use `kebab-case` for crate and service folders (e.g. `audio-gateway`)
- [ ] Use `snake_case` for Rust modules and files (e.g. `audio_ingest.rs`)
- [ ] Keep modules small and focused
- [ ] Group related handlers, models, and helpers together
- [ ] Follow the structure defined in `ARCHITECTURE.md`
- [ ] Follow `rust-service-structure.template.md` (repository root) for the files of a Rust service
- [ ] Create a relative symbolic link to the root `scripts/` folder in every Rust microservice, and commit it:
      `ln -s ../scripts scripts`, run from the service folder
- [ ] Create a `README-developer.md` in every Rust microservice from `README-developer.template.md`. It lists
      the `cargo` commands that run the unit tests
- [ ] Avoid creating unnecessary files
- [ ] Name template and variant files as follows, unless a framework or tool requires a specific name:
  - Config files: keep the config extension (`.config`, `.conf`) last
    (e.g. `nginx.template.config`, not `nginx.config.template`)
  - Environment files: put `.env` first (e.g. `.env.k8-secrets`, not `.k8-secrets.env`)

## 05 Naming Conventions

- **Crates / Folders**: `kebab-case` (e.g. `audio-gateway`)
- **Modules / Files**: `snake_case` (e.g. `audio_ingest.rs`)
- **Functions / Variables**: `snake_case` (e.g. `get_env_var`, `core_db_url`)
- **Types / Structs / Enums / Traits**: `PascalCase` (e.g. `AppState`, `CreateUserRequest`)
- **Constants**: `UPPER_SNAKE_CASE` (e.g. `MAX_RETRIES`)
- **Environment Variable Constants**: `ENV_` prefix in `UPPER_SNAKE_CASE` (e.g. `ENV_KAFKA_BROKER`)

## 06 Code Formatting

- [ ] Use `rustfmt` (`cargo fmt`) for consistent formatting
- [ ] 4 spaces for indentation
- [ ] Trailing commas in multi-line blocks, structs, and function arguments
- [ ] Line length: 100 characters
- [ ] Organize imports consistently (`std`, external crates, internal `crate::` modules)
- [ ] Run `cargo fmt` and `cargo clippy` before committing

## 07 Application Entrypoint & Configuration

- [ ] Keep the `main` function signature identical across all projects (returns nothing / `()`)
- [ ] Initialize the `tracing_subscriber` logging system at the start of `main`
- [ ] Define environment variable keys as `ENV_*` constants in `main.rs` right after `mod` and
      `use` sections, placed immediately after application constants

```rust
const APP_CONST: ...;

const ENV_KAFKA_BROKER: &str = "KAFKA_BROKER";
const ENV_KAFKA_AUDIO_LIVESTREAMS_TOPIC: &str = "KAFKA_AUDIO_LIVESTREAMS_TOPIC";

const ENV_REDIS_HOST: &str = "REDIS_HOST";
const ENV_REDIS_PORT: &str = "REDIS_PORT";
const ENV_REDIS_PASSWORD: &str = "REDIS_PASSWORD";
const ENV_REDIS_DB: &str = "REDIS_DB";

fn get_env_var(key: &str) -> String {
    env::var(key)
        .expect(&format!("{} environment variable is not set", key))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    let core_db_url = get_env_var(ENV_CORE_DB_URL);
    let core_db: DatabaseConnection = connect_db(&core_db_url).await;

    ...
}
```

## 08 Endpoint Handlers & OpenAPI

- [ ] Expose `/swagger-ui` with the generated OpenAPI spec at `/api-doc/openapi.json` in every REST
      API using `utoipa_swagger_ui::{Config, SwaggerUi}`
- [ ] Annotate all endpoint handlers with `#[utoipa::path(...)]` for Swagger UI documentation
- [ ] Follow the `utoipa::path` attribute order:
  1. HTTP method (`get`, `post`, etc.)
  2. `path`
  3. `params`
  4. `responses` (per entry: `status`, `body`, `description`)
  5. `tag`
  6. `summary`
  7. `description` (omit if `summary` already speaks for itself)
- [ ] Follow the handler argument order:
  1. `ConnectInfo`
  2. `Method`
  3. `MatchedPath`
  4. `State`
  5. `Path` (and protocol extractors such as `WebSocketUpgrade` when applicable)
  6. `Json`
- [ ] Log incoming requests with client address, HTTP method, matched path, and key parameters

```rust
    let swagger_config = Config::new(["/api-doc/openapi.json"])
        .use_base_layout()
        .deep_linking(true);

    let webserver = Router::new()
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-doc/openapi.json", ApiDoc::openapi())
                .config(swagger_config),
        )
        .merge(routes::router())
        .with_state(state);
```

```rust
#[utoipa::path(
    get,
    path = "/ws/audio/ingest/{device_id}",
    params(
        ("device_id" = Uuid, Path, description = "Target device ID")
    ),
    responses(
        (status = StatusCode::SWITCHING_PROTOCOLS, description = "Switching Protocols to WebSocket")
    ),
    tag = "Ingest Audio",
    summary = "EP used to ingest audio traffic",
    description = "IoT devices will use this endpoint to send audio livestreams",
)]
pub async fn ws_audio_ingest_handler(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    method: Method,
    matched_path: axum::extract::MatchedPath,

    ws: WebSocketUpgrade,
    Path(device_id): Path<Uuid>,

    State(state): State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    log::info!(
        "Request from {}: {} {} | device_id='{}'",
        addr,
        method,
        matched_path.as_str(),
        device_id
    );
    ...
}
```

```rust
#[utoipa::path(
    post,
    path = "",
    responses(
        (status = StatusCode::CREATED, body = UserDto, description = "User created successfully"),
        (status = StatusCode::BAD_REQUEST, body = ErrResponse, description = "Invalid request payload or validation failed"),
        (status = StatusCode::INTERNAL_SERVER_ERROR, body = ErrResponse, description = "An internal error occurred"),
    ),
    tag = "Users",
    summary = "Create User",
    description = "Creates a new **user** with the provided configuration. \
        Returns the newly created record with its assigned ID."
)]
pub async fn create_user(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    method: Method,
    matched_path: axum::extract::MatchedPath,

    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateUserRequest>,
) -> impl IntoResponse {
    log::info!(
        "Request from {}: {} {} | Payload: {:?}",
        addr,
        method,
        matched_path.as_str(),
        payload
    );
    ...
}
```

## 09 Error Handling

- [ ] Map errors to `String` in helper functions returning `Result`, as callers typically log
      errors directly without pattern-matching specific error variants

```rust
-> Result<(), String>
-> Result<T, String>
```

## 10 Comments & Documentation

- [ ] Write meaningful comments explaining *why*, not *what*
- [ ] Use `///` doc comments for public functions, structs, and modules
- [ ] Document non-obvious logic and architectural decisions
- [ ] Keep `README.md`, `ARCHITECTURE.md`, and OpenAPI annotations up to date
- [ ] Remove unused or unnecessary comments

## 11 Connecting to External Services

Every Rust service must wait for the services it depends on (Postgres, Kafka, RustFS, and any added
later) by retrying the connection forever. An unavailable dependency must never crash the service.

### Why

- **Startup order is not guaranteed.** The stack is meant to move to Docker Swarm or Kubernetes. There,
  `depends_on` with `condition: service_healthy` is not available, so a service can start before its
  database or broker is ready.
- **Crashing is a poor way to wait.** The orchestrator restarts a crashed container with growing delays,
  so the service can stay down long after its dependency is back. Real crashes also get lost among the
  expected ones.
- **The retry interval is constant on purpose.** Exponential backoff protects a dependency from many
  clients. Here there are few clients, and a predictable recovery time matters more.

### How

- [ ] Write one connect function per dependency, in `src/utils/` (`db_utils.rs`, `kafka_utils.rs`,
      `s3_utils.rs`). `main.rs` only calls it.
- [ ] Reconnect in an infinite loop: try, return the ready client on success, otherwise log a warning
      and sleep. No maximum number of attempts.
- [ ] Sleep the same time after every failure (3 seconds). No exponential backoff.
- [ ] Limit each attempt (5 seconds), so that a dependency that accepts connections but never answers
      cannot block the loop.
- [ ] Define the retry interval and the attempt timeout as constants (`RECONNECTION_BACKOFF`,
      `CONNECTION_TIMEOUT`) in `utils/mod.rs`, shared by all connect functions of the service. Never
      write the numbers inline.
- [ ] Prove the connection with a real request. Creating a Kafka or S3 client does no network I/O, so it
      succeeds even when the server is down. Request Kafka metadata, or send an S3 bucket request.
- [ ] Turn off the client library's own exponential backoff for connecting, so that only one retry policy
      applies.
- [ ] Connect to every dependency in `main` before starting the main work: before serving API requests,
      or before consuming messages.
- [ ] Log explicitly:
  - the start of the first attempt
  - every failure, with the error and when the next attempt takes place ("Retrying in N seconds", with N
    taken from the constant)
  - the successful connection
- [ ] Never log credentials. A database URL contains the password, so log only its host, port and
      database name.
- [ ] Panic on invalid configuration, such as a missing environment variable. Retrying cannot fix it.
- [ ] Wait only for infrastructure, not for other microservices or for data that they create.

### After startup

The connect functions run once. Later disconnects are handled by the clients: the Postgres pool opens new
connections, the Kafka client reconnects in the background, and the S3 client connects per request.
Reconnecting does not repeat the operation that failed, so each caller must still handle its errors.

## 12 Docker Compose

- [ ] Define a `healthcheck` for every service, where possible
- [ ] Prefer `test: ["CMD", "sh", "-c", "<command>"]` over `test: ["CMD-SHELL", "<command>"]`

Both forms behave the same in Docker for Linux images that use the default shell, but not after
converting the file to Kubernetes manifests. `kompose` (checked with 1.31.2) drops the `CMD-SHELL`
keyword and writes the whole command as a single `exec` item. Kubernetes does not run `exec` probes
in a shell, so it looks for an executable with that entire string as its name. The liveness probe
always fails and the container is restarted repeatedly. With an explicit `sh -c`, the shell is part
of the command and survives the conversion.

```yaml
# Avoid
healthcheck:
  test: ["CMD-SHELL", "curl -f http://localhost:$${API_PORT}/health/check || exit 1"]

# Prefer
healthcheck:
  test: ["CMD", "sh", "-c", "curl -f http://localhost:$${API_PORT}/health/check || exit 1"]
```

## 14 Docker Ignore

- [ ] Every Rust microservice must have a `.dockerignore` that lists at least `target/`, `docs/`,
      `scripts/` and `README-developer.md`, even if the service does not have all of them yet

These paths are not needed to build or run the service. Excluding them keeps the build context small.

```
target/
docs/
scripts/
README-developer.md
```

## 15 OpenAPI Documentation Tests

Every Rust microservice that exposes a REST API must commit its OpenAPI documentation as
`docs/openapi.json` and `docs/openapi.md`, and must have these two unit tests:

- `generate_openapi_docs` writes both files. It is marked `#[ignore]`, so it runs only on request.
- `test_openapi_docs_match_api` fails when either file differs from what the code generates. It runs with every
  `cargo test` and never changes the files.

The tests stay separate because `cargo test` runs tests in parallel. If generation ran by default, it could
overwrite outdated files before they are checked.

- [ ] Copy the `tests` module from `endpoints-mod.template.rs` (repository root) to `src/endpoints/mod.rs`
      unchanged. It must be identical in all services
- [ ] Put other endpoint tests in a separate module, such as `route_tests`
- [ ] Make `ApiDoc` reachable as `crate::ApiDoc`: define it in `main.rs`, or import it there
- [ ] To change the tests, change the template first, then copy it to every REST service
- [ ] Regenerate and commit both files after every change to the REST API or to the package version, which is part
      of the spec. Never edit them by hand
- [ ] Use Python 3.13 or newer. `scripts/openapi_to_md/main.py` renders the Markdown, and refuses older versions

```sh
cargo test generate_openapi_docs -- --ignored
cargo test
```
