use rdkafka::{
    config::ClientConfig,
    producer::{FutureProducer, Producer},
};
use tokio::{task::block_in_place, time::sleep};

use crate::utils::{CONNECTION_TIMEOUT, RECONNECTION_BACKOFF};

/// Creates a Kafka producer, retrying forever until a broker answers.
///
/// `ClientConfig::create` does no network I/O, so a metadata request is what proves the broker is
/// reachable. After startup librdkafka reconnects by itself: equal minimum and maximum backoff
/// turn off its exponential growth.
///
/// Panics if `config` is invalid, because retrying cannot fix a configuration error.
pub async fn connect_kafka_producer(brokers: &str, mut config: ClientConfig) -> FutureProducer {
    let backoff_ms = RECONNECTION_BACKOFF.as_millis().to_string();
    let producer: FutureProducer = config
        .set("bootstrap.servers", brokers)
        .set("reconnect.backoff.ms", &backoff_ms)
        .set("reconnect.backoff.max.ms", &backoff_ms)
        .create()
        .expect("invalid Kafka producer configuration");

    tracing::info!("Trying to connect to Kafka: {}", brokers);

    loop {
        // `fetch_metadata` blocks the thread, so tokio must be told to move other tasks away.
        match block_in_place(|| producer.client().fetch_metadata(None, CONNECTION_TIMEOUT)) {
            Ok(_) => {
                tracing::info!("Successfully connected to Kafka: {}", brokers);
                return producer;
            }
            Err(err) => {
                tracing::warn!(
                    "Failed to connect to Kafka: {}; due to {}. Retrying in {} seconds",
                    brokers,
                    err,
                    RECONNECTION_BACKOFF.as_secs()
                );
                sleep(RECONNECTION_BACKOFF).await;
            }
        }
    }
}
