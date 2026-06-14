use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::fs::{OpenOptions, File};
use tokio::io::AsyncWriteExt;

use crate::model::LogEvent;
use crate::pipeline::Sink;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSinkConfig {
    pub path: String,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub append: bool,
}

fn default_format() -> String {
    "json".to_string()
}

impl Default for FileSinkConfig {
    fn default() -> Self {
        Self {
            path: "output.log".to_string(),
            format: "json".to_string(),
            append: true,
        }
    }
}

pub struct FileSink {
    path: String,
    format: String,
    append: bool,
}

impl FileSink {
    pub fn new(config: FileSinkConfig) -> Self {
        Self {
            path: config.path,
            format: config.format,
            append: config.append,
        }
    }

    fn format_event(&self, event: &LogEvent) -> String {
        match self.format.to_lowercase().as_str() {
            "json" => serde_json::to_string(&event.to_json()).unwrap_or_default(),
            "text" | "plain" => event.message.clone().unwrap_or_default(),
            _ => serde_json::to_string(&event.to_json()).unwrap_or_default(),
        }
    }
}

#[async_trait]
impl Sink for FileSink {
    fn name(&self) -> &str {
        "file"
    }

    async fn write(&self, events: Vec<LogEvent>) -> anyhow::Result<()> {
        let mut file: File = OpenOptions::new()
            .create(true)
            .write(true)
            .append(self.append)
            .truncate(!self.append)
            .open(&self.path)
            .await?;

        for event in &events {
            let line = self.format_event(event);
            file.write_all(line.as_bytes()).await?;
            file.write_all(b"\n").await?;
        }
        file.flush().await?;
        Ok(())
    }
}
