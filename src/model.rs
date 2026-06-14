use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct LogEvent {
    pub timestamp: Option<DateTime<Utc>>,
    pub level: Option<String>,
    pub message: Option<String>,
    pub fields: BTreeMap<String, Value>,
    pub metadata: BTreeMap<String, String>,
    #[serde(skip)]
    pub raw: Option<String>,
}

impl LogEvent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_message(mut self, msg: impl Into<String>) -> Self {
        self.message = Some(msg.into());
        self
    }

    pub fn with_timestamp(mut self, ts: DateTime<Utc>) -> Self {
        self.timestamp = Some(ts);
        self
    }

    pub fn with_level(mut self, level: impl Into<String>) -> Self {
        self.level = Some(level.into());
        self
    }

    pub fn insert_field(&mut self, key: impl Into<String>, value: Value) {
        self.fields.insert(key.into(), value);
    }

    pub fn get_field(&self, key: &str) -> Option<&Value> {
        self.fields.get(key)
    }

    pub fn insert_metadata(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.metadata.insert(key.into(), value.into());
    }

    pub fn to_json(&self) -> Value {
        let mut map = serde_json::Map::new();
        if let Some(ts) = &self.timestamp {
            map.insert("@timestamp".to_string(), Value::String(ts.to_rfc3339()));
        }
        if let Some(level) = &self.level {
            map.insert("level".to_string(), Value::String(level.clone()));
        }
        if let Some(msg) = &self.message {
            map.insert("message".to_string(), Value::String(msg.clone()));
        }
        for (k, v) in &self.fields {
            map.insert(k.clone(), v.clone());
        }
        if !self.metadata.is_empty() {
            let mut meta = serde_json::Map::new();
            for (k, v) in &self.metadata {
                meta.insert(k.clone(), Value::String(v.clone()));
            }
            map.insert("_meta".to_string(), Value::Object(meta));
        }
        Value::Object(map)
    }

    pub fn from_json(value: &Value) -> Self {
        let mut event = LogEvent::new();
        if let Some(obj) = value.as_object() {
            for (k, v) in obj {
                match k.as_str() {
                    "@timestamp" | "timestamp" => {
                        if let Some(s) = v.as_str() {
                            if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
                                event.timestamp = Some(dt.with_timezone(&Utc));
                            }
                        }
                    }
                    "level" | "log_level" | "severity" => {
                        if let Some(s) = v.as_str() {
                            event.level = Some(s.to_string());
                        }
                    }
                    "message" | "msg" | "log" => {
                        if let Some(s) = v.as_str() {
                            event.message = Some(s.to_string());
                        }
                    }
                    "_meta" => {
                        if let Some(meta_obj) = v.as_object() {
                            for (mk, mv) in meta_obj {
                                if let Some(s) = mv.as_str() {
                                    event.metadata.insert(mk.clone(), s.to_string());
                                }
                            }
                        }
                    }
                    _ => {
                        event.fields.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        event
    }
}
