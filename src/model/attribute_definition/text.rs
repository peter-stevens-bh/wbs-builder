//! Implements Text attribute settings, editable state, and value validation.

use super::AttributeDefinitionType;

/// Validated length bounds for a Text attribute.
///
/// Length values count Unicode scalar values when runtime values are validated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextSettings {
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
}

/// Maximum configurable Text length.
pub const MAX_TEXT_LENGTH: usize = 160;

/// Editable Text settings, including incomplete or invalid input.
///
/// Numeric fields remain strings so decimal, negative, and temporarily invalid
/// input is preserved for correction after validation fails.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextSettingsDraft {
    pub min: String,
    pub max: String,
}

impl TextSettingsDraft {
    /// Parses and validates a draft without modifying the original input.
    pub fn validated(&self) -> Result<TextSettings, String> {
        fn bound(value: &str) -> Result<Option<usize>, String> {
            if value.trim().is_empty() {
                Ok(None)
            } else {
                let parsed = value
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| "lengths must be non-negative whole numbers.".to_owned())?;
                if parsed > MAX_TEXT_LENGTH {
                    return Err(format!("lengths cannot exceed {MAX_TEXT_LENGTH}."));
                }
                Ok(Some(parsed))
            }
        }

        let mut text = TextType::default();
        text.load_settings(TextSettings {
            min_length: bound(&self.min)?,
            max_length: bound(&self.max)?,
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
    LengthLimit,
}

impl TextType {
    pub(super) fn with_bounds(min_length: Option<usize>, max_length: Option<usize>) -> Self {
        Self {
            settings: TextSettings {
                min_length,
                max_length,
            },
        }
    }

    pub(super) fn load_settings_detailed(
        &mut self,
        settings: TextSettings,
    ) -> Result<(), TextSettingsError> {
        if matches!(
            (settings.min_length, settings.max_length),
            (Some(min), Some(max)) if min > max
        ) {
            return Err(TextSettingsError::InvalidRange);
        }
        if settings
            .min_length
            .is_some_and(|value| value > MAX_TEXT_LENGTH)
            || settings
                .max_length
                .is_some_and(|value| value > MAX_TEXT_LENGTH)
        {
            return Err(TextSettingsError::LengthLimit);
        }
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
                TextSettingsError::LengthLimit => {
                    format!("lengths cannot exceed {MAX_TEXT_LENGTH}.")
                }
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
        }
    }

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        let length = value.chars().count();
        if self.settings.min_length.is_some_and(|min| length < min) {
            return Err(format!(
                "text length is less than {} characters.",
                self.settings.min_length.unwrap()
            ));
        }
        if self.settings.max_length.is_some_and(|max| length > max) {
            return Err(format!(
                "text length exceeds {} characters.",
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
        })
        .unwrap();
        let original = text.settings();
        assert_eq!(text.edit_settings().validated().unwrap(), original);
        assert_eq!(text.type_name(), "text");
        for invalid in [TextSettings {
            min_length: Some(6),
            max_length: Some(5),
        }] {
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
            },
            TextSettingsDraft {
                min: "4".into(),
                max: "4".into(),
            },
        ] {
            assert!(draft.validated().is_ok());
        }
    }

    #[test]
    fn draft_rejects_invalid_numbers_and_ranges() {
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
                max: "161".into(),
                ..Default::default()
            },
            TextSettingsDraft {
                min: "5".into(),
                max: "3".into(),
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
        };
        let mut text = TextType::default();
        text.load_settings(draft.validated().unwrap()).unwrap();
        assert!(text.normalize_value("éλ").is_ok());
        assert!(text.normalize_value("🙂🙂🙂").is_ok());
        assert!(text.normalize_value("é").is_err());
        assert!(text.normalize_value("éλ🙂x").is_err());
    }
}
