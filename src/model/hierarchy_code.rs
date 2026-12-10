use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HierarchyCodeParseError(String);

impl HierarchyCodeParseError {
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

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HierarchyCode {
    segments: Vec<u32>,
}

impl HierarchyCode {
    pub fn parse(value: &str) -> Result<Self, HierarchyCodeParseError> {
        if value.is_empty() || value != value.trim() {
            return Err(HierarchyCodeParseError(value.to_owned()));
        }
        let mut segments = Vec::new();
        for segment in value.split('.') {
            if segment.is_empty() {
                return Err(HierarchyCodeParseError(value.to_owned()));
            }
            let number = segment
                .parse::<u32>()
                .map_err(|_| HierarchyCodeParseError(value.to_owned()))?;
            if number == 0 {
                return Err(HierarchyCodeParseError(value.to_owned()));
            }
            segments.push(number);
        }
        if segments.is_empty() {
            return Err(HierarchyCodeParseError(value.to_owned()));
        }
        Ok(Self { segments })
    }

    pub fn segments(&self) -> &[u32] {
        &self.segments
    }

    pub fn parent(&self) -> Option<Self> {
        if self.segments[0] == 1 || self.segments.len() == 1 {
            None
        } else {
            Some(Self {
                segments: self.segments[..self.segments.len() - 1].to_vec(),
            })
        }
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
    fn alternate_root_children_retain_their_descendants() {
        assert_eq!(
            HierarchyCode::parse("2.1")
                .unwrap()
                .parent()
                .unwrap()
                .to_string(),
            "1"
        );
        assert_eq!(
            HierarchyCode::parse("3.1.1")
                .unwrap()
                .parent()
                .unwrap()
                .to_string(),
            "2.1"
        );
        assert_eq!(HierarchyCode::parse("1.2").unwrap().parent(), None);
        assert_eq!(HierarchyCode::parse("1.1").unwrap().parent(), None);
        assert_eq!(HierarchyCode::parse("1.10").unwrap().parent(), None);
    }

    #[test]
    fn hierarchy_code_rejects_malformed_values() {
        for value in ["", "0", "1.", "1..2", "1.-2", "a.1", " 1.2 "] {
            assert!(HierarchyCode::parse(value).is_err());
        }
        assert_eq!(HierarchyCode::parse("1..2").unwrap_err().value(), "1..2");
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
