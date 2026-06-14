use regex::Regex;

use crate::masker::rules::{MaskRule, mask_with_keep};

pub struct BankCardMaskRule {
    fields: Vec<String>,
    keep_prefix: usize,
    keep_suffix: usize,
    mask_char: String,
    regex: Regex,
}

impl BankCardMaskRule {
    pub fn new(
        fields: Vec<String>,
        keep_prefix: usize,
        keep_suffix: usize,
        mask_char: String,
    ) -> Self {
        Self {
            fields,
            keep_prefix,
            keep_suffix,
            mask_char,
            regex: Regex::new(r"\d{13,19}").unwrap(),
        }
    }
}

impl Default for BankCardMaskRule {
    fn default() -> Self {
        Self::new(vec!["*".to_string()], 6, 4, "*".to_string())
    }
}

impl MaskRule for BankCardMaskRule {
    fn name(&self) -> &str {
        "bank_card"
    }

    fn fields(&self) -> &[String] {
        &self.fields
    }

    fn mask_value(&self, value: &str) -> String {
        self.regex
            .replace_all(value, |caps: &regex::Captures| {
                mask_with_keep(&caps[0], self.keep_prefix, self.keep_suffix, &self.mask_char)
            })
            .to_string()
    }
}
