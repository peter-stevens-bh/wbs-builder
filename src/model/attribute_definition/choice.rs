//! Implements single-choice settings, editor state, and value validation.

use super::AttributeDefinitionType;
use std::collections::HashSet;

/// Validated options and default for a single-choice attribute.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChoiceSettings {
    pub choices: Vec<String>,
    pub default_value: String,
}

/// Editable single-choice settings, including incomplete or invalid input.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChoiceSettingsDraft {
    pub choices: String,
    pub default_value: String,
}

impl ChoiceSettingsDraft {
    /// Validates a draft without modifying the original settings.
    pub fn validated(&self) -> Result<ChoiceSettings, String> {
        let mut choice = ChoiceType::default();
        choice.load_settings(ChoiceSettings {
            choices: self.choices.split(',').map(str::to_owned).collect(),
            default_value: self.default_value.clone(),
        })?;
        Ok(choice.settings())
    }
}

/// Single-choice attribute behavior independent of the user interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChoiceType {
    settings: ChoiceSettings,
}

pub(super) enum ChoiceSettingsError {
    InvalidChoices(String),
    InvalidDefault(String),
}

impl ChoiceType {
    pub(super) fn with_choices(choices: Vec<String>) -> Self {
        Self {
            settings: ChoiceSettings {
                choices,
                default_value: String::new(),
            },
        }
    }

    pub(super) fn normalize_choices(choices: &[String], value: &str) -> Result<String, String> {
        let value = value.trim();
        if value.is_empty() {
            return Ok(String::new());
        }
        let mapper = icu_casemap::CaseMapper::new();
        let folded = mapper.fold_string(value);
        choices
            .iter()
            .find(|choice| mapper.fold_string(choice) == folded)
            .cloned()
            .ok_or_else(|| "value is not one of the configured choices.".to_owned())
    }

    pub(super) fn load_settings_detailed(
        &mut self,
        settings: ChoiceSettings,
    ) -> Result<(), ChoiceSettingsError> {
        if settings.choices.is_empty() {
            return Err(ChoiceSettingsError::InvalidChoices(
                "at least one choice is required.".to_owned(),
            ));
        }
        let mut seen = HashSet::new();
        let mut choices = Vec::with_capacity(settings.choices.len());
        let mapper = icu_casemap::CaseMapper::new();
        for choice in &settings.choices {
            let choice = choice.trim();
            if choice.is_empty() || choice.contains(',') {
                return Err(ChoiceSettingsError::InvalidChoices(
                    "choices must be non-empty and cannot contain commas.".to_owned(),
                ));
            }
            if !seen.insert(mapper.fold_string(choice).into_owned()) {
                return Err(ChoiceSettingsError::InvalidChoices(format!(
                    "duplicate choice '{choice}'."
                )));
            }
            choices.push(choice.to_owned());
        }
        let candidate = Self::with_choices(choices);
        let default_value = candidate
            .normalize_value(&settings.default_value)
            .map_err(ChoiceSettingsError::InvalidDefault)?;
        self.settings = ChoiceSettings {
            choices: candidate.settings.choices,
            default_value,
        };
        Ok(())
    }
}

impl AttributeDefinitionType for ChoiceType {
    type Settings = ChoiceSettings;
    type Editor = ChoiceSettingsDraft;

    fn type_name(&self) -> &'static str {
        "choice"
    }

    fn settings(&self) -> Self::Settings {
        self.settings.clone()
    }

    fn load_settings(&mut self, settings: Self::Settings) -> Result<(), String> {
        self.load_settings_detailed(settings)
            .map_err(|error| match error {
                ChoiceSettingsError::InvalidChoices(error)
                | ChoiceSettingsError::InvalidDefault(error) => error,
            })
    }

    fn edit_settings(&self) -> Self::Editor {
        ChoiceSettingsDraft {
            choices: self.settings.choices.join(", "),
            default_value: self.settings.default_value.clone(),
        }
    }

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        Self::normalize_choices(&self.settings.choices, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_and_value_normalization() {
        let mut choice = ChoiceType::default();
        assert_eq!(choice.type_name(), "choice");
        choice
            .load_settings(ChoiceSettings {
                choices: vec![" Open ".into(), "Straße".into()],
                default_value: " open ".into(),
            })
            .unwrap();
        assert_eq!(choice.settings().choices, ["Open", "Straße"]);
        assert_eq!(choice.settings().default_value, "Open");
        assert_eq!(
            choice.edit_settings().validated().unwrap(),
            choice.settings()
        );
        assert_eq!(choice.normalize_value(" STRASSE ").unwrap(), "Straße");
        assert_eq!(choice.normalize_value("  ").unwrap(), "");
        assert!(choice.normalize_value("missing").is_err());
    }

    #[test]
    fn invalid_settings_leave_previous_settings_unchanged() {
        let mut choice = ChoiceType::default();
        choice
            .load_settings(ChoiceSettings {
                choices: vec!["Open".into(), "Done".into()],
                default_value: "Done".into(),
            })
            .unwrap();
        let original = choice.settings();
        for (choices, default_value) in [
            (vec![], ""),
            (vec!["Open", ""], ""),
            (vec!["Straße", "STRASSE"], ""),
            (vec!["One,Two"], ""),
            (vec!["Open"], "missing"),
        ] {
            assert!(
                choice
                    .load_settings(ChoiceSettings {
                        choices: choices.into_iter().map(str::to_owned).collect(),
                        default_value: default_value.into(),
                    })
                    .is_err()
            );
            assert_eq!(choice.settings(), original);
        }
    }
}
