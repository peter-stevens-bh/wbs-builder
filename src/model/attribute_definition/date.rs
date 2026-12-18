//! Implements date-only attribute settings and Gregorian value validation.

use super::AttributeDefinitionType;
use chrono::{Datelike, NaiveDate};

/// How a Date value is presented without changing its stored ISO value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum DatePresentation {
    Short,
    #[default]
    Medium,
    Long,
    Custom(String),
}

impl DatePresentation {
    pub fn validate(&self) -> Result<(), String> {
        let Self::Custom(pattern) = self else {
            return Ok(());
        };
        let mut seen = [false; 3];
        for token in pattern.split(['-', '/']) {
            let component = match token {
                "d" | "dd" => 0,
                "mm" | "mmm" => 1,
                "yy" | "yyyy" => 2,
                _ => return Err(
                    "Use lowercase d, dd, mm, mmm, yy or yyyy separated by single '-' or '/'; omit any unwanted components.".into()
                ),
            };
            if seen[component] {
                return Err("Each date component may appear only once.".into());
            }
            seen[component] = true;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DateFormat {
    Short,
    #[default]
    Medium,
    Long,
    Custom,
}

impl std::fmt::Display for DateFormat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Short => "Short",
            Self::Medium => "Medium",
            Self::Long => "Long",
            Self::Custom => "Custom",
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateSettings {
    pub presentation: DatePresentation,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateSettingsDraft {
    pub format: DateFormat,
    pub custom_pattern: String,
}

impl DateSettingsDraft {
    pub fn validated(&self) -> Result<DateSettings, String> {
        let presentation = match self.format {
            DateFormat::Short => DatePresentation::Short,
            DateFormat::Medium => DatePresentation::Medium,
            DateFormat::Long => DatePresentation::Long,
            DateFormat::Custom => DatePresentation::Custom(self.custom_pattern.clone()),
        };
        presentation.validate()?;
        Ok(DateSettings { presentation })
    }
}

/// Date attribute behavior independent of the user interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateType {
    settings: DateSettings,
}

impl AttributeDefinitionType for DateType {
    type Settings = DateSettings;
    type Editor = DateSettingsDraft;

    fn type_name(&self) -> &'static str {
        "date"
    }

    fn settings(&self) -> Self::Settings {
        self.settings.clone()
    }

    fn load_settings(&mut self, settings: Self::Settings) -> Result<(), String> {
        settings.presentation.validate()?;
        self.settings = settings;
        Ok(())
    }

    fn edit_settings(&self) -> Self::Editor {
        let (format, custom_pattern) = match &self.settings.presentation {
            DatePresentation::Short => (DateFormat::Short, String::new()),
            DatePresentation::Medium => (DateFormat::Medium, String::new()),
            DatePresentation::Long => (DateFormat::Long, String::new()),
            DatePresentation::Custom(pattern) => (DateFormat::Custom, pattern.clone()),
        };
        DateSettingsDraft {
            format,
            custom_pattern,
        }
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
        let date = DateType::default();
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

    #[test]
    fn validates_custom_patterns_and_loads_settings_atomically() {
        let mut date = DateType::default();
        for pattern in ["d/mm/yyyy", "mmm/yy", "yyyy", "dd-mm"] {
            let settings = DateSettings {
                presentation: DatePresentation::Custom(pattern.into()),
            };
            date.load_settings(settings.clone()).unwrap();
            assert_eq!(date.edit_settings().validated().unwrap(), settings);
        }
        let before = date.settings();
        for pattern in [
            "",
            "dd//mm",
            "/mm",
            "dd/",
            "DD/MM/YYYY",
            "d/dd",
            "mm/mmm",
            "yy/yyyy",
            "ddd",
            "mm yy",
            "d-m-yyyy-extra",
        ] {
            assert!(
                date.load_settings(DateSettings {
                    presentation: DatePresentation::Custom(pattern.into())
                })
                .is_err(),
                "{pattern}"
            );
            assert_eq!(date.settings(), before);
        }
    }
}
