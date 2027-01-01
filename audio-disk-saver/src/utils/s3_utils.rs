use tokio::time::{sleep, timeout};

use crate::{
    storage::S3Store,
    utils::{CONNECTION_TIMEOUT, RECONNECTION_BACKOFF},
};

/// Waits for S3, retrying forever until `ensure_bucket` succeeds.
pub async fn connect_s3(s3: &S3Store) {
    tracing::info!("Trying to connect to S3");

    loop {
        let reason = match timeout(CONNECTION_TIMEOUT, s3.ensure_bucket()).await {
            Ok(Ok(())) => {
                tracing::info!("Successfully connected to S3");
                return;
            }
            Ok(Err(err)) => err.to_string(),
            Err(_) => format!(
                "no response within {} seconds",
                CONNECTION_TIMEOUT.as_secs()
            ),
        };

        tracing::warn!(
            "Failed to connect to S3; due to {}. Retrying in {} seconds",
            reason,
            RECONNECTION_BACKOFF.as_secs()
        );
        sleep(RECONNECTION_BACKOFF).await;
    }
}
