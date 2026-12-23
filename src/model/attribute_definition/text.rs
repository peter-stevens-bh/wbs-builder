//! Implements Text attribute settings, editable state, and value validation.

use super::AttributeDefinitionType;

/// Validated length bounds and default for a Text attribute.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextSettings {
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub default_value: String,
}

/// Editable Text settings, including incomplete or invalid input.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextSettingsDraft {
    pub min: String,
    pub max: String,
    pub default_value: String,
}

impl TextSettingsDraft {
    /// Parses and validates a draft without modifying the original input.
    pub fn validated(&self) -> Result<TextSettings, String> {
        fn bound(value: &str) -> Result<Option<usize>, String> {
            if value.trim().is_empty() {
                Ok(None)
            } else {
                value
                    .trim()
                    .parse::<usize>()
                    .map(Some)
                    .map_err(|_| "lengths must be non-negative whole numbers.".to_owned())
            }
        }

        let mut text = TextType::default();
        text.load_settings(TextSettings {
            min_length: bound(&self.min)?,
            max_length: bound(&self.max)?,
            default_value: self.default_value.clone(),
        })?;
        Ok(text.settings())
    }
}

/// Text attribute behavior independent of Iced and other presentation layers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextType {
    settings: TextSettings,
}

pub(super) enum TextSettingsError {
    InvalidRange,
    InvalidDefault(String),
}

impl TextType {
    pub(super) fn with_bounds(min_length: Option<usize>, max_length: Option<usize>) -> Self {
        Self {
            settings: TextSettings {
                min_length,
                max_length,
                default_value: String::new(),
            },
        }
    }

    pub(super) fn load_settings_detailed(
        &mut self,
        mut settings: TextSettings,
    ) -> Result<(), TextSettingsError> {
        if matches!(
            (settings.min_length, settings.max_length),
            (Some(min), Some(max)) if min > max
        ) {
            return Err(TextSettingsError::InvalidRange);
        }
        let candidate = Self {
            settings: settings.clone(),
        };
        settings.default_value = candidate
            .normalize_value(&settings.default_value)
            .map_err(TextSettingsError::InvalidDefault)?;
        self.settings = settings;
        Ok(())
    }
}

impl AttributeDefinitionType for TextType {
    type Settings = TextSettings;
    type Editor = TextSettingsDraft;

    fn type_name(&self) -> &'static str {
        "text"
    }

    fn settings(&self) -> Self::Settings {
        self.settings.clone()
    }

    fn load_settings(&mut self, settings: Self::Settings) -> Result<(), String> {
        self.load_settings_detailed(settings)
            .map_err(|error| match error {
                TextSettingsError::InvalidRange => "minimum exceeds maximum.".to_owned(),
                TextSettingsError::InvalidDefault(error) => error,
            })
    }

    fn edit_settings(&self) -> Self::Editor {
        TextSettingsDraft {
            min: self
                .settings
                .min_length
                .map(|value| value.to_string())
                .unwrap_or_default(),
            max: self
                .settings
                .max_length
                .map(|value| value.to_string())
                .unwrap_or_default(),
            default_value: self.settings.default_value.clone(),
        }
    }

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        let length = value.chars().count();
        if self.settings.min_length.is_some_and(|min| length < min) {
            return Err(format!(
                "text length is less than {}.",
                self.settings.min_length.unwrap()
            ));
        }
        if self.settings.max_length.is_some_and(|max| length > max) {
            return Err(format!(
                "text length exceeds {}.",
                self.settings.max_length.unwrap()
            ));
        }
        Ok(value.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_and_invalid_load_is_atomic() {
        let mut text = TextType::default();
        text.load_settings(TextSettings {
            min_length: Some(2),
            max_length: Some(5),
            default_value: "Good".into(),
        })
        .unwrap();
        let original = text.settings();
        assert_eq!(text.edit_settings().validated().unwrap(), original);
        assert_eq!(text.type_name(), "text");
        for invalid in [
            TextSettings {
                min_length: Some(6),
                max_length: Some(5),
                default_value: String::new(),
            },
            TextSettings {
                min_length: Some(2),
                max_length: Some(5),
                default_value: "x".into(),
            },
        ] {
            assert!(text.load_settings(invalid).is_err());
            assert_eq!(text.settings(), original);
        }
    }

    #[test]
    fn draft_accepts_optional_zero_and_equal_bounds() {
        for draft in [
            TextSettingsDraft::default(),
            TextSettingsDraft {
                min: "0".into(),
                max: "0".into(),
                default_value: String::new(),
            },
            TextSettingsDraft {
                min: "4".into(),
                max: "4".into(),
                default_value: "Good".into(),
            },
        ] {
            assert!(draft.validated().is_ok());
        }
    }

    #[test]
    fn draft_rejects_invalid_numbers_ranges_and_defaults() {
        for draft in [
            TextSettingsDraft {
                min: "-1".into(),
                ..Default::default()
            },
            TextSettingsDraft {
                max: "1.5".into(),
                ..Default::default()
            },
            TextSettingsDraft {
                min: "5".into(),
                max: "3".into(),
                ..Default::default()
            },
            TextSettingsDraft {
                min: "3".into(),
                default_value: "x".into(),
                ..Default::default()
            },
            TextSettingsDraft {
                max: "2".into(),
                default_value: "toolong".into(),
                ..Default::default()
            },
        ] {
            assert!(draft.validated().is_err());
        }
    }

    #[test]
    fn value_validation_counts_unicode_scalars() {
        let draft = TextSettingsDraft {
            min: "2".into(),
            max: "3".into(),
            default_value: String::new(),
        };
        let mut text = TextType::default();
        text.load_settings(draft.validated().unwrap()).unwrap();
        assert!(text.normalize_value("éλ").is_ok());
        assert!(text.normalize_value("🙂🙂🙂").is_ok());
        assert!(text.normalize_value("é").is_err());
        assert!(text.normalize_value("éλ🙂x").is_err());
    }
}
