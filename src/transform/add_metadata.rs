use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddMetadataConfig {
    #[serde(default)]
    pub add_hostname: bool,
    #[serde(default)]
    pub add_pipeline_name: Option<String>,
    #[serde(default)]
    pub static_fields: HashMap<String, String>,
    #[serde(default = "default_true")]
    pub add_timestamp: bool,
}

fn default_true() -> bool {
    true
}

impl Default for AddMetadataConfig {
    fn default() -> Self {
        Self {
            add_hostname: true,
            add_pipeline_name: None,
            static_fields: HashMap::new(),
            add_timestamp: true,
        }
    }
}

pub struct AddMetadataStage {
    config: AddMetadataConfig,
    hostname: String,
}

impl AddMetadataStage {
    pub fn new(config: AddMetadataConfig) -> Self {
        let hostname = std::env::var("HOSTNAME")
            .or_else(|_| std::env::var("COMPUTERNAME"))
            .unwrap_or_else(|_| "unknown".to_string());
        Self { config, hostname }
    }

    fn get_hostname() -> String {
        hostname::get()
            .ok()
            .and_then(|h| h.into_string().ok())
            .unwrap_or_else(|| {
                std::env::var("HOSTNAME")
                    .or_else(|_| std::env::var("COMPUTERNAME"))
                    .unwrap_or_else(|_| "unknown".to_string())
            })
    }
}

#[async_trait]
impl Stage for AddMetadataStage {
    fn name(&self) -> &str {
        "add_metadata"
    }

    async fn process(&self, mut event: LogEvent) -> StageResult {
        if self.config.add_hostname {
            event.insert_metadata("host", self.hostname.clone());
            event.insert_field("host", serde_json::Value::String(self.hostname.clone()));
        }

        if let Some(pipeline_name) = &self.config.add_pipeline_name {
            event.insert_metadata("pipeline", pipeline_name.clone());
            event.insert_field("pipeline", serde_json::Value::String(pipeline_name.clone()));
        }

        for (k, v) in &self.config.static_fields {
            event.insert_metadata(k, v.clone());
            event.insert_field(k, serde_json::Value::String(v.clone()));
        }

        if self.config.add_timestamp && event.timestamp.is_none() {
            event.timestamp = Some(chrono::Utc::now());
        }

        StageResult::Pass(event)
    }
}
