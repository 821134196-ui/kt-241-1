use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldMapperConfig {
    pub mappings: HashMap<String, String>,
    #[serde(default)]
    pub remove_original: bool,
}

impl Default for FieldMapperConfig {
    fn default() -> Self {
        Self {
            mappings: HashMap::new(),
            remove_original: false,
        }
    }
}

pub struct FieldMapperStage {
    config: FieldMapperConfig,
}

impl FieldMapperStage {
    pub fn new(config: FieldMapperConfig) -> Self {
        Self { config }
    }

    fn get_value<'a>(&self, event: &'a LogEvent, source: &str) -> Option<Value> {
        match source {
            "message" => event.message.clone().map(Value::String),
            "level" => event.level.clone().map(Value::String),
            "timestamp" => event.timestamp.map(|ts| Value::String(ts.to_rfc3339())),
            other => event.fields.get(other).cloned(),
        }
    }

    fn set_value(&self, event: &mut LogEvent, target: &str, value: Value) {
        match target {
            "message" => {
                if let Some(s) = value.as_str() {
                    event.message = Some(s.to_string());
                }
            }
            "level" => {
                if let Some(s) = value.as_str() {
                    event.level = Some(s.to_string());
                }
            }
            other => {
                event.fields.insert(other.to_string(), value);
            }
        }
    }
}

#[async_trait]
impl Stage for FieldMapperStage {
    fn name(&self) -> &str {
        "field_mapper"
    }

    async fn process(&self, mut event: LogEvent) -> StageResult {
        let mut new_fields: Vec<(String, Value)> = Vec::new();
        let mut to_remove: Vec<String> = Vec::new();

        for (source, target) in &self.config.mappings {
            if let Some(value) = self.get_value(&event, source) {
                new_fields.push((target.clone(), value));
                if self.config.remove_original {
                    to_remove.push(source.clone());
                }
            }
        }

        for (target, value) in new_fields {
            self.set_value(&mut event, &target, value);
        }

        if self.config.remove_original {
            for key in to_remove {
                event.fields.remove(&key);
            }
        }

        StageResult::Pass(event)
    }
}
