use std::str::FromStr;

use sea_orm::{
    Database, DatabaseConnection, DbErr, RuntimeErr,
    sqlx::{Connection, PgConnection, postgres::PgConnectOptions},
};
use tokio::time::{sleep, timeout};

use crate::utils::{CONNECTION_TIMEOUT, RECONNECTION_BACKOFF};

/// Returns the `host:port/database` part of a connection string, so credentials never reach the logs.
fn redact_db_url(db_url: &str) -> &str {
    let target = db_url.rsplit_once('@').map_or(db_url, |(_, target)| target);
    target.split_once('?').map_or(target, |(target, _)| target)
}

/// Parses the connection string. Panics if it is invalid, because retrying cannot fix the configuration.
///
/// The messages never include the URL or the parser's error, since both can expose the password.
fn parse_db_url(db_url: &str) -> PgConnectOptions {
    assert!(
        db_url.starts_with("postgres://") || db_url.starts_with("postgresql://"),
        "DATABASE_URL must start with postgres:// or postgresql://"
    );
    PgConnectOptions::from_str(db_url)
        .unwrap_or_else(|_| panic!("DATABASE_URL is not a valid Postgres URL"))
}

/// Runs one connection attempt: a single connection first, then the pool.
///
/// The pool retries a refused connection internally, with exponential backoff, and hides the error.
/// A single connection fails immediately with the real error, so only our own retry policy applies.
async fn try_connect_db(
    db_url: &str,
    opts: &PgConnectOptions,
) -> Result<DatabaseConnection, DbErr> {
    let probe = async { PgConnection::connect_with(opts).await?.close().await };
    probe
        .await
        .map_err(|err| DbErr::Conn(RuntimeErr::SqlxError(err.into())))?;
    Database::connect(db_url).await
}

/// Connects to Postgres, retrying forever until the database accepts the connection.
///
/// Panics if `db_url` is not a valid Postgres URL.
pub async fn connect_db(db_url: &str) -> DatabaseConnection {
    let opts = parse_db_url(db_url);
    let target = redact_db_url(db_url);
    tracing::info!("Trying to connect to Postgres: {}", target);

    loop {
        let reason = match timeout(CONNECTION_TIMEOUT, try_connect_db(db_url, &opts)).await {
            Ok(Ok(db)) => {
                tracing::info!("Successfully connected to Postgres: {}", target);
                return db;
            }
            Ok(Err(err)) => err.to_string(),
            Err(_) => format!(
                "no connection within {} seconds",
                CONNECTION_TIMEOUT.as_secs()
            ),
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
