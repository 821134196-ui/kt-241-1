use regex::Regex;
use chrono::{DateTime, NaiveDateTime, Utc, TimeZone, Datelike};

use crate::model::LogEvent;
use crate::parser::LogParser;

pub struct SyslogParser {
    rfc3164_regex: Regex,
    rfc5424_regex: Regex,
}

impl SyslogParser {
    pub fn new() -> Self {
        let rfc3164 = r"^(?:<(?P<pri>\d{1,3})>)?(?P<timestamp>Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\s+(?P<day>\d{1,2})\s+(?P<time>\d{2}:\d{2}:\d{2})\s+(?P<hostname>\S+)\s+(?P<process>[^\[:\s]+)(?:\[(?P<pid>\d+)\])?:\s+(?P<message>.*)$";
        let rfc5424 = r"^<(?P<pri>\d{1,3})>\d\s+(?P<timestamp>\S+)\s+(?P<hostname>\S+)\s+(?P<appname>\S+)\s+(?P<procid>\S+)\s+(?P<msgid>\S+)\s+(?P<message>.*)$";
        Self {
            rfc3164_regex: Regex::new(rfc3164).unwrap(),
            rfc5424_regex: Regex::new(rfc5424).unwrap(),
        }
    }

    fn parse_rfc3164_time(month: &str, day: &str, time: &str) -> Option<DateTime<Utc>> {
        let current_year = Utc::now().year();
        let time_str = format!("{} {} {} {}", current_year, month, day, time);
        NaiveDateTime::parse_from_str(&time_str, "%Y %b %d %H:%M:%S")
            .ok()
            .map(|nd| Utc.from_utc_datetime(&nd))
    }

    fn parse_rfc5424_time(ts: &str) -> Option<DateTime<Utc>> {
        if ts == "-" {
            return None;
        }
        DateTime::parse_from_rfc3339(ts)
            .map(|dt| dt.with_timezone(&Utc))
            .ok()
    }

    fn pri_to_level(pri: u8) -> String {
        let severity = pri & 0x07;
        match severity {
            0 => "EMERG",
            1 => "ALERT",
            2 => "CRIT",
            3 => "ERROR",
            4 => "WARN",
            5 => "NOTICE",
            6 => "INFO",
            7 => "DEBUG",
            _ => "INFO",
        }.to_string()
    }
}

impl Default for SyslogParser {
    fn default() -> Self {
        Self::new()
    }
}

impl LogParser for SyslogParser {
    fn name(&self) -> &str {
        "syslog"
    }

    fn parse(&self, line: &str) -> Option<LogEvent> {
        if let Some(caps) = self.rfc5424_regex.captures(line) {
            let mut event = LogEvent::new();
            event.raw = Some(line.to_string());

            if let Some(m) = caps.name("pri") {
                if let Ok(pri) = m.as_str().parse::<u8>() {
                    event.level = Some(Self::pri_to_level(pri));
                    event.insert_field("priority", serde_json::Value::Number(serde_json::Number::from(pri)));
                    event.insert_field("facility", serde_json::Value::Number(serde_json::Number::from(pri >> 3)));
                }
            }
            if let Some(m) = caps.name("timestamp") {
                if let Some(dt) = Self::parse_rfc5424_time(m.as_str()) {
                    event.timestamp = Some(dt);
                }
            }
            if let Some(m) = caps.name("hostname") {
                event.insert_field("hostname", serde_json::Value::String(m.as_str().to_string()));
            }
            if let Some(m) = caps.name("appname") {
                event.insert_field("appname", serde_json::Value::String(m.as_str().to_string()));
            }
            if let Some(m) = caps.name("message") {
                event.message = Some(m.as_str().to_string());
            }

            return Some(event);
        }

        if let Some(caps) = self.rfc3164_regex.captures(line) {
            let mut event = LogEvent::new();
            event.raw = Some(line.to_string());

            if let Some(m) = caps.name("pri") {
                if let Ok(pri) = m.as_str().parse::<u8>() {
                    event.level = Some(Self::pri_to_level(pri));
                    event.insert_field("priority", serde_json::Value::Number(serde_json::Number::from(pri)));
                }
            }
            if let (Some(mon), Some(day), Some(time)) = (
                caps.name("timestamp").map(|m| m.as_str()),
                caps.name("day").map(|m| m.as_str()),
                caps.name("time").map(|m| m.as_str()),
            ) {
                if let Some(dt) = Self::parse_rfc3164_time(mon, day, time) {
                    event.timestamp = Some(dt);
                }
            }
            if let Some(m) = caps.name("hostname") {
                event.insert_field("hostname", serde_json::Value::String(m.as_str().to_string()));
            }
            if let Some(m) = caps.name("process") {
                event.insert_field("process", serde_json::Value::String(m.as_str().to_string()));
            }
            if let Some(m) = caps.name("pid") {
                if let Ok(pid) = m.as_str().parse::<i64>() {
                    event.insert_field("pid", serde_json::Value::Number(serde_json::Number::from(pid)));
                }
            }
            if let Some(m) = caps.name("message") {
                event.message = Some(m.as_str().to_string());
            }

            return Some(event);
        }

        None
    }
}
