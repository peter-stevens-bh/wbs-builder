//! Validates and encodes a hyperlink description and URL as one value.

use super::AttributeDefinitionType;
use std::cell::Cell;
use url::{SyntaxViolation, Url};

const MAX_DESCRIPTION_CHARS: usize = 20;
const MAX_URL_BYTES: usize = 2_048;
const PREFIX: &str = "https://";

/// A validated, independently editable hyperlink value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HyperlinkValue {
    description: String,
    url: String,
}

impl HyperlinkValue {
    /// Validates a description and URL without changing their spelling.
    pub fn new(description: String, url: String) -> Result<Self, String> {
        if description.chars().count() > MAX_DESCRIPTION_CHARS {
            return Err("Description must contain at most 20 characters.".into());
        }
        validate_url(&url)?;
        if !url.is_empty() && description.trim().is_empty() {
            return Err("Enter a description for the hyperlink.".into());
        }
        Ok(Self { description, url })
    }

    /// Returns the description exactly as entered.
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Returns the URL exactly as entered.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Encodes the value in its canonical, XML-safe representation.
    pub fn encode(&self) -> String {
        if self.description.is_empty() && self.url.is_empty() {
            return String::new();
        }
        let mut encoded = format!("H1:{}:{}:", self.description.len(), self.url.len());
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for byte in self.description.bytes().chain(self.url.bytes()) {
            encoded.push(HEX[usize::from(byte >> 4)] as char);
            encoded.push(HEX[usize::from(byte & 0x0f)] as char);
        }
        encoded
    }

    /// Decodes and validates a canonical persisted hyperlink value.
    pub fn decode(encoded: &str) -> Result<Self, String> {
        if encoded.is_empty() {
            return Ok(Self::default());
        }
        let invalid = || "Invalid hyperlink value encoding.".to_owned();
        let mut parts = encoded.splitn(4, ':');
        if parts.next() != Some("H1") {
            return Err(invalid());
        }
        let parse_length = |part: Option<&str>| -> Result<usize, String> {
            let part = part.ok_or_else(invalid)?;
            if part.is_empty()
                || (part.len() > 1 && part.starts_with('0'))
                || !part.bytes().all(|byte| byte.is_ascii_digit())
            {
                return Err(invalid());
            }
            part.parse().map_err(|_| invalid())
        };
        let description_len = parse_length(parts.next())?;
        let url_len = parse_length(parts.next())?;
        if description_len > MAX_DESCRIPTION_CHARS * 4 || url_len > MAX_URL_BYTES {
            return Err(invalid());
        }
        let payload = parts.next().ok_or_else(invalid)?.as_bytes();
        let expected = description_len
            .checked_add(url_len)
            .and_then(|length| length.checked_mul(2))
            .ok_or_else(invalid)?;
        if expected == 0 || payload.len() != expected {
            return Err(invalid());
        }
        let nibble = |byte: u8| match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        };
        let bytes = payload
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                let high = nibble(pair[0]).ok_or_else(invalid)?;
                let low = nibble(pair[1]).ok_or_else(invalid)?;
                Ok((high << 4) | low)
            })
            .collect::<Result<Vec<_>, String>>()?;
        let description =
            String::from_utf8(bytes[..description_len].to_vec()).map_err(|_| invalid())?;
        let url = String::from_utf8(bytes[description_len..].to_vec()).map_err(|_| invalid())?;
        Self::new(description, url)
    }
}

