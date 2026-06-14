use async_trait::async_trait;
use anyhow::Result;
use tokio::io::{self, AsyncBufReadExt};

use crate::model::LogEvent;
use crate::pipeline::Source;

pub struct StdinSource;

impl StdinSource {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StdinSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Source for StdinSource {
    fn name(&self) -> &str {
        "stdin"
    }

    async fn read(&self) -> Result<Vec<LogEvent>> {
        let stdin = io::stdin();
        let mut lines = io::BufReader::new(stdin).lines();
        let mut events = Vec::new();

        while let Some(line) = lines.next_line().await? {
            if line.trim().is_empty() {
                continue;
            }
            let mut event = LogEvent::new().with_message(line.clone());
            event.raw = Some(line);
            events.push(event);
        }

        Ok(events)
    }
}
