use async_trait::async_trait;
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::time::Duration;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, AsyncSeekExt, BufReader, SeekFrom};
use tokio::time::sleep;

use crate::model::LogEvent;
use crate::pipeline::Source;

pub struct TailSource {
    path: String,
    follow: bool,
    interval_ms: u64,
}

impl TailSource {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            follow: true,
            interval_ms: 500,
        }
    }

    pub fn with_interval(mut self, ms: u64) -> Self {
        self.interval_ms = ms;
        self
    }

    pub fn follow(mut self, follow: bool) -> Self {
        self.follow = follow;
        self
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub async fn read_lines(&self, from_end: bool) -> Result<Vec<LogEvent>> {
        let mut file = File::open(&self.path)
            .await
            .with_context(|| format!("无法打开文件: {}", self.path))?;

        if from_end {
            file.seek(SeekFrom::End(0)).await?;
        }

        let mut reader = BufReader::new(file);
        let mut events = Vec::new();
        let mut line = String::new();

        loop {
            let bytes_read = reader.read_line(&mut line).await?;
            if bytes_read == 0 {
                break;
            }
            let trimmed = line.trim_end().to_string();
            if !trimmed.is_empty() {
                let mut event = LogEvent::new().with_message(trimmed.clone());
                event.raw = Some(trimmed);
                event.insert_metadata("source_file", self.path.clone());
                events.push(event);
            }
            line.clear();
        }

        Ok(events)
    }

    pub async fn follow_stream(&self, tx: tokio::sync::mpsc::Sender<LogEvent>) -> Result<()> {
        let path = PathBuf::from(&self.path);
        let mut pos: u64 = 0;

        if let Ok(metadata) = std::fs::metadata(&path) {
            pos = metadata.len();
        }

        loop {
            {
                let file = match File::open(&path).await {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("打开文件失败: {}, {}ms 后重试", e, self.interval_ms);
                        sleep(Duration::from_millis(self.interval_ms)).await;
                        continue;
                    }
                };

                if let Ok(metadata) = file.metadata().await {
                    let len = metadata.len();
                    if len < pos {
                        pos = 0;
                    }
                }

                let mut reader = BufReader::new(file);
                reader.seek(SeekFrom::Start(pos)).await?;

                let mut line = String::new();
                loop {
                    let bytes_read = reader.read_line(&mut line).await?;
                    if bytes_read == 0 {
                        break;
                    }
                    pos += bytes_read as u64;
                    let trimmed = line.trim_end().to_string();
                    if !trimmed.is_empty() {
                        let mut event = LogEvent::new().with_message(trimmed.clone());
                        event.raw = Some(trimmed);
                        event.insert_metadata("source_file", self.path.clone());
                        let _ = tx.send(event).await;
                    }
                    line.clear();
                }
            }

            if !self.follow {
                break;
            }
            sleep(Duration::from_millis(self.interval_ms)).await;
        }

        Ok(())
    }
}

#[async_trait]
impl Source for TailSource {
    fn name(&self) -> &str {
        "tail"
    }

    async fn read(&self) -> Result<Vec<LogEvent>> {
        self.read_lines(false).await
    }
}
