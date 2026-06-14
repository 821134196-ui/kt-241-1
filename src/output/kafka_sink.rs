use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::model::LogEvent;
use crate::pipeline::Sink;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KafkaSinkConfig {
    pub brokers: Vec<String>,
    #[serde(default = "default_topic")]
    pub topic: String,
    #[serde(default)]
    pub group_id: Option<String>,
    #[serde(default = "default_batch_size")]
    pub batch_size: usize,
}

fn default_topic() -> String {
    "logs".to_string()
}

fn default_batch_size() -> usize {
    100
}

impl Default for KafkaSinkConfig {
    fn default() -> Self {
        Self {
            brokers: vec!["localhost:9092".to_string()],
            topic: "logs".to_string(),
            group_id: None,
            batch_size: 100,
        }
    }
}

pub struct KafkaSink {
    config: KafkaSinkConfig,
}

impl KafkaSink {
    pub fn new(config: KafkaSinkConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl Sink for KafkaSink {
    fn name(&self) -> &str {
        "kafka"
    }

    async fn write(&self, events: Vec<LogEvent>) -> anyhow::Result<()> {
        eprintln!(
            "[KafkaSink] Kafka output placeholder: would send {} events to topic '{}' on brokers {:?}",
            events.len(),
            self.config.topic,
            self.config.brokers
        );

        for chunk in events.chunks(self.config.batch_size) {
            eprintln!(
                "[KafkaSink] Batch of {} events would be produced to topic '{}'",
                chunk.len(),
                self.config.topic
            );
        }

        Ok(())
    }
}
