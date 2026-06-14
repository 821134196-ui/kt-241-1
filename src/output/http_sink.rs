use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::model::LogEvent;
use crate::pipeline::Sink;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpSinkConfig {
    pub url: String,
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub headers: Option<HashMap<String, String>>,
    #[serde(default)]
    pub batch_size: Option<usize>,
}

impl Default for HttpSinkConfig {
    fn default() -> Self {
        Self {
            url: "http://localhost:8080".to_string(),
            method: Some("POST".to_string()),
            headers: None,
            batch_size: Some(100),
        }
    }
}

pub struct HttpSink {
    config: HttpSinkConfig,
}

impl HttpSink {
    pub fn new(config: HttpSinkConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl Sink for HttpSink {
    fn name(&self) -> &str {
        "http"
    }

    async fn write(&self, events: Vec<LogEvent>) -> anyhow::Result<()> {
        eprintln!(
            "[HttpSink] HTTP output placeholder: would send {} events to {}",
            events.len(),
            self.config.url
        );

        let batch_size = self.config.batch_size.unwrap_or(100);
        for chunk in events.chunks(batch_size) {
            let _payload: Vec<serde_json::Value> = chunk.iter().map(|e| e.to_json()).collect();
            eprintln!(
                "[HttpSink] Batch of {} events would be sent via {} to {}",
                chunk.len(),
                self.config.method.as_deref().unwrap_or("POST"),
                self.config.url
            );
        }

        Ok(())
    }
}
