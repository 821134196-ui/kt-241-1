use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::collections::HashSet;
use std::sync::Mutex;

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeduplicatorConfig {
    #[serde(default)]
    pub fields: Vec<String>,
    #[serde(default = "default_window")]
    pub max_entries: usize,
    #[serde(default)]
    pub use_message: bool,
}

fn default_window() -> usize {
    10000
}

impl Default for DeduplicatorConfig {
    fn default() -> Self {
        Self {
            fields: Vec::new(),
            max_entries: 10000,
            use_message: true,
        }
    }
}

pub struct DeduplicatorStage {
    seen: Mutex<HashSet<Vec<u8>>>,
    fields: Vec<String>,
    max_entries: usize,
    use_message: bool,
}

impl DeduplicatorStage {
    pub fn new(config: DeduplicatorConfig) -> Self {
        Self {
            seen: Mutex::new(HashSet::new()),
            fields: config.fields,
            max_entries: config.max_entries,
            use_message: config.use_message,
        }
    }

    fn compute_hash(&self, event: &LogEvent) -> Vec<u8> {
        let mut hasher = Sha256::new();

        if self.use_message {
            if let Some(msg) = &event.message {
                hasher.update(msg.as_bytes());
            }
        }

        for field in &self.fields {
            if let Some(value) = event.fields.get(field) {
                hasher.update(value.to_string().as_bytes());
            }
        }

        hasher.finalize().to_vec()
    }
}

#[async_trait]
impl Stage for DeduplicatorStage {
    fn name(&self) -> &str {
        "deduplicator"
    }

    async fn process(&self, event: LogEvent) -> StageResult {
        let hash = self.compute_hash(&event);
        let mut seen = self.seen.lock().unwrap();

        if seen.contains(&hash) {
            StageResult::Drop
        } else {
            if seen.len() >= self.max_entries {
                seen.clear();
            }
            seen.insert(hash);
            StageResult::Pass(event)
        }
    }
}
