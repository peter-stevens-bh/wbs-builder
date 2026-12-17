//! Implements integer attribute settings, editor state, and value validation.

use super::AttributeDefinitionType;

/// Validated bounds and default for an integer attribute.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntegerSettings {
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub default_value: String,
}

/// Editable integer settings, including incomplete or invalid input.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntegerSettingsDraft {
    pub min: String,
    pub max: String,
    pub default_value: String,
}

impl IntegerSettingsDraft {
    /// Parses and validates a draft without modifying the original settings.
    pub fn validated(&self) -> Result<IntegerSettings, String> {
        fn bound(value: &str) -> Result<Option<i64>, String> {
            if value.trim().is_empty() {
                Ok(None)
            } else {
                value
                    .trim()
                    .parse::<i64>()
                    .map(Some)
                    .map_err(|_| "bounds must be signed 64-bit whole numbers.".to_owned())
            }
        }

        let mut integer = IntegerType::default();
        integer.load_settings(IntegerSettings {
            min: bound(&self.min)?,
            max: bound(&self.max)?,
            default_value: self.default_value.clone(),
        })?;
        Ok(integer.settings())
    }
}

/// Integer attribute behavior independent of the user interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntegerType {
    settings: IntegerSettings,
}

pub(super) enum IntegerSettingsError {
    InvalidRange,
    InvalidDefault(String),
}

impl IntegerType {
    pub(super) fn with_bounds(min: Option<i64>, max: Option<i64>) -> Self {
        Self {
            settings: IntegerSettings {
                min,
                max,
                default_value: String::new(),
            },
        }
    }

    pub(super) fn load_settings_detailed(
        &mut self,
        mut settings: IntegerSettings,
    ) -> Result<(), IntegerSettingsError> {
        if matches!((settings.min, settings.max), (Some(min), Some(max)) if min > max) {
            return Err(IntegerSettingsError::InvalidRange);
        }
        let candidate = Self {
            settings: settings.clone(),
        };
        settings.default_value = candidate
            .normalize_value(&settings.default_value)
            .map_err(IntegerSettingsError::InvalidDefault)?;
        self.settings = settings;
        Ok(())
    }
}

impl AttributeDefinitionType for IntegerType {
    type Settings = IntegerSettings;
    type Editor = IntegerSettingsDraft;

    fn type_name(&self) -> &'static str {
        "integer"
    }

    fn settings(&self) -> Self::Settings {
        self.settings.clone()
    }

    fn load_settings(&mut self, settings: Self::Settings) -> Result<(), String> {
        self.load_settings_detailed(settings)
            .map_err(|error| match error {
                IntegerSettingsError::InvalidRange => "minimum exceeds maximum.".to_owned(),
                IntegerSettingsError::InvalidDefault(error) => error,
            })
    }

    fn edit_settings(&self) -> Self::Editor {
        IntegerSettingsDraft {
            min: self
                .settings
                .min
                .map(|value| value.to_string())
                .unwrap_or_default(),
            max: self
                .settings
                .max
                .map(|value| value.to_string())
                .unwrap_or_default(),
            default_value: self.settings.default_value.clone(),
        }
    }

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        let number = value
            .trim()
            .parse::<i64>()
            .map_err(|_| "expected a signed 64-bit whole number.".to_owned())?;
        if self.settings.min.is_some_and(|min| number < min) {
            return Err(format!(
                "value is less than {}.",
                self.settings.min.unwrap()
            ));
        }
        if self.settings.max.is_some_and(|max| number > max) {
            return Err(format!("value exceeds {}.", self.settings.max.unwrap()));
        }
        Ok(number.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_and_invalid_load_is_atomic() {
        let mut integer = IntegerType::default();
        integer
            .load_settings(IntegerSettings {
                min: Some(-2),
                max: Some(5),
                default_value: " 03 ".into(),
            })
            .unwrap();
        let original = integer.settings();
        assert_eq!(original.default_value, "3");
        assert_eq!(integer.edit_settings().validated().unwrap(), original);
        assert_eq!(integer.type_name(), "integer");
        for invalid in [
            IntegerSettings {
                min: Some(6),
                max: Some(5),
                default_value: String::new(),
            },
            IntegerSettings {
                min: Some(-2),
                max: Some(5),
                default_value: "6".into(),
            },
        ] {
            assert!(integer.load_settings(invalid).is_err());
            assert_eq!(integer.settings(), original);
        }
    }

    #[test]
    fn draft_and_value_validation_respect_bounds() {
        let draft = IntegerSettingsDraft {
            min: "-2".into(),
            max: "5".into(),
            default_value: "0".into(),
        };
        let mut integer = IntegerType::default();
        integer.load_settings(draft.validated().unwrap()).unwrap();
        assert_eq!(integer.normalize_value("").unwrap(), "");
        assert_eq!(integer.normalize_value(" -2 ").unwrap(), "-2");
        assert_eq!(integer.normalize_value("5").unwrap(), "5");
        assert!(integer.normalize_value("6").is_err());
        assert!(integer.normalize_value("9223372036854775808").is_err());
        assert!(
            IntegerSettingsDraft {
                min: "not an integer".into(),
                ..draft
            }
            .validated()
            .is_err()
        );
    }
}
