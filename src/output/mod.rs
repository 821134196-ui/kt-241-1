use serde::{Deserialize, Serialize};

pub mod stdout_sink;
pub mod file_sink;
pub mod http_sink;
pub mod kafka_sink;

pub use stdout_sink::{StdoutSink, StdoutSinkConfig};
pub use file_sink::{FileSink, FileSinkConfig};
pub use http_sink::{HttpSink, HttpSinkConfig};
pub use kafka_sink::{KafkaSink, KafkaSinkConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OutputConfig {
    Stdout(StdoutSinkConfig),
    File(FileSinkConfig),
    Http(HttpSinkConfig),
    Kafka(KafkaSinkConfig),
}
