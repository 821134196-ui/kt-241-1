use serde::{Deserialize, Serialize};
use regex::Regex;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum LogFormat {
    Json,
    Nginx,
    Apache,
    Syslog,
    CustomRegex,
    Unknown,
}

impl LogFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogFormat::Json => "json",
            LogFormat::Nginx => "nginx",
            LogFormat::Apache => "apache",
            LogFormat::Syslog => "syslog",
            LogFormat::CustomRegex => "custom_regex",
            LogFormat::Unknown => "unknown",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "json" => LogFormat::Json,
            "nginx" => LogFormat::Nginx,
            "apache" => LogFormat::Apache,
            "syslog" => LogFormat::Syslog,
            "custom" | "custom_regex" | "regex" => LogFormat::CustomRegex,
            _ => LogFormat::Unknown,
        }
    }
}

pub struct FormatDetector {
    json_regex: Regex,
    nginx_regex: Regex,
    apache_regex: Regex,
    syslog_regex: Regex,
}

impl Default for FormatDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl FormatDetector {
    pub fn new() -> Self {
        Self {
            json_regex: Regex::new(r"^\s*\{").unwrap(),
            nginx_regex: Regex::new(r"^\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\s+-\s+").unwrap(),
            apache_regex: Regex::new(r"^\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\s+\S+\s+\S+\s+\[").unwrap(),
            syslog_regex: Regex::new(r"^(?:<\d+>)?(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\s+\d{1,2}\s+\d{2}:\d{2}:\d{2}").unwrap(),
        }
    }

    pub fn detect(&self, line: &str) -> LogFormat {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return LogFormat::Unknown;
        }

        if self.json_regex.is_match(trimmed) {
            if serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
                return LogFormat::Json;
            }
        }

        if self.nginx_regex.is_match(trimmed) {
            return LogFormat::Nginx;
        }

        if self.apache_regex.is_match(trimmed) {
            return LogFormat::Apache;
        }

        if self.syslog_regex.is_match(trimmed) {
            return LogFormat::Syslog;
        }

        LogFormat::Unknown
    }

    pub fn detect_batch(&self, lines: &[String]) -> LogFormat {
        let mut scores = std::collections::HashMap::new();
        scores.insert(LogFormat::Json, 0);
        scores.insert(LogFormat::Nginx, 0);
        scores.insert(LogFormat::Apache, 0);
        scores.insert(LogFormat::Syslog, 0);

        for line in lines.iter().take(100) {
            let fmt = self.detect(line);
            if fmt != LogFormat::Unknown {
                *scores.entry(fmt).or_insert(0) += 1;
            }
        }

        scores
            .into_iter()
            .max_by_key(|(_, v)| *v)
            .filter(|(_, v)| *v > 0)
            .map(|(k, _)| k)
            .unwrap_or(LogFormat::Unknown)
    }
}
