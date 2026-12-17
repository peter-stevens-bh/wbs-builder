//! Parses and manipulates numeric work-package hierarchy codes.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HierarchyCodeParseError(String);

impl HierarchyCodeParseError {
    /// Returns the invalid input that caused this parse error.
    pub fn value(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HierarchyCodeParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Invalid hierarchy code '{}'.", self.0)
    }
}

impl std::error::Error for HierarchyCodeParseError {}

/// The default value is empty and must be rejected during hierarchy validation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HierarchyCode {
    segments: Vec<u32>,
}

impl HierarchyCode {
    /// Parses a dot-separated sequence of positive numeric hierarchy segments.
    pub fn parse(value: &str) -> Result<Self, HierarchyCodeParseError> {
        if value.is_empty() || value != value.trim() {
            return Err(HierarchyCodeParseError(value.to_owned()));
        }
        let mut segments = Vec::new();
        for segment in value.split('.') {
            segments.push(Self::parse_segment(segment, value)?);
        }
        if segments.is_empty() {
            return Err(HierarchyCodeParseError(value.to_owned()));
        }
        Ok(Self { segments })
    }

    fn parse_segment(segment: &str, value: &str) -> Result<u32, HierarchyCodeParseError> {
        if segment.is_empty() {
            return Err(HierarchyCodeParseError(value.to_owned()));
        }
        let number = segment
            .parse::<u32>()
            .map_err(|_| HierarchyCodeParseError(value.to_owned()))?;
        if number == 0 {
            return Err(HierarchyCodeParseError(value.to_owned()));
        }
        Ok(number)
    }

    /// Returns the numeric segments in hierarchy order.
    pub fn segments(&self) -> &[u32] {
        &self.segments
    }

    /// Reports whether the code has no segments.
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Returns the code without its last segment, or none for a root.
    pub fn parent(&self) -> Option<Self> {
        if self.segments.len() <= 1 {
            None
        } else {
            Some(Self {
                segments: self.segments[..self.segments.len() - 1].to_vec(),
            })
        }
    }

    /// Appends a positive child segment to this nonempty code.
    pub(super) fn child(&self, segment: u32) -> Self {
        debug_assert!(!self.is_empty() && segment > 0);
        let mut segments = self.segments.clone();
        segments.push(segment);
        Self { segments }
    }
}

impl fmt::Display for HierarchyCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            &self
                .segments
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join("."),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::HierarchyCode;

    #[test]
    fn hierarchy_code_parses_and_derives_parent() {
        let code = HierarchyCode::parse("1.2.3").unwrap();
        assert_eq!(code.segments(), &[1, 2, 3]);
        assert_eq!(
            code.parent().map(|parent| parent.to_string()),
            Some("1.2".to_owned())
        );
        assert_eq!(HierarchyCode::parse("1").unwrap().parent(), None);
    }

    #[test]
    fn parent_removes_only_the_last_segment() {
        for (code, parent) in [("1.1", "1"), ("1.10", "1"), ("2.1", "2"), ("3.1.1", "3.1")] {
            assert_eq!(
                HierarchyCode::parse(code)
                    .unwrap()
                    .parent()
                    .unwrap()
                    .to_string(),
                parent
            );
        }
        assert_eq!(HierarchyCode::parse("2").unwrap().parent(), None);
    }

    #[test]
    fn hierarchy_code_rejects_malformed_values() {
        for value in ["", "0", "1.", "1..2", "1.-2", "a.1", " 1.2 ", "4294967296"] {
            assert!(HierarchyCode::parse(value).is_err());
        }
        assert_eq!(HierarchyCode::parse("1..2").unwrap_err().value(), "1..2");
        assert_eq!(
            HierarchyCode::parse("+01.4294967295").unwrap().segments(),
            &[1, u32::MAX]
        );
        assert!(HierarchyCode::default().is_empty());
        assert_eq!(HierarchyCode::default().parent(), None);
    }

    #[test]
    fn hierarchy_code_orders_numerically_by_segments() {
        let mut codes = [
            HierarchyCode::parse("1.10").unwrap(),
            HierarchyCode::parse("1.2").unwrap(),
            HierarchyCode::parse("1").unwrap(),
            HierarchyCode::parse("2").unwrap(),
        ];
        codes.sort();
        assert_eq!(
            codes.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ["1", "1.2", "1.10", "2"]
        );
    }
}
