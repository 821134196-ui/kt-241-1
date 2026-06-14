use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use anyhow::Result;

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};
use crate::parser::{JsonParser, NginxParser, ApacheParser, SyslogParser, RegexParser, LogParser, ParserType};
use crate::input::{FormatDetector, LogFormat};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParserConfig {
    #[serde(default = "default_auto")]
    pub format: String,
    pub pattern: Option<String>,
    pub field_map: Option<HashMap<String, String>>,
}

fn default_auto() -> String {
    "auto".to_string()
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            format: "auto".to_string(),
            pattern: None,
            field_map: None,
        }
    }
}

pub struct ParserStage {
    parser: Arc<dyn LogParser>,
    format: ParserType,
    detector: Option<FormatDetector>,
}

impl ParserStage {
    pub fn new(config: ParserConfig) -> Result<Self> {
        let parser_type = ParserType::from_str(&config.format);
        let parser: Arc<dyn LogParser> = match &parser_type {
            ParserType::Json => Arc::new(JsonParser::new()),
            ParserType::Nginx => Arc::new(NginxParser::new()),
            ParserType::Apache => Arc::new(ApacheParser::new()),
            ParserType::Syslog => Arc::new(SyslogParser::new()),
            ParserType::Regex(pattern) => {
                if let Some(fm) = &config.field_map {
                    Arc::new(RegexParser::with_field_map(pattern, fm.clone())?)
                } else {
                    Arc::new(RegexParser::new(pattern)?)
                }
            }
            ParserType::Auto => Arc::new(JsonParser::new()),
        };

        let detector = if matches!(parser_type, ParserType::Auto) {
            Some(FormatDetector::new())
        } else {
            None
        };

        Ok(Self {
            parser,
            format: parser_type,
            detector,
        })
    }

    fn parse_with_detect(&self, event: &LogEvent) -> LogEvent {
        let raw = event.raw.as_deref().or_else(|| event.message.as_deref());
        let line = match raw {
            Some(l) => l,
            None => return event.clone(),
        };

        if let Some(detector) = &self.detector {
            match detector.detect(line) {
                LogFormat::Json => JsonParser::new().parse_line(line),
                LogFormat::Nginx => NginxParser::new().parse_line(line),
                LogFormat::Apache => ApacheParser::new().parse_line(line),
                LogFormat::Syslog => SyslogParser::new().parse_line(line),
                _ => self.parser.parse_line(line),
            }
        } else {
            self.parser.parse_line(line)
        }
    }
}

#[async_trait]
impl Stage for ParserStage {
    fn name(&self) -> &str {
        "parser"
    }

    async fn process(&self, event: LogEvent) -> StageResult {
        let parsed = self.parse_with_detect(&event);
        StageResult::Pass(parsed)
    }
}

impl ParserType {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "json" => ParserType::Json,
            "nginx" => ParserType::Nginx,
            "apache" => ParserType::Apache,
            "syslog" => ParserType::Syslog,
            "auto" => ParserType::Auto,
            other => ParserType::Regex(other.to_string()),
        }
    }
}
