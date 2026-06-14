use regex::Regex;

use crate::masker::rules::MaskRule;

pub struct RegexMaskRule {
    fields: Vec<String>,
    pattern: String,
    replacement: String,
    group: Option<usize>,
    regex: Regex,
}

impl RegexMaskRule {
    pub fn new(
        fields: Vec<String>,
        pattern: String,
        replacement: String,
        group: Option<usize>,
    ) -> Result<Self, regex::Error> {
        let regex = Regex::new(&pattern)?;
        Ok(Self {
            fields,
            pattern,
            replacement,
            group,
            regex,
        })
    }
}

impl MaskRule for RegexMaskRule {
    fn name(&self) -> &str {
        "regex_mask"
    }

    fn fields(&self) -> &[String] {
        &self.fields
    }

    fn mask_value(&self, value: &str) -> String {
        if let Some(group_idx) = self.group {
            let mut result = value.to_string();
            let mut offset: i64 = 0;
            for caps in self.regex.captures_iter(value) {
                if let Some(m) = caps.get(group_idx) {
                    let start = (m.start() as i64 + offset) as usize;
                    let end = (m.end() as i64 + offset) as usize;
                    let replacement = self.replacement.clone();
                    result.replace_range(start..end, &replacement);
                    offset += replacement.len() as i64 - (m.end() - m.start()) as i64;
                }
            }
            result
        } else {
            self.regex.replace_all(value, self.replacement.as_str()).to_string()
        }
    }
}
