use async_trait::async_trait;
use anyhow::{Context, Result};
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::model::LogEvent;
use crate::pipeline::Source;

pub struct FileSource {
    path: String,
}

impl FileSource {
    pub fn new(path: impl Into<String>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

#[async_trait]
impl Source for FileSource {
    fn name(&self) -> &str {
        "file"
    }

    async fn read(&self) -> Result<Vec<LogEvent>> {
        let file = File::open(&self.path)
            .await
            .with_context(|| format!("无法打开文件: {}", self.path))?;
        let mut lines = BufReader::new(file).lines();
        let mut events = Vec::new();

        while let Some(line) = lines.next_line().await? {
            if line.trim().is_empty() {
                continue;
            }
            let mut event = LogEvent::new().with_message(line.clone());
            event.raw = Some(line);
            event.insert_metadata("source_file", self.path.clone());
            events.push(event);
        }

        Ok(events)
    }
}
