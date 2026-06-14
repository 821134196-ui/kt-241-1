use serde_json::Value;

use crate::model::LogEvent;
use crate::parser::LogParser;

pub struct JsonParser;

impl JsonParser {
    pub fn new() -> Self {
        Self
    }
}

impl Default for JsonParser {
    fn default() -> Self {
        Self::new()
    }
}

impl LogParser for JsonParser {
    fn name(&self) -> &str {
        "json"
    }

    fn parse(&self, line: &str) -> Option<LogEvent> {
        if let Ok(value) = serde_json::from_str::<Value>(line.trim()) {
            let mut event = LogEvent::from_json(&value);
            event.raw = Some(line.to_string());
            Some(event)
        } else {
            None
        }
    }
}
