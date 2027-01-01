use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use axum::{Router, extract::State, http::StatusCode, response::IntoResponse, routing::get};

/// Becomes `true` once every dependency is connected.
pub type ReadyFlag = Arc<AtomicBool>;

/// Serves only the probes: this service has no other endpoint.
pub fn probe_router(ready: ReadyFlag) -> Router {
    Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .with_state(ready)
}

/// Liveness. Never checks a dependency: a restart cannot fix Postgres or Kafka.
pub async fn health_live() -> impl IntoResponse {
    (StatusCode::OK, "alive")
}

/// Readiness. Stays ready after startup: the clients reconnect by themselves.
pub async fn health_ready(State(ready): State<ReadyFlag>) -> impl IntoResponse {
    if ready.load(Ordering::Relaxed) {
        (StatusCode::OK, "ready")
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "waiting for dependencies")
    }
}
