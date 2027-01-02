use std::sync::{Arc, OnceLock};

use axum::{
    Json, Router,
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use tower::ServiceExt;

use crate::MsgResponse;

/// The API router. Empty until every dependency is connected, so "is set" means "is ready".
pub type ApiSlot = Arc<OnceLock<Router>>;

/// Serves the probes from the start, and passes every other request to the API once it is ready.
pub fn probe_router(api: ApiSlot) -> Router {
    Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .fallback(forward_to_api)
        .with_state(api)
}

/// Liveness. Never checks a dependency: a restart cannot fix Postgres or Kafka.
#[utoipa::path(
    get,
    path = "/health/live",
    responses(
        (status = OK, body = MsgResponse, description = "The process answers HTTP requests")
    ),
    tag = "Health",
    summary = "Liveness probe",
)]
pub async fn health_live() -> impl IntoResponse {
    (StatusCode::OK, Json(MsgResponse::from("alive")))
}

/// Readiness. Stays ready after startup: the clients reconnect by themselves.
#[utoipa::path(
    get,
    path = "/health/ready",
    responses(
        (status = OK, body = MsgResponse, description = "The service can handle requests"),
        (status = SERVICE_UNAVAILABLE, body = MsgResponse,
            description = "The service is still connecting to its dependencies")
    ),
    tag = "Health",
    summary = "Readiness probe",
)]
pub async fn health_ready(State(api): State<ApiSlot>) -> impl IntoResponse {
    match api.get() {
        Some(_) => (StatusCode::OK, Json(MsgResponse::from("ready"))),
        None => not_ready(),
    }
}

async fn forward_to_api(State(api): State<ApiSlot>, request: Request) -> Response {
    match api.get() {
        Some(router) => router.clone().oneshot(request).await.into_response(),
        None => not_ready().into_response(),
    }
}

fn not_ready() -> (StatusCode, Json<MsgResponse>) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(MsgResponse::from("waiting for dependencies")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    async fn status(api: &ApiSlot, path: &str) -> StatusCode {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        let response = probe_router(api.clone()).oneshot(request).await.unwrap();
        response.status()
    }

    #[tokio::test]
    async fn only_liveness_passes_before_the_api_is_set() {
        let api = ApiSlot::default();
        assert_eq!(status(&api, "/health/live").await, StatusCode::OK);
        assert_eq!(
            status(&api, "/health/ready").await,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(status(&api, "/api").await, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn requests_reach_the_api_once_it_is_set() {
        let api = ApiSlot::default();
        api.set(Router::new().route("/api", get(|| async {})))
            .unwrap();
        assert_eq!(status(&api, "/health/live").await, StatusCode::OK);
        assert_eq!(status(&api, "/health/ready").await, StatusCode::OK);
        assert_eq!(status(&api, "/api").await, StatusCode::OK);
        assert_eq!(status(&api, "/unknown").await, StatusCode::NOT_FOUND);
    }
}
