mod endpoints;
mod packet;
mod routes;
mod utils;

use std::{future::IntoFuture, net::SocketAddr, sync::Arc, time::Duration};

use crate::{
    packet::PacketHeader,
    routes::health::{ApiSlot, probe_router},
    utils::{healthcheck, kafka_utils::connect_kafka_producer},
};
use axum::{
    Router,
    extract::{
        State,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code},
    },
    response::IntoResponse,
    routing::get,
};
use rdkafka::{
    config::ClientConfig,
    producer::{FutureProducer, FutureRecord},
};
use serde::Serialize;
use std::sync::LazyLock;
use tracing::{error, info, warn};
use utoipa::{OpenApi, ToResponse, ToSchema};
use utoipa_swagger_ui::{Config, SwaggerUi};

const KAFKA_CONN_TIMEOUT_MS: &str = "5000";

const DEFAULT_API_PORT: &str = "8080";
const ENV_API_PORT: &str = "API_PORT";
const DEFAULT_KAFKA_BROKERS: &str = "localhost:9092";
const DEFAULT_KAFKA_TOPIC: &str = "audio-streams";
const KAFKA_DELIVERY_TIMEOUT: Duration = Duration::from_secs(5);

pub static API_PORT: LazyLock<u16> = LazyLock::new(|| {
    std::env::var(ENV_API_PORT)
        .unwrap_or_else(|_| DEFAULT_API_PORT.to_string())
        .parse()
        .expect("API PORT must be a valid port number")
});

#[derive(Clone)]
struct AppState {
    producer: FutureProducer,
    topic: Arc<str>,
}

#[derive(Serialize, ToResponse, ToSchema)]
pub struct MsgResponse {
    pub msg: String,
}

impl MsgResponse {
    pub fn from(msg: &str) -> Self {
        Self { msg: msg.into() }
    }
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
                .unwrap_or_else(|_| "audio_gateway=info".into()),
        )
        .init();

    let kafka_brokers =
        std::env::var("KAFKA_BROKERS").unwrap_or_else(|_| DEFAULT_KAFKA_BROKERS.to_string());
    let kafka_topic =
        std::env::var("KAFKA_TOPIC").unwrap_or_else(|_| DEFAULT_KAFKA_TOPIC.to_string());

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
        state = connect_dependencies(&kafka_brokers, &kafka_topic) => {
            let _ = api.set(build_router(state));
            tracing::info!("Ready: every dependency is connected");
        }
    }

    server
        .await
        .expect("server task panicked")
        .expect("server error");
}

/// Waits until every dependency answers, then returns the state of the API handlers.
async fn connect_dependencies(kafka_brokers: &str, kafka_topic: &str) -> AppState {
    let mut producer_config = ClientConfig::new();
    producer_config
        .set("socket.timeout.ms", KAFKA_CONN_TIMEOUT_MS)
        .set("message.timeout.ms", KAFKA_CONN_TIMEOUT_MS);

    AppState {
        producer: connect_kafka_producer(kafka_brokers, producer_config).await,
        topic: Arc::from(kafka_topic),
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::health::health_live,
        routes::health::health_ready,
        audio_ingest_ws,
    ),
    tags(
        (name = "Health", description = "Service health endpoints"),
        (name = "Audio Ingest", description = "Audio stream ingestion endpoints"),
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
        .route("/audio/ingest", get(audio_ingest_ws))
        .with_state(state)
}

#[utoipa::path(
    get,
    path = "/audio/ingest",
    responses(
        (status = SWITCHING_PROTOCOLS, description = "Switching Protocols to WebSocket")
    ),
    tag = "Audio Ingest",
    summary = "Ingest streamer audio packets",
    description = "WebSocket endpoint accepting binary frames in `[streamer_id 16 B UUID][session_id 16 B UUID][session_start i64 LE][session_seq u64 LE][start_timestamp i64 LE][WebM bytes]` format and publishing them to Kafka.",
)]
async fn audio_ingest_ws(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ingest_socket(socket, state))
}

async fn handle_ingest_socket(mut socket: WebSocket, state: AppState) {
    while let Some(msg_result) = socket.recv().await {
        let msg = match msg_result {
            Ok(m) => m,
            Err(err) => {
                warn!(%err, "websocket receive error");
                break;
            }
        };

        match msg {
            Message::Binary(payload) => {
                let header = match PacketHeader::parse(&payload) {
                    Ok(h) => h,
                    Err(err) => {
                        warn!(%err, "invalid audio packet received");
                        let _ = socket
                            .send(Message::Close(Some(CloseFrame {
                                code: close_code::UNSUPPORTED,
                                reason: err.to_string().into(),
                            })))
                            .await;
                        break;
                    }
                };

                let record = FutureRecord::to(&state.topic)
                    .key(header.streamer_id.as_slice())
                    .payload(payload.as_ref());

                if let Err((err, _)) = state.producer.send(record, KAFKA_DELIVERY_TIMEOUT).await {
                    error!(%err, seq = header.session_seq, "failed to produce audio packet to kafka");
                    let _ = socket
                        .send(Message::Close(Some(CloseFrame {
                            code: close_code::ERROR,
                            reason: "kafka publish failed".into(),
                        })))
                        .await;
                    break;
                }
            }
            Message::Text(_) => {
                warn!("unexpected text frame on /audio/ingest");
                let _ = socket
                    .send(Message::Close(Some(CloseFrame {
                        code: close_code::UNSUPPORTED,
                        reason: "binary frames only".into(),
                    })))
                    .await;
                break;
            }
            Message::Close(_) => break,
            Message::Ping(_) | Message::Pong(_) => {}
        }
    }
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
