use sea_orm::{Database, DatabaseConnection};
use tokio::time::{sleep, timeout};

use crate::utils::{CONNECTION_TIMEOUT, RECONNECTION_BACKOFF};

/// Returns the `host:port/database` part of a connection string, so credentials never reach the logs.
fn redact_db_url(db_url: &str) -> &str {
    let target = db_url.rsplit_once('@').map_or(db_url, |(_, target)| target);
    target.split_once('?').map_or(target, |(target, _)| target)
}

/// Connects to Postgres, retrying forever until the database accepts the connection.
pub async fn connect_db(db_url: &str) -> DatabaseConnection {
    let target = redact_db_url(db_url);
    tracing::info!("Trying to connect to Postgres: {}", target);

    loop {
        let reason = match timeout(CONNECTION_TIMEOUT, Database::connect(db_url)).await {
            Ok(Ok(db)) => {
                tracing::info!("Successfully connected to Postgres: {}", target);
                return db;
            }
            Ok(Err(err)) => err.to_string(),
            Err(_) => format!("no connection within {} seconds", CONNECTION_TIMEOUT.as_secs()),
        };

        tracing::warn!(
            "Failed to connect to Postgres: {}; due to {}. Retrying in {} seconds",
            target,
            reason,
            RECONNECTION_BACKOFF.as_secs()
        );
        sleep(RECONNECTION_BACKOFF).await;
    }
}
