use std::{future::IntoFuture, net::SocketAddr, sync::Arc};

use axum::{
    Router,
    routing::{get, post},
};
use sea_orm::{ConnectionTrait, DatabaseConnection};
use serde::Serialize;
use std::sync::LazyLock;
use tracing::info;
use utoipa::{OpenApi, ToResponse, ToSchema};
use utoipa_swagger_ui::{Config, SwaggerUi};

pub mod dto;
pub mod endpoints;
pub mod models;
pub mod routes;
pub mod utils;

use routes::health::{ApiSlot, probe_router};
use utils::{
    db_utils::{PageSize, connect_db},
    healthcheck,
};

use endpoints::streamers::{
    create::{__path_create_streamer, create_streamer},
    delete::{__path_delete_streamer, delete_streamer},
    read::{__path_get_streamer, __path_list_streamers, get_streamer, list_streamers},
    update::{__path_update_streamer, update_streamer},
};

const INIT_MIGRATION_SQL: &str = include_str!("../migrations/001_init.sql");

const DEFAULT_API_PORT: &str = "8080";
const ENV_API_PORT: &str = "API_PORT";
const ENV_DATABASE_URL: &str = "DATABASE_URL";

pub static API_PORT: LazyLock<u16> = LazyLock::new(|| {
    std::env::var(ENV_API_PORT)
        .unwrap_or_else(|_| DEFAULT_API_PORT.to_string())
        .parse()
        .expect("API PORT must be a valid port number")
});

#[derive(Serialize, ToResponse, ToSchema)]
pub struct MsgResponse {
    pub msg: String,
}

impl MsgResponse {
    pub fn from(msg: &str) -> Self {
        Self { msg: msg.into() }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<DatabaseConnection>,
}

#[derive(Serialize, ToResponse, ToSchema)]
pub struct ErrResponse {
    pub err: String,
}

impl ErrResponse {
    pub fn new(err: impl Into<String>) -> Self {
        Self { err: err.into() }
    }
}

impl MsgResponse {
    pub fn new(msg: impl Into<String>) -> Self {
        Self { msg: msg.into() }
    }
}

fn get_env_var(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| panic!("{key} environment variable is not set"))
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("healthcheck") {
        std::process::exit(healthcheck::run(args.get(1).map(String::as_str), *API_PORT));
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "core_backend=info".into()),
        )
        .init();

    let database_url = get_env_var(ENV_DATABASE_URL);

    let api = ApiSlot::default();
    let addr = SocketAddr::from(([0, 0, 0, 0], *API_PORT));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("Live: serving probes on {}", addr);

    // A separate task, because a connection attempt can block the thread that runs `main`
    let mut server = tokio::spawn(
        axum::serve(listener, probe_router(api.clone()))
            .with_graceful_shutdown(shutdown_signal())
            .into_future(),
    );

    tokio::select! {
        // The shutdown signal arrived while waiting for the dependencies
        result = &mut server => {
            result.expect("server task panicked").expect("server error");
            return;
        }
        state = connect_dependencies(&database_url) => {
            let _ = api.set(build_router(state));
            tracing::info!("Ready: every dependency is connected");
        }
    }

    server
        .await
        .expect("server task panicked")
        .expect("server error");
}

/// Waits until every dependency answers and applies the migrations, then returns the state of the
/// API handlers.
async fn connect_dependencies(database_url: &str) -> AppState {
    let db = connect_db(database_url).await;

    db.execute_unprepared(INIT_MIGRATION_SQL)
        .await
        .expect("failed to apply database migrations");
    info!("database migrations applied");

    AppState { db: Arc::new(db) }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::health::health_live,
        routes::health::health_ready,
        create_streamer,
        list_streamers,
        get_streamer,
        update_streamer,
        delete_streamer,
    ),
    components(schemas(PageSize)),
    tags(
        (name = "Health", description = "Service health endpoints"),
        (name = "Streamers", description = "Streamer CRUD endpoints"),
    )
)]
struct ApiDoc;

fn build_router(state: AppState) -> Router {
    let swagger_config = Config::new(["/api-doc/openapi.json"])
        .use_base_layout()
        .deep_linking(true);

    Router::new()
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-doc/openapi.json", ApiDoc::openapi())
                .config(swagger_config),
        )
        .route("/streamers", post(create_streamer).get(list_streamers))
        .route(
            "/streamers/{id}",
            get(get_streamer)
                .patch(update_streamer)
                .delete(delete_streamer),
        )
        .with_state(state)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("shutdown signal received");
}
