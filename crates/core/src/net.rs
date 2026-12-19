//! Allowlist pentru linkuri externe (portat din lib/net.js). Regex-uri ancorate.
use regex::Regex;
use std::sync::OnceLock;

fn patterns() -> &'static Vec<Regex> {
    static P: OnceLock<Vec<Regex>> = OnceLock::new();
    P.get_or_init(|| {
        [
            r"(?i)^https://ko-fi\.com/nr5xdev/?$",
            r"(?i)^https://github\.com/iulicafarafrica/PathOfExpedition2(/|$)",
            r"(?i)^https://poe\.ninja/poe2/economy/[a-z0-9-]+/[a-z0-9-]+/[a-z0-9-]+/?$",
            r"(?i)^https://(www\.)?reddit\.com/r/pathofexile2builds/comments/[a-z0-9]+/[a-z0-9_-]+/?$",
            r"(?i)^https://docs\.google\.com/spreadsheets/d/[A-Za-z0-9_-]+(/.*)?$",
            r"(?i)^https://nr5x\.dev/path-of-exile/?$",
        ]
        .iter()
        .map(|p| Regex::new(p).unwrap())
        .collect()
    })
}

pub fn is_external_allowed(url: &str) -> bool {
    !url.is_empty() && url.len() < 2048 && patterns().iter().any(|re| re.is_match(url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_known() {
        assert!(is_external_allowed("https://ko-fi.com/nr5xdev"));
        assert!(is_external_allowed("https://github.com/iulicafarafrica/PathOfExpedition2/releases"));
        assert!(is_external_allowed("https://poe.ninja/poe2/economy/league/currency/divine-orb"));
    }

    #[test]
    fn blocks_lookalikes() {
        assert!(!is_external_allowed("https://ko-fi.com.evil.com/nr5xdev"));
        assert!(!is_external_allowed("http://ko-fi.com/nr5xdev"));
        assert!(!is_external_allowed("https://github.com/iulicafarafrica/PathOfExpedition2-evil"));
        assert!(!is_external_allowed("https://evil.com/?https://ko-fi.com/nr5xdev"));
        assert!(!is_external_allowed("file:///C:/Windows/System32/calc.exe"));
        assert!(!is_external_allowed(""));
    }
}
