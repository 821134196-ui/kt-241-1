use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{Value, Map};
use std::collections::BTreeMap;

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlattenConfig {
    #[serde(default = "default_separator")]
    pub separator: String,
    #[serde(default = "default_max_depth")]
    pub max_depth: usize,
    #[serde(default)]
    pub fields: Option<Vec<String>>,
}

fn default_separator() -> String {
    ".".to_string()
}

fn default_max_depth() -> usize {
    10
}

impl Default for FlattenConfig {
    fn default() -> Self {
        Self {
            separator: ".".to_string(),
            max_depth: 10,
            fields: None,
        }
    }
}

pub struct FlattenStage {
    config: FlattenConfig,
}

impl FlattenStage {
    pub fn new(config: FlattenConfig) -> Self {
        Self { config }
    }

    fn flatten_object(
        &self,
        obj: &Map<String, Value>,
        prefix: &str,
        depth: usize,
    ) -> BTreeMap<String, Value> {
        let mut result = BTreeMap::new();

        if depth >= self.config.max_depth {
            for (k, v) in obj {
                let key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{}{}{}", prefix, self.config.separator, k)
                };
                result.insert(key, v.clone());
            }
            return result;
        }

        for (k, v) in obj {
            let key = if prefix.is_empty() {
                k.clone()
            } else {
                format!("{}{}{}", prefix, self.config.separator, k)
            };

            match v {
                Value::Object(inner) => {
                    let flattened = self.flatten_object(inner, &key, depth + 1);
                    result.extend(flattened);
                }
                Value::Array(arr) => {
                    for (i, item) in arr.iter().enumerate() {
                        let array_key = format!("{}[{}]", key, i);
                        match item {
                            Value::Object(inner) => {
                                let flattened = self.flatten_object(inner, &array_key, depth + 1);
                                result.extend(flattened);
                            }
                            _ => {
                                result.insert(array_key, item.clone());
                            }
                        }
                    }
                    if arr.is_empty() {
                        result.insert(key, Value::Array(vec![]));
                    }
                }
                _ => {
                    result.insert(key, v.clone());
                }
            }
        }

        result
    }
}

#[async_trait]
impl Stage for FlattenStage {
    fn name(&self) -> &str {
        "flatten"
    }

    async fn process(&self, mut event: LogEvent) -> StageResult {
        let fields_to_process: Vec<String> = match &self.config.fields {
            Some(fields) => fields.clone(),
            None => event
                .fields
                .iter()
                .filter_map(|(k, v)| {
                    if matches!(v, Value::Object(_) | Value::Array(_)) {
                        Some(k.clone())
                    } else {
                        None
                    }
                })
                .collect(),
        };

        let mut new_fields: BTreeMap<String, Value> = BTreeMap::new();

        for field_name in &fields_to_process {
            if let Some(value) = event.fields.remove(field_name) {
                match value {
                    Value::Object(obj) => {
                        let flattened = self.flatten_object(&obj, field_name, 1);
                        new_fields.extend(flattened);
                    }
                    Value::Array(arr) => {
                        for (i, item) in arr.iter().enumerate() {
                            let key = format!("{}[{}]", field_name, i);
                            match item {
                                Value::Object(inner) => {
                                    let flattened = self.flatten_object(inner, &key, 1);
                                    new_fields.extend(flattened);
                                }
                                _ => {
                                    new_fields.insert(key, item.clone());
                                }
                            }
                        }
                    }
                    _ => {
                        new_fields.insert(field_name.clone(), value);
                    }
                }
            }
        }

        event.fields.extend(new_fields);
        StageResult::Pass(event)
    }
}
