use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use anyhow::Result;

use crate::masker::rules::{
    MaskRule, MaskRuleConfig, PhoneMaskRule, IdCardMaskRule, EmailMaskRule,
    BankCardMaskRule, IpAddressMaskRule, RegexMaskRule, HashMaskRule,
};
use crate::model::LogEvent;
use crate::pipeline::{Stage, StageResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskerConfig {
    pub rules: Vec<MaskRuleConfig>,
    #[serde(default = "default_true")]
    pub mask_message: bool,
    #[serde(default = "default_true")]
    pub mask_fields: bool,
}

fn default_true() -> bool {
    true
}

impl Default for MaskerConfig {
    fn default() -> Self {
        Self {
            rules: Vec::new(),
            mask_message: true,
            mask_fields: true,
        }
    }
}

pub struct MaskerStage {
    rules: Vec<Arc<dyn MaskRule>>,
    mask_message: bool,
    mask_fields: bool,
}

impl MaskerStage {
    pub fn new(config: MaskerConfig) -> Result<Self> {
        let mut rules: Vec<Arc<dyn MaskRule>> = Vec::new();

        for rule_config in &config.rules {
            match rule_config {
                MaskRuleConfig::Phone {
                    fields,
                    keep_prefix,
                    keep_suffix,
                    mask_char,
                } => {
                    rules.push(Arc::new(PhoneMaskRule::new(
                        fields.clone(),
                        *keep_prefix,
                        *keep_suffix,
                        mask_char.clone(),
                    )));
                }
                MaskRuleConfig::IdCard {
                    fields,
                    keep_prefix,
                    keep_suffix,
                    mask_char,
                } => {
                    rules.push(Arc::new(IdCardMaskRule::new(
                        fields.clone(),
                        *keep_prefix,
                        *keep_suffix,
                        mask_char.clone(),
                    )));
                }
                MaskRuleConfig::Email {
                    fields,
                    keep_prefix,
                    mask_char,
                } => {
                    rules.push(Arc::new(EmailMaskRule::new(
                        fields.clone(),
                        *keep_prefix,
                        mask_char.clone(),
                    )));
                }
                MaskRuleConfig::BankCard {
                    fields,
                    keep_prefix,
                    keep_suffix,
                    mask_char,
                } => {
                    rules.push(Arc::new(BankCardMaskRule::new(
                        fields.clone(),
                        *keep_prefix,
                        *keep_suffix,
                        mask_char.clone(),
                    )));
                }
                MaskRuleConfig::IpAddress {
                    fields,
                    keep_octets,
                    mask_char,
                } => {
                    rules.push(Arc::new(IpAddressMaskRule::new(
                        fields.clone(),
                        *keep_octets,
                        mask_char.clone(),
                    )));
                }
                MaskRuleConfig::Regex {
                    pattern,
                    replacement,
                    fields,
                    group,
                } => {
                    rules.push(Arc::new(RegexMaskRule::new(
                        fields.clone(),
                        pattern.clone(),
                        replacement.clone(),
                        *group,
                    )?));
                }
                MaskRuleConfig::Hash {
                    algorithm,
                    fields,
                    salt,
                    prefix,
                } => {
                    rules.push(Arc::new(HashMaskRule::new(
                        fields.clone(),
                        algorithm.clone(),
                        salt.clone(),
                        prefix.clone(),
                    )));
                }
            }
        }

        Ok(Self {
            rules,
            mask_message: config.mask_message,
            mask_fields: config.mask_fields,
        })
    }

    pub fn rules(&self) -> &[Arc<dyn MaskRule>] {
        &self.rules
    }

    fn mask_string(&self, value: &str, field_name: &str) -> String {
        let mut result = value.to_string();
        for rule in &self.rules {
            if rule.applies_to_field(field_name) {
                result = rule.mask_value(&result);
            }
        }
        result
    }

    fn mask_json_value(&self, value: &Value, field_name: &str) -> Value {
        match value {
            Value::String(s) => Value::String(self.mask_string(s, field_name)),
            Value::Array(arr) => {
                let masked: Vec<Value> = arr
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let nested_name = format!("{}[{}]", field_name, i);
                        self.mask_json_value(v, &nested_name)
                    })
                    .collect();
                Value::Array(masked)
            }
            Value::Object(obj) => {
                let mut masked = serde_json::Map::new();
                for (k, v) in obj {
                    let nested_name = format!("{}.{}", field_name, k);
                    masked.insert(k.clone(), self.mask_json_value(v, &nested_name));
                }
                Value::Object(masked)
            }
            other => other.clone(),
        }
    }

    pub fn add_rule(&mut self, rule: Arc<dyn MaskRule>) {
        self.rules.push(rule);
    }
}

#[async_trait]
impl Stage for MaskerStage {
    fn name(&self) -> &str {
        "masker"
    }

    async fn process(&self, mut event: LogEvent) -> StageResult {
        if self.mask_message {
            if let Some(msg) = &event.message.clone() {
                event.message = Some(self.mask_string(msg, "message"));
            }
        }

        if self.mask_fields {
            let mut new_fields = std::collections::BTreeMap::new();
            for (key, value) in &event.fields {
                new_fields.insert(key.clone(), self.mask_json_value(value, key));
            }
            event.fields = new_fields;
        }

        StageResult::Pass(event)
    }
}
