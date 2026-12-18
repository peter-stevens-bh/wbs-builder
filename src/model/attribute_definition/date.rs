//! Implements date-only attribute settings and Gregorian value validation.

use super::AttributeDefinitionType;
use chrono::{Datelike, NaiveDate};

/// The initial Date settings use medium presentation and no bounds or default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateSettings;

/// Editable Date settings; presentation and bounds are added in later steps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateSettingsDraft;

impl DateSettingsDraft {
    pub fn validated(&self) -> DateSettings {
        DateSettings
    }
}

/// Date attribute behavior independent of the user interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateType;

impl AttributeDefinitionType for DateType {
    type Settings = DateSettings;
    type Editor = DateSettingsDraft;

    fn type_name(&self) -> &'static str {
        "date"
    }

    fn settings(&self) -> Self::Settings {
        DateSettings
    }

    fn load_settings(&mut self, _: Self::Settings) -> Result<(), String> {
        Ok(())
    }

    fn edit_settings(&self) -> Self::Editor {
        DateSettingsDraft
    }

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        let bytes = value.as_bytes();
        let valid_shape = bytes.len() == 10
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());
        if valid_shape
            && let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d")
            && (1..=9999).contains(&date.year())
        {
            return Ok(value.to_owned());
        }
        Err("expected a valid Gregorian date in YYYY-MM-DD format (years 0001–9999).".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_exact_iso_dates_and_gregorian_leap_years() {
        let date = DateType;
        for value in ["", "0001-01-01", "2000-02-29", "2024-02-29", "9999-12-31"] {
            assert_eq!(date.normalize_value(value).unwrap(), value);
        }
        for value in [
            "0000-01-01",
            "1900-02-29",
            "2023-02-29",
            "2024-04-31",
            "2024-00-01",
            "2024-01-00",
            "2024-1-01",
            "2024-01-01 ",
            "10000-01-01",
            "2024-01-01T00:00:00",
        ] {
            assert!(date.normalize_value(value).is_err(), "{value}");
        }
    }
}
