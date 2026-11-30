//! PII scrubbing via regex substitution.
//!
//! Detects and redacts: email addresses, phone numbers, US SSNs, credit card numbers,
//! bearer/API tokens (`sk-*`, `Bearer *`), and AWS access keys.

use regex::Regex;

/// A compiled PII scrubber. Build once, reuse across calls.
pub struct PiiScrubber {
    rules: Vec<(&'static str, Regex, &'static str)>,
}

impl PiiScrubber {
    /// Constructs a new [`PiiScrubber`] with the full built-in rule set.
    ///
    /// # Panics
    /// Only if a built-in regex is invalid — which is a bug.
    #[must_use]
    pub fn new() -> Self {
        let raw: &[(&'static str, &str, &'static str)] = &[
            (
                "email",
                r"[a-zA-Z0-9._%+\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}",
                "[EMAIL]",
            ),
            (
                "phone_us",
                r"\b(\+?1[\s\-.]?)?\(?\d{3}\)?[\s\-.]?\d{3}[\s\-.]?\d{4}\b",
                "[PHONE]",
            ),
            ("ssn", r"\b\d{3}-\d{2}-\d{4}\b", "[SSN]"),
            ("cc_num", r"\b(?:\d{4}[\s\-]?){3}\d{4}\b", "[CARD]"),
            ("api_key_sk", r"\bsk-[A-Za-z0-9]{20,}\b", "[API_KEY]"),
            (
                "bearer",
                r"(?i)\bBearer\s+[A-Za-z0-9\-._~+/]+=*\b",
                "Bearer [TOKEN]",
            ),
            ("aws_key", r"\bAKIA[A-Z0-9]{16}\b", "[AWS_KEY]"),
            ("ipv4", r"\b(?:\d{1,3}\.){3}\d{1,3}\b", "[IP]"),
        ];

        let rules = raw
            .iter()
            .map(|(name, pat, repl)| {
                (
                    *name,
                    Regex::new(pat).unwrap_or_else(|_| panic!("bad builtin regex: {name}")),
                    *repl,
                )
            })
            .collect();

        Self { rules }
    }

    /// Scrubs all detected PII from `text`, returning a sanitised copy.
    #[must_use]
    pub fn scrub(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (_name, re, replacement) in &self.rules {
            out = re.replace_all(&out, *replacement).into_owned();
        }
        out
    }

    /// Returns `true` if `text` contains any detectable PII.
    #[must_use]
    pub fn contains_pii(&self, text: &str) -> bool {
        self.rules.iter().any(|(_, re, _)| re.is_match(text))
    }
}

impl Default for PiiScrubber {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scrubber() -> PiiScrubber {
        PiiScrubber::new()
    }

    #[test]
    fn test_email_scrub() {
        let s = scrubber();
        assert_eq!(
            s.scrub("Contact alice@example.com for details"),
            "Contact [EMAIL] for details"
        );
    }

    #[test]
    fn test_ssn_scrub() {
        let s = scrubber();
        let out = s.scrub("SSN is 123-45-6789 and that's it");
        assert!(out.contains("[SSN]"));
        assert!(!out.contains("123-45-6789"));
    }

    #[test]
    fn test_api_key_scrub() {
        let s = scrubber();
        let key = "sk-abcdefghijklmnopqrstuv1234";
        let out = s.scrub(&format!("My key is {key}"));
        assert!(out.contains("[API_KEY]"));
        assert!(!out.contains(key));
    }

    #[test]
    fn test_bearer_token_scrub() {
        let s = scrubber();
        let out = s.scrub("Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9");
        assert!(out.contains("[TOKEN]"));
    }

    #[test]
    fn test_no_pii() {
        let s = scrubber();
        let text = "The retrieval engine uses Qdrant for vector search.";
        assert_eq!(s.scrub(text), text);
        assert!(!s.contains_pii(text));
    }
}
