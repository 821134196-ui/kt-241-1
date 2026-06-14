use regex::Regex;

use crate::masker::rules::MaskRule;

pub struct IpAddressMaskRule {
    fields: Vec<String>,
    keep_octets: usize,
    mask_char: String,
    ipv4_regex: Regex,
    ipv6_regex: Regex,
}

impl IpAddressMaskRule {
    pub fn new(fields: Vec<String>, keep_octets: usize, mask_char: String) -> Self {
        Self {
            fields,
            keep_octets,
            mask_char,
            ipv4_regex: Regex::new(r"\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b").unwrap(),
            ipv6_regex: Regex::new(r"\b(?:[0-9a-fA-F]{1,4}:){2,7}[0-9a-fA-F]{1,4}\b").unwrap(),
        }
    }

    fn mask_ipv4(&self, ip: &str) -> String {
        let parts: Vec<&str> = ip.split('.').collect();
        if parts.len() != 4 {
            return ip.to_string();
        }
        let mut result = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            if i < self.keep_octets {
                result.push(part.to_string());
            } else {
                result.push(self.mask_char.clone());
            }
        }
        result.join(".")
    }

    fn mask_ipv6(&self, ip: &str) -> String {
        let parts: Vec<&str> = ip.split(':').collect();
        if parts.len() < 2 {
            return ip.to_string();
        }
        let keep = std::cmp::min(self.keep_octets, parts.len());
        let mut result: Vec<String> = parts.iter().take(keep).map(|s| s.to_string()).collect();
        for _ in keep..parts.len() {
            result.push(self.mask_char.clone());
        }
        result.join(":")
    }
}

impl Default for IpAddressMaskRule {
    fn default() -> Self {
        Self::new(vec!["*".to_string()], 2, "x".to_string())
    }
}

impl MaskRule for IpAddressMaskRule {
    fn name(&self) -> &str {
        "ip_address"
    }

    fn fields(&self) -> &[String] {
        &self.fields
    }

    fn mask_value(&self, value: &str) -> String {
        let mut result = self
            .ipv4_regex
            .replace_all(value, |caps: &regex::Captures| self.mask_ipv4(&caps[0]))
            .to_string();
        result = self
            .ipv6_regex
            .replace_all(&result, |caps: &regex::Captures| self.mask_ipv6(&caps[0]))
            .to_string();
        result
    }
}
