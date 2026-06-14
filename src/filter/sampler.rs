use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplerConfig {
    pub rate: f64,
    #[serde(default)]
    pub seed: Option<u64>,
}

impl Default for SamplerConfig {
    fn default() -> Self {
        Self {
            rate: 1.0,
            seed: None,
        }
    }
}

pub struct SamplerStage {
    rate: f64,
}

impl SamplerStage {
    pub fn new(config: SamplerConfig) -> Self {
        Self {
            rate: config.rate.clamp(0.0, 1.0),
        }
    }
}

#[async_trait]
impl Stage for SamplerStage {
    fn name(&self) -> &str {
        "sampler"
    }

    async fn process(&self, event: LogEvent) -> StageResult {
        if self.rate >= 1.0 {
            return StageResult::Pass(event);
        }
        if self.rate <= 0.0 {
            return StageResult::Drop;
        }

        let r: f64 = rand::random();
        if r < self.rate {
            StageResult::Pass(event)
        } else {
            StageResult::Drop
        }
    }
}
