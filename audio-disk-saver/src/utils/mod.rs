pub mod db_utils;
pub mod healthcheck;
pub mod kafka_utils;
pub mod s3_utils;

use std::time::Duration;

/// Fixed pause between two connection attempts, identical for every dependency.
pub const RECONNECTION_BACKOFF: Duration = Duration::from_secs(3);
/// Upper bound for one attempt, so an unresponsive dependency cannot hang the retry loop.
pub const CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);
