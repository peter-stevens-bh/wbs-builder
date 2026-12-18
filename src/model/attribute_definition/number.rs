//! Implements decimal number settings, editor state, and value validation.

use super::AttributeDefinitionType;
use rust_decimal::{Decimal, RoundingStrategy};

/// Validated precision, bounds, and default for a number attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberSettings {
    pub precision: u32,
    pub min: Option<Decimal>,
    pub max: Option<Decimal>,
    pub default_value: String,
}

impl Default for NumberSettings {
    fn default() -> Self {
        Self {
            precision: 2,
            min: None,
            max: None,
            default_value: String::new(),
        }
    }
}

/// Editable number settings; validation expects canonical decimal strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberSettingsDraft {
    pub precision: String,
    pub min: String,
    pub max: String,
    pub default_value: String,
}

impl NumberSettingsDraft {
    /// Parses and validates a draft without modifying the original settings.
    pub fn validated(&self) -> Result<NumberSettings, String> {
        fn bound(value: &str) -> Result<Option<Decimal>, String> {
            if value.trim().is_empty() {
                Ok(None)
            } else {
                Decimal::from_str_exact(value.trim())
                    .map(Some)
                    .map_err(|_| "bounds must be valid decimal numbers.".to_owned())
            }
        }

        let precision = self
            .precision
            .trim()
            .parse::<u32>()
            .map_err(|_| "precision must be a whole number between 0 and 9.".to_owned())?;
        let mut number = NumberType::default();
        number.load_settings(NumberSettings {
            precision,
            min: bound(&self.min)?,
            max: bound(&self.max)?,
            default_value: self.default_value.clone(),
        })?;
        Ok(number.settings())
    }
}

/// Number attribute behavior independent of the user interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NumberType {
    settings: NumberSettings,
}

pub(super) enum NumberSettingsError {
    Precision,
    Range,
    Default(String),
}

impl NumberType {
    pub(super) fn with_constraints(
        precision: u32,
        min: Option<Decimal>,
        max: Option<Decimal>,
    ) -> Self {
        Self {
            settings: NumberSettings {
                precision,
                min,
                max,
                default_value: String::new(),
            },
        }
    }

    pub(super) fn load_settings_detailed(
        &mut self,
        mut settings: NumberSettings,
    ) -> Result<(), NumberSettingsError> {
        if settings.precision > 9 {
            return Err(NumberSettingsError::Precision);
        }
        if matches!((settings.min, settings.max), (Some(min), Some(max)) if min > max) {
            return Err(NumberSettingsError::Range);
        }
        let candidate = Self {
            settings: settings.clone(),
        };
        settings.default_value = candidate
            .normalize_value(&settings.default_value)
            .map_err(NumberSettingsError::Default)?;
        self.settings = settings;
        Ok(())
    }
}

impl AttributeDefinitionType for NumberType {
    type Settings = NumberSettings;
    type Editor = NumberSettingsDraft;

    fn type_name(&self) -> &'static str {
        "number"
    }

    fn settings(&self) -> Self::Settings {
        self.settings.clone()
    }

    fn load_settings(&mut self, settings: Self::Settings) -> Result<(), String> {
        self.load_settings_detailed(settings)
            .map_err(|error| match error {
                NumberSettingsError::Precision => "precision must be between 0 and 9.".to_owned(),
                NumberSettingsError::Range => "minimum exceeds maximum.".to_owned(),
                NumberSettingsError::Default(error) => error,
            })
    }

    fn edit_settings(&self) -> Self::Editor {
        NumberSettingsDraft {
            precision: self.settings.precision.to_string(),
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
        let settings = &self.settings;
        if settings.precision > 9 {
            return Err("precision must be between 0 and 9.".to_owned());
        }
        let number = Decimal::from_str_exact(value.trim())
            .map_err(|_| "expected a decimal number within the supported range.".to_owned())?;
        if settings.min.is_some_and(|min| number < min) {
            return Err(format!("value is less than {}.", settings.min.unwrap()));
        }
        if settings.max.is_some_and(|max| number > max) {
            return Err(format!("value exceeds {}.", settings.max.unwrap()));
        }
        let mut rounded = number
            .round_dp_with_strategy(settings.precision, RoundingStrategy::MidpointAwayFromZero);
        if settings.min.is_some_and(|min| rounded < min)
            || settings.max.is_some_and(|max| rounded > max)
        {
            return Err("rounded value is outside the configured range.".to_owned());
        }
        rounded.rescale(settings.precision);
        if rounded.scale() != settings.precision {
            return Err(
                "value exceeds the supported range for the configured precision.".to_owned(),
            );
        }
        Ok(rounded.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn settings_round_trip_and_invalid_load_is_atomic() {
        let mut number = NumberType::default();
        assert_eq!(number.type_name(), "number");
        number
            .load_settings(NumberSettings {
                precision: 2,
                min: Some(Decimal::from(-2)),
                max: Some(Decimal::from(5)),
                default_value: "1.235".into(),
            })
            .unwrap();
        let original = number.settings();
        assert_eq!(original.default_value, "1.24");
        assert_eq!(number.edit_settings().validated().unwrap(), original);
        for invalid in [
            NumberSettings {
                precision: 10,
                ..original.clone()
            },
            NumberSettings {
                min: Some(Decimal::from(6)),
                ..original.clone()
            },
            NumberSettings {
                default_value: "6".into(),
                ..original.clone()
            },
        ] {
            assert!(number.load_settings(invalid).is_err());
            assert_eq!(number.settings(), original);
        }
    }

    #[test]
    fn values_round_and_respect_original_and_rounded_bounds() {
        let number = NumberType::default();
        assert_eq!(number.normalize_value("").unwrap(), "");
        assert_eq!(number.normalize_value("1.005").unwrap(), "1.01");
        assert_eq!(number.normalize_value("-1.005").unwrap(), "-1.01");
        assert!(number.normalize_value("NaN").is_err());
        let bounded = NumberType::with_constraints(
            2,
            Some(Decimal::from_str("1.234").unwrap()),
            Some(Decimal::from(2)),
        );
        assert!(bounded.normalize_value("1.2339").is_err());
        assert!(
            bounded
                .normalize_value("1.234")
                .unwrap_err()
                .contains("rounded")
        );
        assert_eq!(bounded.normalize_value("1.235").unwrap(), "1.24");
        assert!(bounded.normalize_value("2.001").is_err());
    }
}
