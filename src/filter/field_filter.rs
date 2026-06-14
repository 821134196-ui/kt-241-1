use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use regex::Regex;

use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Equals,
    NotEquals,
    Contains,
    NotContains,
    Matches,
    Exists,
    NotExists,
    GreaterThan,
    LessThan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldCondition {
    pub field: String,
    pub operator: FilterOperator,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldFilterConfig {
    pub conditions: Vec<FieldCondition>,
    #[serde(default)]
    pub match_all: bool,
}

impl Default for FieldFilterConfig {
    fn default() -> Self {
        Self {
            conditions: Vec::new(),
            match_all: false,
        }
    }
}

pub struct FieldFilterStage {
    conditions: Vec<FieldCondition>,
    match_all: bool,
    regex_cache: std::collections::HashMap<String, Regex>,
}

impl FieldFilterStage {
    pub fn new(config: FieldFilterConfig) -> Result<Self, regex::Error> {
        let mut regex_cache = std::collections::HashMap::new();
        for cond in &config.conditions {
            if cond.operator == FilterOperator::Matches {
                if let Some(pattern) = &cond.value {
                    regex_cache.insert(cond.field.clone(), Regex::new(pattern)?);
                }
            }
        }
        Ok(Self {
            conditions: config.conditions,
            match_all: config.match_all,
            regex_cache,
        })
    }

    fn get_field_value<'a>(&self, event: &'a LogEvent, field: &str) -> Option<String> {
        match field {
            "message" => event.message.clone(),
            "level" => event.level.clone(),
            other => event
                .fields
                .get(other)
                .and_then(|v| match v {
                    serde_json::Value::String(s) => Some(s.clone()),
                    serde_json::Value::Number(n) => Some(n.to_string()),
                    serde_json::Value::Bool(b) => Some(b.to_string()),
                    _ => None,
                }),
        }
    }

    fn check_condition(&self, event: &LogEvent, cond: &FieldCondition) -> bool {
        let field_value = self.get_field_value(event, &cond.field);

        match cond.operator {
            FilterOperator::Exists => field_value.is_some(),
            FilterOperator::NotExists => field_value.is_none(),
            FilterOperator::Equals => match (&field_value, &cond.value) {
                (Some(fv), Some(cv)) => fv == cv,
                _ => false,
            },
            FilterOperator::NotEquals => match (&field_value, &cond.value) {
                (Some(fv), Some(cv)) => fv != cv,
                _ => true,
            },
            FilterOperator::Contains => match (&field_value, &cond.value) {
                (Some(fv), Some(cv)) => fv.contains(cv),
                _ => false,
            },
            FilterOperator::NotContains => match (&field_value, &cond.value) {
                (Some(fv), Some(cv)) => !fv.contains(cv),
                _ => true,
            },
            FilterOperator::Matches => match (&field_value, self.regex_cache.get(&cond.field)) {
                (Some(fv), Some(re)) => re.is_match(fv),
                _ => false,
            },
            FilterOperator::GreaterThan => match (&field_value, &cond.value) {
                (Some(fv), Some(cv)) => {
                    if let (Ok(f), Ok(c)) = (fv.parse::<f64>(), cv.parse::<f64>()) {
                        f > c
                    } else {
                        fv.as_str() > cv.as_str()
                    }
                }
                _ => false,
            },
            FilterOperator::LessThan => match (&field_value, &cond.value) {
                (Some(fv), Some(cv)) => {
                    if let (Ok(f), Ok(c)) = (fv.parse::<f64>(), cv.parse::<f64>()) {
                        f < c
                    } else {
                        fv.as_str() < cv.as_str()
                    }
                }
                _ => false,
            },
        }
    }
}

#[async_trait]
impl Stage for FieldFilterStage {
    fn name(&self) -> &str {
        "field_filter"
    }

    async fn process(&self, event: LogEvent) -> StageResult {
        if self.conditions.is_empty() {
            return StageResult::Pass(event);
        }

        let passes = if self.match_all {
            self.conditions.iter().all(|c| self.check_condition(&event, c))
        } else {
            self.conditions.iter().any(|c| self.check_condition(&event, c))
        };

        if passes {
            StageResult::Pass(event)
        } else {
            StageResult::Drop
        }
    }
}
