use regex::Regex;
use chrono::{DateTime, NaiveDateTime, Utc};

use crate::model::LogEvent;
use crate::parser::LogParser;

pub struct NginxParser {
    regex: Regex,
}

impl NginxParser {
    pub fn new() -> Self {
        let pattern = r##"^(?P<remote_addr>\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3})\s+-\s+(?P<remote_user>\S+)\s+\[(?P<time_local>[^\]]+)\]\s+"(?P<request>[^"]+)"\s+(?P<status>\d+)\s+(?P<body_bytes_sent>\d+)\s+"(?P<http_referer>[^"]*)"\s+"(?P<http_user_agent>[^"]*)""##;
        Self {
            regex: Regex::new(pattern).unwrap(),
        }
    }

    pub fn with_pattern(pattern: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            regex: Regex::new(pattern)?,
        })
    }

    fn parse_time(time_str: &str) -> Option<DateTime<Utc>> {
        let fmt = "%d/%b/%Y:%H:%M:%S %z";
        DateTime::parse_from_str(time_str, fmt)
            .map(|dt| dt.with_timezone(&Utc))
            .ok()
            .or_else(|| {
                NaiveDateTime::parse_from_str(time_str, "%d/%b/%Y:%H:%M:%S")
                    .ok()
                    .map(|nd| DateTime::<Utc>::from_naive_utc_and_offset(nd, Utc))
            })
    }
}

impl Default for NginxParser {
    fn default() -> Self {
        Self::new()
    }
}

impl LogParser for NginxParser {
    fn name(&self) -> &str {
        "nginx"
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
            let parts: Vec<&str> = m.as_str().split_whitespace().collect();
            if parts.len() >= 1 {
                event.insert_field("method", serde_json::Value::String(parts[0].to_string()));
            }
            if parts.len() >= 2 {
                event.insert_field("path", serde_json::Value::String(parts[1].to_string()));
            }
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
            if let Ok(bytes) = m.as_str().parse::<i64>() {
                event.insert_field("body_bytes_sent", serde_json::Value::Number(serde_json::Number::from(bytes)));
            }
        }
        if let Some(m) = caps.name("http_referer") {
            event.insert_field("http_referer", serde_json::Value::String(m.as_str().to_string()));
        }
        if let Some(m) = caps.name("http_user_agent") {
            event.insert_field("http_user_agent", serde_json::Value::String(m.as_str().to_string()));
        }

        Some(event)
    }
}
