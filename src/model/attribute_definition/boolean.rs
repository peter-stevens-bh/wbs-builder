//! Implements Boolean attribute settings, editor state, and value validation.

use super::AttributeDefinitionType;

/// Validated default for a Boolean attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BooleanSettings {
    pub default_value: String,
}

impl Default for BooleanSettings {
    fn default() -> Self {
        Self {
            default_value: "No".to_owned(),
        }
    }
}

/// Editable Boolean settings, including incomplete or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BooleanSettingsDraft {
    pub default_value: String,
}

impl BooleanSettingsDraft {
    /// Validates a draft without modifying the original settings.
    pub fn validated(&self) -> Result<BooleanSettings, String> {
        let mut boolean = BooleanType::default();
        boolean.load_settings(BooleanSettings {
            default_value: self.default_value.clone(),
        })?;
        Ok(boolean.settings())
    }
}

/// Boolean attribute behavior independent of the user interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BooleanType {
    settings: BooleanSettings,
}

impl AttributeDefinitionType for BooleanType {
    type Settings = BooleanSettings;
    type Editor = BooleanSettingsDraft;

    fn type_name(&self) -> &'static str {
        "boolean"
    }

    fn settings(&self) -> Self::Settings {
        self.settings.clone()
    }

    fn load_settings(&mut self, settings: Self::Settings) -> Result<(), String> {
        let default_value = self.normalize_value(&settings.default_value)?;
        self.settings = BooleanSettings { default_value };
        Ok(())
    }

    fn edit_settings(&self) -> Self::Editor {
        BooleanSettingsDraft {
            default_value: self.settings.default_value.clone(),
        }
    }

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        match value.trim().to_ascii_lowercase().as_str() {
            "yes" | "true" | "1" => Ok("Yes".to_owned()),
            "no" | "false" | "0" => Ok("No".to_owned()),
            _ => Err("expected Yes, No, true, false, 1, or 0.".to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boolean_values_preserve_existing_normalization() {
        let boolean = BooleanType::default();
        assert_eq!(boolean.type_name(), "boolean");
        for (input, expected) in [
            ("", ""),
            (" yes ", "Yes"),
            ("TRUE", "Yes"),
            ("1", "Yes"),
            (" no ", "No"),
            ("FALSE", "No"),
            ("0", "No"),
        ] {
            assert_eq!(boolean.normalize_value(input).unwrap(), expected);
        }
        for invalid in [" ", "maybe", "2"] {
            assert!(boolean.normalize_value(invalid).is_err());
        }
    }

    #[test]
    fn boolean_settings_round_trip_and_reject_invalid_load_atomically() {
        let mut boolean = BooleanType::default();
        assert_eq!(boolean.settings().default_value, "No");
        boolean
            .load_settings(BooleanSettings {
                default_value: " true ".into(),
            })
            .unwrap();
        let original = boolean.settings();
        assert_eq!(original.default_value, "Yes");
        assert_eq!(boolean.edit_settings().validated().unwrap(), original);
        assert!(
            boolean
                .load_settings(BooleanSettings {
                    default_value: "maybe".into()
                })
                .is_err()
        );
        assert_eq!(boolean.settings(), original);
        boolean
            .load_settings(BooleanSettings {
                default_value: String::new(),
            })
            .unwrap();
        assert_eq!(boolean.settings().default_value, "");
    }

    #[test]
    fn definition_settings_are_independent_and_reject_invalid_defaults() {
        let mut definitions = super::super::AttributeDefinitions::default();
        definitions.insert_text(0, "First").unwrap();
        definitions.insert_text(1, "Second").unwrap();
        definitions.set_yes_no_settings(0, "1".into()).unwrap();
        definitions.set_yes_no_settings(1, "false".into()).unwrap();
        assert_eq!(definitions.as_slice()[0].default_value, "Yes");
        assert_eq!(definitions.as_slice()[1].default_value, "No");
        assert_eq!(
            definitions.as_slice()[0].normalize_value("false").unwrap(),
            "No"
        );
        let before = definitions.clone();
        assert_eq!(
            definitions.set_yes_no_settings(0, "invalid".into()),
            Err("'First' default: expected Yes, No, true, false, 1, or 0.".into())
        );
        assert_eq!(definitions, before);
    }
}
