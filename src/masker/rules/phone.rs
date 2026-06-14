use regex::Regex;

use crate::masker::rules::{MaskRule, mask_with_keep};

pub struct PhoneMaskRule {
    fields: Vec<String>,
    keep_prefix: usize,
    keep_suffix: usize,
    mask_char: String,
    regex: Regex,
}

impl PhoneMaskRule {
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
            regex: Regex::new(r"1[3-9]\d{9}").unwrap(),
        }
    }

    pub fn default_fields() -> Vec<String> {
        vec![
            "*".to_string(),
        ]
    }
}

impl Default for PhoneMaskRule {
    fn default() -> Self {
        Self::new(Self::default_fields(), 3, 4, "*".to_string())
    }
}

impl MaskRule for PhoneMaskRule {
    fn name(&self) -> &str {
        "phone"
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
