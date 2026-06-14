use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use anyhow::Result;

use crate::model::LogEvent;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StageResult {
    Pass(LogEvent),
    Drop,
    Error(String),
}

#[async_trait]
pub trait Stage: Send + Sync {
    fn name(&self) -> &str;
    async fn process(&self, event: LogEvent) -> StageResult;
}

#[async_trait]
pub trait Source: Send + Sync {
    fn name(&self) -> &str;
    async fn read(&self) -> Result<Vec<LogEvent>>;
}

#[async_trait]
pub trait Sink: Send + Sync {
    fn name(&self) -> &str;
    async fn write(&self, events: Vec<LogEvent>) -> Result<()>;
}

pub struct Pipeline {
    stages: Vec<Arc<dyn Stage>>,
    source: Option<Arc<dyn Source>>,
    sinks: Vec<Arc<dyn Sink>>,
    batch_size: usize,
}

impl Pipeline {
    pub fn new() -> Self {
        Self {
            stages: Vec::new(),
            source: None,
            sinks: Vec::new(),
            batch_size: 100,
        }
    }

    pub fn with_batch_size(mut self, size: usize) -> Self {
        self.batch_size = size;
        self
    }

    pub fn set_source(&mut self, source: Arc<dyn Source>) {
        self.source = Some(source);
    }

    pub fn add_stage(&mut self, stage: Arc<dyn Stage>) {
        self.stages.push(stage);
    }

    pub fn add_sink(&mut self, sink: Arc<dyn Sink>) {
        self.sinks.push(sink);
    }

    pub async fn process_event(&self, event: LogEvent) -> Option<LogEvent> {
        let mut current = event;
        for stage in &self.stages {
            match stage.process(current).await {
                StageResult::Pass(e) => current = e,
                StageResult::Drop => return None,
                StageResult::Error(err) => {
                    eprintln!("[{}] Stage error: {}", stage.name(), err);
                    return None;
                }
            }
        }
        Some(current)
    }

    pub async fn process_batch(&self, events: Vec<LogEvent>) -> Vec<LogEvent> {
        let mut results = Vec::new();
        for event in events {
            if let Some(e) = self.process_event(event).await {
                results.push(e);
            }
        }
        results
    }

    pub async fn run_once(&self) -> Result<()> {
        if let Some(source) = &self.source {
            let events = source.read().await?;
            let processed = self.process_batch(events).await;
            if !processed.is_empty() && !self.sinks.is_empty() {
                for sink in &self.sinks {
                    sink.write(processed.clone()).await?;
                }
            }
        }
        Ok(())
    }

    pub fn stages(&self) -> &[Arc<dyn Stage>] {
        &self.stages
    }

    pub fn sinks(&self) -> &[Arc<dyn Sink>] {
        &self.sinks
    }
}

impl Default for Pipeline {
    fn default() -> Self {
        Self::new()
    }
}

pub struct PipelineBuilder {
    pipeline: Pipeline,
}

impl PipelineBuilder {
    pub fn new() -> Self {
        Self {
            pipeline: Pipeline::new(),
        }
    }

    pub fn batch_size(mut self, size: usize) -> Self {
        self.pipeline.batch_size = size;
        self
    }

    pub fn source(mut self, source: Arc<dyn Source>) -> Self {
        self.pipeline.source = Some(source);
        self
    }

    pub fn stage(mut self, stage: Arc<dyn Stage>) -> Self {
        self.pipeline.stages.push(stage);
        self
    }

    pub fn sink(mut self, sink: Arc<dyn Sink>) -> Self {
        self.pipeline.sinks.push(sink);
        self
    }

    pub fn build(self) -> Pipeline {
        self.pipeline
    }
}

impl Default for PipelineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct BufferedSink {
    inner: Arc<dyn Sink>,
    buffer: Arc<Mutex<Vec<LogEvent>>>,
    capacity: usize,
}

impl BufferedSink {
    pub fn new(inner: Arc<dyn Sink>, capacity: usize) -> Self {
        Self {
            inner,
            buffer: Arc::new(Mutex::new(Vec::with_capacity(capacity))),
            capacity,
        }
    }

    pub async fn flush(&self) -> Result<()> {
        let mut buf = self.buffer.lock().await;
        if !buf.is_empty() {
            let events = std::mem::replace(&mut *buf, Vec::with_capacity(self.capacity));
            self.inner.write(events).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl Sink for BufferedSink {
    fn name(&self) -> &str {
        "buffered_sink"
    }

    async fn write(&self, events: Vec<LogEvent>) -> Result<()> {
        let mut buf = self.buffer.lock().await;
        buf.extend(events);
        if buf.len() >= self.capacity {
            let to_flush = std::mem::replace(&mut *buf, Vec::with_capacity(self.capacity));
            drop(buf);
            self.inner.write(to_flush).await?;
        }
        Ok(())
    }
}
