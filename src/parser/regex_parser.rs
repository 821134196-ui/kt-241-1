use regex::{Regex, Captures};

use crate::model::LogEvent;
use crate::parser::LogParser;

pub struct RegexParser {
    regex: Regex,
    field_map: Option<std::collections::HashMap<String, String>>,
}

impl RegexParser {
    pub fn new(pattern: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            regex: Regex::new(pattern)?,
            field_map: None,
        })
    }

    pub fn with_field_map(
        pattern: &str,
        field_map: std::collections::HashMap<String, String>,
    ) -> Result<Self, regex::Error> {
        Ok(Self {
            regex: Regex::new(pattern)?,
            field_map: Some(field_map),
        })
    }

    fn apply_captures(&self, caps: &Captures) -> LogEvent {
        let mut event = LogEvent::new();

        for name in self.regex.capture_names().flatten() {
            if let Some(m) = caps.name(name) {
                let value = m.as_str().to_string();
                let target_field = self
                    .field_map
                    .as_ref()
                    .and_then(|fm| fm.get(name))
                    .cloned()
                    .unwrap_or_else(|| name.to_string());

                match target_field.as_str() {
                    "message" | "msg" => {
                        event.message = Some(value);
                    }
                    "level" | "log_level" | "severity" => {
                        event.level = Some(value);
                    }
                    "timestamp" | "time" => {
                        event.insert_field("timestamp", serde_json::Value::String(value));
                    }
                    _ => {
                        event.insert_field(&target_field, serde_json::Value::String(value));
                    }
                }
            }
        }

        event
    }
}

impl LogParser for RegexParser {
    fn name(&self) -> &str {
        "regex"
    }

    fn parse(&self, line: &str) -> Option<LogEvent> {
        let caps = self.regex.captures(line)?;
        let mut event = self.apply_captures(&caps);
        event.raw = Some(line.to_string());
        Some(event)
    }
}