/// Validates a URL for storage or opening, without normalizing its spelling.
pub fn validate_url(input: &str) -> Result<(), String> {
    if input.is_empty() {
        return Ok(());
    }
    if input.len() > MAX_URL_BYTES {
        return Err("URL must contain at most 2,048 UTF-8 bytes.".into());
    }
    let invalid = || "Enter a valid URL starting with https://.".to_owned();
    let remainder = input.strip_prefix(PREFIX).ok_or_else(invalid)?;
    let bytes = input.as_bytes();
    for (index, &byte) in bytes.iter().enumerate() {
        if byte.is_ascii_control() || matches!(byte, b' ' | b'\\') {
            return Err(invalid());
        }
        if byte == b'%'
            && (index + 2 >= bytes.len()
                || !bytes[index + 1].is_ascii_hexdigit()
                || !bytes[index + 2].is_ascii_hexdigit())
        {
            return Err(invalid());
        }
    }
    if remainder
        .split(['/', '?', '#'])
        .next()
        .is_none_or(str::is_empty)
    {
        return Err(invalid());
    }
    let has_violation = Cell::new(false);
    let callback = |violation| {
        if !matches!(violation, SyntaxViolation::EmbeddedCredentials) {
            has_violation.set(true);
        }
    };
    let parsed = Url::options()
        .syntax_violation_callback(Some(&callback))
        .parse(input)
        .map_err(|_| invalid())?;
    if has_violation.get()
        || parsed.scheme() != "https"
        || parsed.host_str().is_none_or(str::is_empty)
    {
        return Err(invalid());
    }
    Ok(())
}

/// Domain behavior for the setting-free Hyperlink attribute type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HyperlinkType;

impl AttributeDefinitionType for HyperlinkType {
    type Settings = ();
    type Editor = ();

    fn type_name(&self) -> &'static str {
        "hyperlink"
    }

    fn settings(&self) -> Self::Settings {}

    fn load_settings(&mut self, _: Self::Settings) -> Result<(), String> {
        Ok(())
    }

    fn edit_settings(&self) -> Self::Editor {}

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        HyperlinkValue::decode(value)?;
        Ok(value.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_https_and_utf8_byte_boundaries_without_normalization() {
        let valid = [
            "",
            "https://example.com/a?x=1#frag",
            "https://user:p%40ss@例え.テスト:443/a/../b",
            "https://[::1]/\u{e000}",
        ];
        for url in valid {
            assert!(validate_url(url).is_ok(), "{url:?}");
        }
        for url in [
            "http://example.com",
            "HTTPS://example.com",
            "https://",
            "https:///example.com",
            "https://example.com/%zz",
            "https://example.com/a b",
            "https://example.com/a\\b",
            "C:folder",
            "https://[v1.a]/",
            "https://example.123/",
        ] {
            assert!(validate_url(url).is_err(), "{url:?}");
        }
        let prefix = "https://e.test/";
        for (suffix, expected) in [
            ("a".repeat(2033), true),
            ("a".repeat(2034), false),
            (format!("{}a", "é".repeat(1016)), true),
            ("é".repeat(1017), false),
        ] {
            let url = format!("{prefix}{suffix}");
            assert_eq!(url.len(), if expected { 2048 } else { 2049 });
            assert_eq!(validate_url(&url).is_ok(), expected);
        }
    }

    #[test]
    fn codec_round_trips_exact_values_and_rejects_malformed_encodings() {
        for (description, url, expected) in [
            ("", "", ""),
            ("Notes", "", "H1:5:0:4e6f746573"),
            ("é🧭", "", "H1:6:0:c3a9f09fa7ad"),
            (
                "A",
                "https://e.test/",
                "H1:1:15:4168747470733a2f2f652e746573742f",
            ),
            ("A\n\t\0\r\u{85}", "", "H1:7:0:410a09000dc285"),
        ] {
            let value = HyperlinkValue::new(description.into(), url.into()).unwrap();
            assert_eq!(value.encode(), expected);
            assert_eq!(HyperlinkValue::decode(expected).unwrap(), value);
        }
        for invalid in [
            "H1:0:0:",
            "H1:00:0:",
            "H1:1:0:4",
            "H1:1:0:4A",
            "H1:1:0:ff",
            "H1:184467440737095516160:0:00",
            "raw",
        ] {
            assert!(HyperlinkValue::decode(invalid).is_err(), "{invalid:?}");
        }
        assert!(HyperlinkValue::new("x".repeat(21), String::new()).is_err());
        assert!(HyperlinkValue::new(" \u{2003}".into(), "https://e.test/".into()).is_err());
        assert!(HyperlinkValue::new("é".repeat(20), String::new()).is_ok());
    }
}
