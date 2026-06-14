use regex::Regex;

use crate::masker::rules::MaskRule;

pub struct EmailMaskRule {
    fields: Vec<String>,
    keep_prefix: usize,
    mask_char: String,
    regex: Regex,
}

impl EmailMaskRule {
    pub fn new(fields: Vec<String>, keep_prefix: usize, mask_char: String) -> Self {
        Self {
            fields,
            keep_prefix,
            mask_char,
            regex: Regex::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}").unwrap(),
        }
    }

    fn mask_email(&self, email: &str) -> String {
        if let Some(at_pos) = email.find('@') {
            let (user, domain) = email.split_at(at_pos);
            let user_chars: Vec<char> = user.chars().collect();
            let user_len = user_chars.len();
            let masked_user = if user_len <= self.keep_prefix {
                self.mask_char.repeat(user_len)
            } else {
                let prefix: String = user_chars.iter().take(self.keep_prefix).collect();
                format!("{}{}", prefix, self.mask_char.repeat(user_len - self.keep_prefix))
            };
            format!("{}{}", masked_user, domain)
        } else {
            email.to_string()
        }
    }
}

impl Default for EmailMaskRule {
    fn default() -> Self {
        Self::new(vec!["*".to_string()], 2, "*".to_string())
    }
}

impl MaskRule for EmailMaskRule {
    fn name(&self) -> &str {
        "email"
    }

    fn fields(&self) -> &[String] {
        &self.fields
    }

    fn mask_value(&self, value: &str) -> String {
        self.regex
            .replace_all(value, |caps: &regex::Captures| self.mask_email(&caps[0]))
            .to_string()
    }
}
