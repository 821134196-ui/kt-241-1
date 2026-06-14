use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelFilterConfig {
    pub min_level: String,
    #[serde(default = "default_levels")]
    pub levels: Vec<String>,
}

fn default_levels() -> Vec<String> {
    vec![
        "DEBUG".to_string(),
        "INFO".to_string(),
        "NOTICE".to_string(),
        "WARN".to_string(),
        "ERROR".to_string(),
        "CRIT".to_string(),
        "ALERT".to_string(),
        "EMERG".to_string(),
    ]
}

impl Default for LevelFilterConfig {
    fn default() -> Self {
        Self {
            min_level: "INFO".to_string(),
            levels: default_levels(),
        }
    }
}

pub struct LevelFilterStage {
    min_level_idx: usize,
    levels: Vec<String>,
}

impl LevelFilterStage {
    pub fn new(config: LevelFilterConfig) -> Self {
        let min_level_idx = config
            .levels
            .iter()
            .position(|l| l.to_uppercase() == config.min_level.to_uppercase())
            .unwrap_or(1);
        Self {
            min_level_idx,
            levels: config.levels,
        }
    }

    fn level_index(&self, level: &str) -> Option<usize> {
        self.levels
            .iter()
            .position(|l| l.to_uppercase() == level.to_uppercase())
    }
}

#[async_trait]
impl Stage for LevelFilterStage {
    fn name(&self) -> &str {
        "level_filter"
    }

    async fn process(&self, event: LogEvent) -> StageResult {
        match &event.level {
            Some(level) => match self.level_index(level) {
                Some(idx) if idx >= self.min_level_idx => StageResult::Pass(event),
                Some(_) => StageResult::Drop,
                None => StageResult::Pass(event),
            },
            None => StageResult::Pass(event),
        }
    }
}
