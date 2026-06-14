use serde::{Deserialize, Serialize};

pub mod rules;
pub mod masker_stage;

pub use rules::{MaskRule, BuiltinRule, RegexMaskRule, HashMaskRule, MaskRuleConfig};
pub use masker_stage::{MaskerStage, MaskerConfig};

pub use rules::phone::PhoneMaskRule;
pub use rules::id_card::IdCardMaskRule;
pub use rules::email::EmailMaskRule;
pub use rules::bank_card::BankCardMaskRule;
pub use rules::ip_address::IpAddressMaskRule;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MaskRuleType {
    Phone,
    IdCard,
    Email,
    BankCard,
    IpAddress,
    Regex(RegexRuleConfig),
    Hash(HashRuleConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegexRuleConfig {
    pub pattern: String,
    pub replacement: String,
    pub group: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HashRuleConfig {
    pub algorithm: HashAlgorithm,
    pub salt: Option<String>,
    pub prefix: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HashAlgorithm {
    Sha256,
    Md5,
}

impl Default for HashAlgorithm {
    fn default() -> Self {
        HashAlgorithm::Sha256
    }
}
