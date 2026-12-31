//! Handles Date settings events and validation.

use super::{Event, Field, Outcome, State, parsed_date_fields::ParsedDateFields};
use crate::model::{
    AttributeDefinition, AttributeType, DateFormat, DatePresentation, DateSettings,
};
use crate::ui::components::stdwidget_dialog::{self, DialogAction, DialogHandler};
use iced::keyboard::{self, Key};

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let settings = self.validated()?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Date {
            presentation: settings.presentation,
            min: settings.min,
            max: settings.max,
        };
        definition.default_value = settings.default_value;
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        if !matches!(event, Event::Dialog(DialogAction::Save) | Event::Help(_)) {
            self.error = None;
        }
        match event {
            Event::Format(format) => {
                self.draft.format = format;
                self.error = None;
                self.touched[Field::Format.index()] = true;
                if format == DateFormat::Custom {
                    self.touched[Field::Pattern.index()] = true;
                }
                self.refresh_field_errors();
            }
            Event::Pattern(pattern) => {
                self.draft.custom_pattern = pattern;
                self.error = None;
                self.touched[Field::Pattern.index()] = true;
                self.refresh_field_errors();
            }
            Event::Minimum(value) => {
                self.draft.min = value;
                self.error = None;
                self.refresh_field_errors();
            }
            Event::Maximum(value) => {
                self.draft.max = value;
                self.error = None;
                self.refresh_field_errors();
            }
            Event::Default(value) => {
                self.draft.default_value = value;
                self.error = None;
                self.refresh_field_errors();
            }
            Event::Blur(field) => {
                self.touched[field.index()] = true;
                self.refresh_field_errors();
                return Outcome::None;
            }
            Event::Help(event) => {
                self.help.update(event);
                return Outcome::None;
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        Outcome::None
    }

    pub(crate) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        stdwidget_dialog::settings_key_event(
            key,
            modifiers,
            self.help.is_open(),
            || self.help_content().is_some(),
            Event::Help,
            Event::Dialog,
        )
    }

    pub(crate) fn field_error(&self, field: Field) -> Option<&str> {
        self.field_errors[field.index()].as_deref()
    }

    fn refresh_field_errors(&mut self) {
        let values = ParsedDateFields::from_draft(&self.draft);
        let pattern_error = if self.draft.format == DateFormat::Custom {
            DatePresentation::Custom(self.draft.custom_pattern.clone())
                .validate()
                .err()
        } else {
            None
        };
        let (minimum_error, maximum_error) = values.validate_bounds(&self.draft);
        let default_error = match &values.default {
            Err(_) if !self.draft.default_value.trim().is_empty() => {
                crate::ui::date_input::parse(&self.draft.default_value)
                    .err()
                    .map(|error| format!("Default: {error}"))
            }
            Ok(default) => {
                if default.is_empty() {
                    None
                } else {
                    let mut draft = self.draft.clone();
                    // Invalid bounds are reported separately from the default.
                    draft.min = match &values.minimum {
                        Ok(minimum) => minimum.clone(),
                        Err(_) => String::new(),
                    };
                    draft.max = match &values.maximum {
                        Ok(maximum) => maximum.clone(),
                        Err(_) => String::new(),
                    };
                    draft.default_value = default.clone();
                    draft.validated().err()
                }
            }
            _ => None,
        };
        let format_error = pattern_error.as_ref().and_then(|_| {
            (self.draft.format == DateFormat::Custom)
                .then(|| "Choose a valid custom pattern.".to_owned())
        });
        let errors = [
            format_error,
            pattern_error,
            minimum_error,
            maximum_error,
            default_error,
        ];
        for (index, error) in errors.into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    fn validated(&self) -> Result<DateSettings, String> {
        let mut canonical = self.draft.clone();
        for (label, value) in [
            ("Minimum", &mut canonical.min),
            ("Maximum", &mut canonical.max),
            ("Default", &mut canonical.default_value),
        ] {
            *value =
                crate::ui::date_input::parse(value).map_err(|error| format!("{label}: {error}"))?;
        }
        canonical.validated()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DateSettingsDraft;

    #[test]
    fn bound_errors_follow_touch_state_and_clear_after_correction() {
        let mut state = State::new_draft(DateSettingsDraft {
            min: "2024-12-01".into(),
            max: "2024-01-01".into(),
            ..DateSettingsDraft::default()
        });
        state.update(Event::Blur(Field::Minimum));
        assert_eq!(
            state.field_error(Field::Minimum),
            Some("Minimum date exceeds maximum date.")
        );
        assert_eq!(state.field_error(Field::Maximum), None);
        state.update(Event::Blur(Field::Maximum));
        assert_eq!(
            state.field_error(Field::Maximum),
            Some("Minimum date exceeds maximum date.")
        );

        state.update(Event::Minimum("2023-12-01".into()));
        assert_eq!(state.field_error(Field::Minimum), None);
        assert_eq!(state.field_error(Field::Maximum), None);
        state.update(Event::Maximum("2024-02-30".into()));
        assert_eq!(state.field_error(Field::Minimum), None);
        let expected = format!(
            "Maximum: {}",
            crate::ui::date_input::parse("2024-02-30").unwrap_err()
        );
        assert_eq!(state.field_error(Field::Maximum), Some(expected.as_str()));
        state.update(Event::Maximum(String::new()));
        assert_eq!(state.field_error(Field::Minimum), None);
        assert_eq!(state.field_error(Field::Maximum), None);
    }

    #[test]
    fn invalid_bounds_and_default_keep_independent_field_errors() {
        let invalid_minimum = "2024-02-30";
        let mut state = State::new_draft(DateSettingsDraft {
            min: invalid_minimum.into(),
            max: "2024-01-10".into(),
            default_value: "2024-01-15".into(),
            ..DateSettingsDraft::default()
        });
        state.update(Event::Blur(Field::Minimum));
        let expected_error = format!(
            "Minimum: {}",
            crate::ui::date_input::parse(invalid_minimum).unwrap_err()
        );
        assert_eq!(
            state.field_error(Field::Minimum),
            Some(expected_error.as_str())
        );
        assert_eq!(state.field_error(Field::Default), None);
        state.update(Event::Blur(Field::Default));
        assert_eq!(
            state.field_error(Field::Default),
            Some("Default: date is after the maximum 2024-01-10.")
        );

        state.update(Event::Minimum("2024-01-01".into()));
        assert_eq!(state.field_error(Field::Minimum), None);
        state.update(Event::Maximum("2024-01-20".into()));
        assert_eq!(state.field_error(Field::Default), None);
    }

    #[test]
    fn save_reports_parse_errors_before_pattern_errors_without_losing_draft() {
        let invalid_minimum = "2024-02-30";
        let draft = DateSettingsDraft {
            format: DateFormat::Custom,
            custom_pattern: "bad".into(),
            min: invalid_minimum.into(),
            max: "2024-02-31".into(),
            default_value: "2024-02-32".into(),
        };
        let mut state = State::new_draft(draft.clone());
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        let expected_error = format!(
            "Minimum: {}",
            crate::ui::date_input::parse(invalid_minimum).unwrap_err()
        );
        assert_eq!(state.error.as_deref(), Some(expected_error.as_str()));
        assert!(state.field_error(Field::Pattern).is_some());
        assert!(state.field_error(Field::Maximum).is_some());
        assert!(state.field_error(Field::Default).is_some());
        assert_eq!(state.draft, draft);
    }

    #[test]
    fn blur_validates_pattern_bounds_and_default_and_corrections_clear_errors() {
        let mut state = State::new_draft(DateSettingsDraft {
            format: DateFormat::Custom,
            custom_pattern: "dd//mm".into(),
            min: "2024-02-29".into(),
            max: "2024-02-28".into(),
            default_value: "2024-03-01".into(),
        });
        state.update(Event::Blur(Field::Pattern));
        state.update(Event::Blur(Field::Minimum));
        state.update(Event::Blur(Field::Maximum));
        state.update(Event::Blur(Field::Default));
        assert!(state.field_error(Field::Pattern).is_some());
        assert!(state.field_error(Field::Minimum).is_some());
        assert!(state.field_error(Field::Maximum).is_some());
        assert!(state.field_error(Field::Default).is_some());
        state.update(Event::Pattern("dd-mm-yyyy".into()));
        state.update(Event::Maximum("2024-03-31".into()));
        state.update(Event::Default("2024-03-01".into()));
        assert!(state.field_error(Field::Pattern).is_none());
        assert!(state.field_error(Field::Minimum).is_none());
        assert!(state.field_error(Field::Maximum).is_none());
        assert!(state.field_error(Field::Default).is_none());
    }

    #[test]
    fn save_marks_untouched_invalid_fields_and_keeps_the_draft() {
        let mut state = State::new_draft(DateSettingsDraft {
            format: DateFormat::Custom,
            custom_pattern: "bad".into(),
            min: "not a date".into(),
            max: String::new(),
            default_value: "2024-02-30".into(),
        });
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.field_error(Field::Pattern).is_some());
        assert!(state.field_error(Field::Minimum).is_some());
        assert!(state.field_error(Field::Default).is_some());
        assert!(state.error.is_some());
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::MoveFocus(false))),
            Outcome::MoveFocus(false)
        ));
        assert!(state.error.is_none());
        assert!(state.field_error(Field::Pattern).is_some());
        assert_eq!(state.draft.custom_pattern, "bad");
        assert_eq!(state.draft.min, "not a date");
        assert_eq!(state.draft.default_value, "2024-02-30");
    }

    #[test]
    fn bounds_and_default_are_staged_and_validated() {
        let mut state = State::new_draft(DateSettingsDraft::default());
        state.update(Event::Minimum("2024-02-29".into()));
        state.update(Event::Maximum("2024-03-01".into()));
        state.update(Event::Default("2024-03-02".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.error.as_ref().unwrap().contains("Default"));
        assert_eq!(state.draft.default_value, "2024-03-02");
        state.update(Event::Default("2024-03-01".into()));
        let Outcome::Save(definition) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid inclusive dates should save: {:?}", state.error);
        };
        assert!(matches!(
            definition.kind,
            AttributeType::Date {
                min: Some(ref min),
                max: Some(ref max),
                ..
            } if min == "2024-02-29" && max == "2024-03-01"
        ));
        assert_eq!(definition.default_value, "2024-03-01");
    }
}
