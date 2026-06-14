use serde::{Deserialize, Serialize};

pub mod json_parser;
pub mod nginx_parser;
pub mod apache_parser;
pub mod syslog_parser;
pub mod regex_parser;
pub mod parse_stage;

pub use json_parser::JsonParser;
pub use nginx_parser::NginxParser;
pub use apache_parser::ApacheParser;
pub use syslog_parser::SyslogParser;
pub use regex_parser::RegexParser;
pub use parse_stage::{ParserStage, ParserConfig};

use crate::model::LogEvent;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ParserType {
    Json,
    Nginx,
    Apache,
    Syslog,
    Regex(String),
    Auto,
}

impl Default for ParserType {
    fn default() -> Self {
        ParserType::Auto
    }
}

pub trait LogParser: Send + Sync {
    fn name(&self) -> &str;
    fn parse(&self, line: &str) -> Option<LogEvent>;

    fn parse_line(&self, line: &str) -> LogEvent {
        match self.parse(line) {
            Some(e) => e,
            None => {
                let mut event = LogEvent::new().with_message(line.to_string());
                event.raw = Some(line.to_string());
                event.insert_metadata("parse_error", "true");
                event
            }
        }
    }
}
