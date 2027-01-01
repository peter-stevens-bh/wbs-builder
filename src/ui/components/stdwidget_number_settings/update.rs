//! Handles Number settings events and validation.

use super::{Event, Field, Outcome, State};
use crate::model::{AttributeDefinition, AttributeType, NumberSettingsDraft};
use crate::ui::components::stdwidget_dialog::{self, DialogHandler};
use crate::ui::number_locale::NumberLocale;
use iced::keyboard::{self, Key};

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let settings = self.validated()?;
        let locale = self.locale.as_ref().map_err(Clone::clone)?;
        let min = if settings.min.is_empty() {
            None
        } else {
            Some(
                rust_decimal::Decimal::from_str_exact(&locale.parse(&settings.min)?)
                    .map_err(|error| error.to_string())?,
            )
        };
        let max = if settings.max.is_empty() {
            None
        } else {
            Some(
                rust_decimal::Decimal::from_str_exact(&locale.parse(&settings.max)?)
                    .map_err(|error| error.to_string())?,
            )
        };
        let precision = settings
            .precision
            .parse::<u32>()
            .map_err(|_| "precision must be a whole number between 0 and 9.".to_owned())?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Number {
            precision,
            min,
            max,
        };
        definition.default_value = locale.parse(&settings.default_value)?;
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Precision(value) => self.draft.precision = value,
            Event::Minimum(value) => self.draft.min = value,
            Event::Maximum(value) => self.draft.max = value,
            Event::Default(value) => self.draft.default_value = value,
            Event::Blur(field) => {
                self.touched[field.index()] = true;
                self.refresh_field_errors();
                if let Err(error) = &self.locale {
                    self.error = Some(error.clone());
                }
                return Outcome::None;
            }
            Event::Help(event) => {
                self.help.update(event);
                return Outcome::None;
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    /// Routes keyboard actions for the active number settings dialog.
    pub(crate) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        stdwidget_dialog::settings_key_event(
            key,
            modifiers,
            self.help.is_open(),
            || Self::help_content().is_some(),
            Event::Help,
            Event::Dialog,
        )
    }

    fn refresh_field_errors(&mut self) {
        let Ok(locale) = &self.locale else {
            self.field_errors = Default::default();
            return;
        };
        for (index, error) in self.validate_fields(locale).into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    fn validate_fields(&self, locale: &NumberLocale) -> [Option<String>; 4] {
        let mut errors: [Option<String>; 4] = Default::default();
        let candidate =
            |precision: &str, min: &str, max: &str, default_value: &str| NumberSettingsDraft {
                precision: precision.to_owned(),
                min: min.to_owned(),
                max: max.to_owned(),
                default_value: default_value.to_owned(),
            };
        if let Err(error) = candidate(&self.draft.precision, "", "", "").validated() {
            errors[Field::Precision.index()] = Some(error);
        }
        let parse = |value: &str| locale.parse(value);
        let minimum = parse(&self.draft.min);
        let maximum = parse(&self.draft.max);
        let default = parse(&self.draft.default_value);
        for (field, result) in [
            (Field::Minimum, &minimum),
            (Field::Maximum, &maximum),
            (Field::Default, &default),
        ] {
            if let Err(error) = result {
                errors[field.index()] = Some(error.clone());
            }
        }
        for (field, value) in [(Field::Minimum, &minimum), (Field::Maximum, &maximum)] {
            if let Ok(value) = value
                && let Err(error) = candidate("2", value, "", "").validated()
            {
                errors[field.index()] = Some(error);
            }
        }
        let precision = if errors[Field::Precision.index()].is_none() {
            self.draft.precision.as_str()
        } else {
            "2"
        };
        if let Ok(default) = &default
            && let Err(error) = candidate(precision, "", "", default).validated()
        {
            errors[Field::Default.index()] = Some(error);
        }
        if let (Ok(min), Ok(max)) = (&minimum, &maximum)
            && errors[Field::Minimum.index()].is_none()
            && errors[Field::Maximum.index()].is_none()
        {
            if let Err(error) = candidate(precision, min, max, "").validated() {
                errors[Field::Minimum.index()] = Some(error.clone());
                errors[Field::Maximum.index()] = Some(error);
            } else if let Ok(default) = &default
                && errors[Field::Default.index()].is_none()
                && let Err(error) = candidate(precision, min, max, default).validated()
            {
                errors[Field::Default.index()] = Some(error);
            }
        }
        errors
    }

    fn validated(&self) -> Result<NumberSettingsDraft, String> {
        let locale = self.locale.as_ref().map_err(Clone::clone)?;
        let parse = |label: &str, value: &str| {
            locale
                .parse(value)
                .map_err(|error| format!("{label}: {error}"))
        };
        let canonical = NumberSettingsDraft {
            precision: self.draft.precision.clone(),
            min: parse("Minimum", &self.draft.min)?,
            max: parse("Maximum", &self.draft.max)?,
            default_value: parse("Default", &self.draft.default_value)?,
        };
        let settings = canonical.validated()?;
        Ok(NumberSettingsDraft {
            precision: settings.precision.to_string(),
            min: locale.format(
                &settings
                    .min
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
            )?,
            max: locale.format(
                &settings
                    .max
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
            )?,
            default_value: locale.format(&settings.default_value)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::stdwidget_dialog::{DialogAction, HelpEvent};

    fn draft() -> NumberSettingsDraft {
        NumberSettingsDraft {
            precision: "2".into(),
            min: String::new(),
            max: String::new(),
            default_value: String::new(),
        }
    }

    #[test]
    fn help_content_is_supplied_and_initially_closed() {
        let state = State::new_draft(draft(), NumberLocale::new("de-DE"));
        let content = State::help_content().expect("Number settings provide help");
        assert_eq!(content.accessible_name, "Help: Number Settings");
        assert_eq!(
            content.lines,
            [
                "Precision is 0–9 decimal places. Bounds are inclusive and optional.",
                "Use regional number separators. Leave the default empty for no default.",
                "Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
        );
        assert!(!state.help.is_open());
    }

    #[test]
    fn help_events_preserve_invalid_draft_validation_and_locale_errors() {
        for locale in [
            NumberLocale::new("de-DE"),
            Err("Locale unavailable.".into()),
        ] {
            let mut state = State::new_draft(draft(), locale);
            state.update(Event::Minimum("1.5".into()));
            state.update(Event::Blur(Field::Minimum));
            assert!(matches!(
                state.update(Event::Dialog(DialogAction::Save)),
                Outcome::None
            ));
            let before = format!("{state:?}");
            for (event, open) in [
                (HelpEvent::Toggle, true),
                (HelpEvent::Toggle, false),
                (HelpEvent::Open, true),
                (HelpEvent::Open, true),
                (HelpEvent::Dismiss, false),
            ] {
                assert!(matches!(state.update(Event::Help(event)), Outcome::None));
                assert_eq!(state.help.is_open(), open);
                let mut closed = state.clone();
                closed.help.update(HelpEvent::Dismiss);
                assert_eq!(format!("{closed:?}"), before);
            }
        }
    }

    #[test]
    fn invalid_localized_input_keeps_the_draft_and_reports_the_error() {
        let mut state = State::new_draft(draft(), NumberLocale::new("de-DE"));
        state.update(Event::Minimum("1.5".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.error.as_deref().unwrap().starts_with("Minimum:"));
        assert_eq!(state.draft.min, "1.5");
        state.update(Event::Minimum("1,5".into()));
        state.update(Event::Default("1,505".into()));
        let Outcome::Save(definition) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid regional input should save: {:?}", state.error);
        };
        assert!(matches!(
            definition.kind,
            AttributeType::Number { min: Some(ref min), .. }
                if min == &"1.5".parse::<rust_decimal::Decimal>().unwrap()
        ));
        assert_eq!(definition.default_value, "1.51");
    }

    #[test]
    fn unavailable_locale_is_reported_without_discarding_input() {
        let mut state = State::new_draft(draft(), Err("Locale unavailable.".into()));
        state.update(Event::Default("1,5".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert_eq!(state.error.as_deref(), Some("Locale unavailable."));
        assert_eq!(state.draft.default_value, "1,5");
    }

    #[test]
    fn blur_reports_localized_errors_and_corrections_clear_them() {
        let mut state = State::new_draft(draft(), NumberLocale::new("de-DE"));
        state.update(Event::Minimum("1.5".into()));
        assert!(state.field_errors[Field::Minimum.index()].is_none());
        state.update(Event::Blur(Field::Minimum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        state.update(Event::Minimum("1,5".into()));
        assert!(state.field_errors[Field::Minimum.index()].is_none());

        state.update(Event::Precision("10".into()));
        state.update(Event::Blur(Field::Precision));
        assert!(state.field_errors[Field::Precision.index()].is_some());
        state.update(Event::Precision("2".into()));
        assert!(state.field_errors[Field::Precision.index()].is_none());
    }

    #[test]
    fn touched_range_and_default_errors_follow_dependent_edits() {
        let mut state = State::new_draft(draft(), NumberLocale::new("en-US"));
        state.update(Event::Minimum("5".into()));
        state.update(Event::Maximum("4".into()));
        state.update(Event::Blur(Field::Minimum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        assert!(state.field_errors[Field::Maximum.index()].is_none());
        state.update(Event::Blur(Field::Maximum));
        assert!(state.field_errors[Field::Maximum.index()].is_some());
        state.update(Event::Maximum("8".into()));
        assert!(state.field_errors[Field::Minimum.index()].is_none());
        assert!(state.field_errors[Field::Maximum.index()].is_none());

        state.update(Event::Default("9".into()));
        state.update(Event::Blur(Field::Default));
        assert!(state.field_errors[Field::Default.index()].is_some());
        state.update(Event::Maximum("10".into()));
        assert!(state.field_errors[Field::Default.index()].is_none());
        state.update(Event::Maximum("8".into()));
        assert!(state.field_errors[Field::Default.index()].is_some());
    }

    #[test]
    fn save_marks_untouched_invalid_fields_and_locale_errors_are_visible_on_blur() {
        let mut state = State::new_draft(draft(), NumberLocale::new("en-US"));
        state.update(Event::Precision("10".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.field_errors[Field::Precision.index()].is_some());

        let mut state = State::new_draft(draft(), Err("Locale unavailable.".into()));
        state.update(Event::Blur(Field::Default));
        assert_eq!(state.error.as_deref(), Some("Locale unavailable."));
    }
}
