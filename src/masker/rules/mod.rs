use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub mod phone;
pub mod id_card;
pub mod email;
pub mod bank_card;
pub mod ip_address;
pub mod regex_rule;
pub mod hash_rule;

pub use phone::PhoneMaskRule;
pub use id_card::IdCardMaskRule;
pub use email::EmailMaskRule;
pub use bank_card::BankCardMaskRule;
pub use ip_address::IpAddressMaskRule;
pub use regex_rule::RegexMaskRule;
pub use hash_rule::HashMaskRule;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MaskRuleConfig {
    Phone {
        #[serde(default = "default_mask_fields_all")]
        fields: Vec<String>,
        #[serde(default = "default_mask_keep")]
        keep_prefix: usize,
        #[serde(default = "default_mask_keep")]
        keep_suffix: usize,
        #[serde(default = "default_mask_char")]
        mask_char: String,
    },
    IdCard {
        #[serde(default = "default_mask_fields_all")]
        fields: Vec<String>,
        #[serde(default = "default_keep_6")]
        keep_prefix: usize,
        #[serde(default = "default_keep_4")]
        keep_suffix: usize,
        #[serde(default = "default_mask_char")]
        mask_char: String,
    },
    Email {
        #[serde(default = "default_mask_fields_all")]
        fields: Vec<String>,
        #[serde(default = "default_mask_keep")]
        keep_prefix: usize,
        #[serde(default = "default_mask_char")]
        mask_char: String,
    },
    BankCard {
        #[serde(default = "default_mask_fields_all")]
        fields: Vec<String>,
        #[serde(default = "default_keep_6")]
        keep_prefix: usize,
        #[serde(default = "default_keep_4")]
        keep_suffix: usize,
        #[serde(default = "default_mask_char")]
        mask_char: String,
    },
    IpAddress {
        #[serde(default = "default_mask_fields_all")]
        fields: Vec<String>,
        #[serde(default = "default_keep_2")]
        keep_octets: usize,
        #[serde(default = "default_mask_char")]
        mask_char: String,
    },
    Regex {
        pattern: String,
        replacement: String,
        #[serde(default = "default_mask_fields_all")]
        fields: Vec<String>,
        group: Option<usize>,
    },
    Hash {
        algorithm: String,
        #[serde(default = "default_mask_fields_all")]
        fields: Vec<String>,
        salt: Option<String>,
        prefix: Option<String>,
    },
}

fn default_mask_fields_all() -> Vec<String> {
    vec!["*".to_string()]
}

fn default_mask_keep() -> usize {
    3
}

fn default_keep_6() -> usize {
    6
}

fn default_keep_4() -> usize {
    4
}

fn default_keep_2() -> usize {
    2
}

fn default_mask_char() -> String {
    "*".to_string()
}

#[async_trait]
pub trait MaskRule: Send + Sync {
    fn name(&self) -> &str;
    fn fields(&self) -> &[String];
    fn mask_value(&self, value: &str) -> String;

    fn applies_to_field(&self, field: &str) -> bool {
        let fields = self.fields();
        fields.iter().any(|f| {
            if f == "*" {
                return true;
            }
            if f.contains('*') {
                let pattern = f.replace('*', ".*");
                return regex::Regex::new(&format!("^{}$", pattern))
                    .map(|re| re.is_match(field))
                    .unwrap_or(false);
            }
            f == field
        })
    }
}

pub struct BuiltinRule {
    pub name: String,
    pub fields: Vec<String>,
    pub mask_fn: Box<dyn Fn(&str) -> String + Send + Sync>,
}

#[async_trait]
impl MaskRule for BuiltinRule {
    fn name(&self) -> &str {
        &self.name
    }

    fn fields(&self) -> &[String] {
        &self.fields
    }

    fn mask_value(&self, value: &str) -> String {
        (self.mask_fn)(value)
    }
}

pub fn mask_with_keep(value: &str, keep_prefix: usize, keep_suffix: usize, mask_char: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let len = chars.len();
    if len <= keep_prefix + keep_suffix {
        return mask_char.repeat(len);
    }
    let mut result = String::new();
    for i in 0..keep_prefix {
        result.push(chars[i]);
    }
    result.push_str(&mask_char.repeat(len - keep_prefix - keep_suffix));
    for i in (len - keep_suffix)..len {
        result.push(chars[i]);
    }
    result
}
