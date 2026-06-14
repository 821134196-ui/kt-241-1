use regex::Regex;
use chrono::{DateTime, Utc};

use crate::model::LogEvent;
use crate::parser::LogParser;

pub struct ApacheParser {
    regex: Regex,
}

impl ApacheParser {
    pub fn new() -> Self {
        let pattern = r##"^(?P<remote_addr>\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3})\s+(?P<ident>\S+)\s+(?P<remote_user>\S+)\s+\[(?P<time_local>[^\]]+)\]\s+"(?P<request>[^"]+)"\s+(?P<status>\d+)\s+(?P<body_bytes_sent>\d+|-)"##;
        Self {
            regex: Regex::new(pattern).unwrap(),
        }
    }

    fn parse_time(time_str: &str) -> Option<DateTime<Utc>> {
        let fmt = "%d/%b/%Y:%H:%M:%S %z";
        DateTime::parse_from_str(time_str, fmt)
            .map(|dt| dt.with_timezone(&Utc))
            .ok()
    }
}

impl Default for ApacheParser {
    fn default() -> Self {
        Self::new()
    }
}

impl LogParser for ApacheParser {
    fn name(&self) -> &str {
        "apache"
    }

    fn parse(&self, line: &str) -> Option<LogEvent> {
        let caps = self.regex.captures(line)?;
        let mut event = LogEvent::new();
        event.raw = Some(line.to_string());

        if let Some(m) = caps.name("remote_addr") {
            event.insert_field("remote_addr", serde_json::Value::String(m.as_str().to_string()));
        }
        if let Some(m) = caps.name("remote_user") {
            event.insert_field("remote_user", serde_json::Value::String(m.as_str().to_string()));
        }
        if let Some(m) = caps.name("time_local") {
            if let Some(dt) = Self::parse_time(m.as_str()) {
                event.timestamp = Some(dt);
            }
            event.insert_field("time_local", serde_json::Value::String(m.as_str().to_string()));
        }
        if let Some(m) = caps.name("request") {
            event.message = Some(m.as_str().to_string());
            event.insert_field("request", serde_json::Value::String(m.as_str().to_string()));
        }
        if let Some(m) = caps.name("status") {
            if let Ok(status) = m.as_str().parse::<i64>() {
                event.insert_field("status", serde_json::Value::Number(serde_json::Number::from(status)));
                if status >= 500 {
                    event.level = Some("ERROR".to_string());
                } else if status >= 400 {
                    event.level = Some("WARN".to_string());
                } else {
                    event.level = Some("INFO".to_string());
                }
            }
        }
        if let Some(m) = caps.name("body_bytes_sent") {
            if m.as_str() != "-" {
                if let Ok(bytes) = m.as_str().parse::<i64>() {
                    event.insert_field("body_bytes_sent", serde_json::Value::Number(serde_json::Number::from(bytes)));
                }
            }
        }

        Some(event)
    }
}
