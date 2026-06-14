use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, NaiveDateTime, Utc, TimeZone};

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimestampNormalizerConfig {
    #[serde(default = "default_timestamp_field")]
    pub source_field: String,
    pub source_format: Option<String>,
    #[serde(default = "default_target_field")]
    pub target_field: String,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default = "default_true")]
    pub use_current_if_missing: bool,
}

fn default_timestamp_field() -> String {
    "timestamp".to_string()
}

fn default_target_field() -> String {
    "@timestamp".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for TimestampNormalizerConfig {
    fn default() -> Self {
        Self {
            source_field: "timestamp".to_string(),
            source_format: None,
            target_field: "@timestamp".to_string(),
            timezone: None,
            use_current_if_missing: true,
        }
    }
}

pub struct TimestampNormalizerStage {
    config: TimestampNormalizerConfig,
}

impl TimestampNormalizerStage {
    pub fn new(config: TimestampNormalizerConfig) -> Self {
        Self { config }
    }

    fn parse_timestamp(&self, value: &str) -> Option<DateTime<Utc>> {
        if let Some(fmt) = &self.config.source_format {
            if let Ok(dt) = DateTime::parse_from_str(value, fmt) {
                return Some(dt.with_timezone(&Utc));
            }
            if let Ok(ndt) = NaiveDateTime::parse_from_str(value, fmt) {
                return Some(Utc.from_utc_datetime(&ndt));
            }
        }

        if let Ok(dt) = DateTime::parse_from_rfc3339(value) {
            return Some(dt.with_timezone(&Utc));
        }
        if let Ok(dt) = DateTime::parse_from_rfc2822(value) {
            return Some(dt.with_timezone(&Utc));
        }

        let common_formats = [
            "%Y-%m-%d %H:%M:%S",
            "%Y-%m-%dT%H:%M:%S",
            "%Y/%m/%d %H:%M:%S",
            "%d/%b/%Y:%H:%M:%S %z",
            "%Y-%m-%d %H:%M:%S%.f",
        ];

        for fmt in &common_formats {
            if let Ok(ndt) = NaiveDateTime::parse_from_str(value, fmt) {
                return Some(Utc.from_utc_datetime(&ndt));
            }
        }

        if let Ok(ts) = value.parse::<i64>() {
            if ts > 1_000_000_000_000 {
                return Some(Utc.timestamp_millis_opt(ts).single()?);
            }
            if ts > 1_000_000_000 {
                return Some(Utc.timestamp_opt(ts, 0).single()?);
            }
        }

        None
    }
}

#[async_trait]
impl Stage for TimestampNormalizerStage {
    fn name(&self) -> &str {
        "timestamp_normalizer"
    }

    async fn process(&self, mut event: LogEvent) -> StageResult {
        let mut parsed_ts: Option<DateTime<Utc>> = None;

        if let Some(ts) = event.timestamp {
            parsed_ts = Some(ts);
        } else if let Some(field_val) = event.fields.get(&self.config.source_field) {
            if let Some(s) = field_val.as_str() {
                parsed_ts = self.parse_timestamp(s);
            }
        }

        if parsed_ts.is_none() && self.config.use_current_if_missing {
            parsed_ts = Some(Utc::now());
        }

        if let Some(ts) = parsed_ts {
            event.timestamp = Some(ts);
            event.insert_field(
                &self.config.target_field,
                serde_json::Value::String(ts.to_rfc3339()),
            );
        }

        StageResult::Pass(event)
    }
}
