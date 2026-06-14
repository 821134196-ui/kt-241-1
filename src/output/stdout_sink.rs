use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::io::{self, AsyncWriteExt};

use crate::model::LogEvent;
use crate::pipeline::Sink;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StdoutSinkConfig {
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub pretty: bool,
}

fn default_format() -> String {
    "json".to_string()
}

impl Default for StdoutSinkConfig {
    fn default() -> Self {
        Self {
            format: "json".to_string(),
            pretty: false,
        }
    }
}

pub struct StdoutSink {
    format: String,
    pretty: bool,
}

impl StdoutSink {
    pub fn new(config: StdoutSinkConfig) -> Self {
        Self {
            format: config.format,
            pretty: config.pretty,
        }
    }

    fn format_event(&self, event: &LogEvent) -> String {
        match self.format.to_lowercase().as_str() {
            "json" => {
                if self.pretty {
                    serde_json::to_string_pretty(&event.to_json()).unwrap_or_default()
                } else {
                    serde_json::to_string(&event.to_json()).unwrap_or_default()
                }
            }
            "text" | "plain" => event.message.clone().unwrap_or_default(),
            _ => serde_json::to_string(&event.to_json()).unwrap_or_default(),
        }
    }
}

impl Default for StdoutSink {
    fn default() -> Self {
        Self::new(StdoutSinkConfig::default())
    }
}

#[async_trait]
impl Sink for StdoutSink {
    fn name(&self) -> &str {
        "stdout"
    }

    async fn write(&self, events: Vec<LogEvent>) -> anyhow::Result<()> {
        let mut stdout = io::stdout();
        for event in &events {
            let line = self.format_event(event);
            stdout.write_all(line.as_bytes()).await?;
            stdout.write_all(b"\n").await?;
        }
        stdout.flush().await?;
        Ok(())
    }
}
