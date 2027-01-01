//! Handles Currency settings events and validation.

use super::{Draft, Event, Outcome, State};
use crate::model::{AttributeDefinition, AttributeType, CurrencySettingsDraft};
use crate::ui::components::stdwidget_dialog::{self, DialogHandler};
use iced::keyboard::{self, Key};

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<AttributeDefinition, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let draft = self.validated()?;
        let locale = self.locale.as_ref().map_err(Clone::clone)?;
        let precision = draft
            .precision
            .parse::<u32>()
            .map_err(|_| "precision must be 0 or 2.".to_owned())?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Currency {
            currency: draft.currency.0,
            format: draft.format.into(),
            precision,
        };
        definition.default_value =
            locale.parse_currency(draft.currency.0, draft.format.into(), &draft.default_value)?;
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Currency(value) => self.draft.currency = value,
            Event::Format(value) => self.draft.format = value,
            Event::Precision(value) => self.draft.precision = value,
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
        for (index, error) in self.validate_fields().into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    fn validate_fields(&self) -> [Option<String>; 2] {
        let precision_error = self
            .canonical(&self.draft.precision, String::new())
            .validated()
            .err();
        let default_error = self.locale.as_ref().ok().and_then(|locale| {
            locale
                .parse_currency(
                    self.draft.currency.0,
                    self.draft.format.into(),
                    &self.draft.default_value,
                )
                .and_then(|value| {
                    let precision = if precision_error.is_some() {
                        "2"
                    } else {
                        &self.draft.precision
                    };
                    self.canonical(precision, value).validated().map(|_| ())
                })
                .err()
        });
        [precision_error, default_error]
    }

    fn validated(&self) -> Result<Draft, String> {
        let locale = self.locale.as_ref().map_err(Clone::clone)?;
        let default = locale
            .parse_currency(
                self.draft.currency.0,
                self.draft.format.into(),
                &self.draft.default_value,
            )
            .map_err(|error| format!("Default: {error}"))?;
        let settings = self.canonical(&self.draft.precision, default).validated()?;
        Ok(Draft {
            currency: self.draft.currency,
            format: self.draft.format,
            precision: settings.precision.to_string(),
            default_value: locale.format(&settings.default_value)?,
        })
    }

    fn canonical(&self, precision: &str, default_value: String) -> CurrencySettingsDraft {
        CurrencySettingsDraft {
            currency: self.draft.currency.0,
            format: self.draft.format.into(),
            precision: precision.to_owned(),
            default_value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CurrencyFormat;
    use crate::ui::components::stdwidget_currency_settings::{
        CurrencyChoice, CurrencyFormatChoice, Field,
    };
    use crate::ui::components::stdwidget_dialog::{DialogAction, HelpEvent};
    use crate::ui::number_locale::NumberLocale;

    fn draft() -> Draft {
        Draft {
            currency: CurrencyChoice(iso_currency::Currency::EUR),
            format: CurrencyFormatChoice::Code,
            precision: "2".into(),
            default_value: String::new(),
        }
    }

    #[test]
    fn help_content_is_supplied_and_initially_closed() {
        let state = State::new_draft(draft(), NumberLocale::new("de-DE"));
        let content = State::help_content().expect("Currency settings provide help");
        assert_eq!(content.accessible_name, "Help: Currency Settings");
        assert_eq!(
            content.lines,
            [
                "Precision is 0 or 2 decimal places. Use regional number separators.",
                "Ctrl+Enter stages settings; Escape cancels. Save Attributes to apply them.",
            ]
        );
        assert!(!state.help.is_open());
    }

    #[test]
    fn help_events_preserve_invalid_draft_validation_and_locale_errors() {
        for locale in [NumberLocale::new("de-DE"), Err("locale unavailable".into())] {
            let mut state = State::new_draft(draft(), locale);
            state.update(Event::Precision("1".into()));
            state.update(Event::Default("invalid".into()));
            state.update(Event::Blur(Field::Default));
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
    fn save_validates_untouched_fields_and_keeps_corrections() {
        let mut state = State::new_draft(
            Draft {
                precision: "1".into(),
                default_value: "invalid".into(),
                ..draft()
            },
            NumberLocale::new("de-DE"),
        );
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.field_errors[Field::Precision.index()].is_some());
        assert!(state.field_errors[Field::Default.index()].is_some());
        assert_eq!(state.draft.default_value, "invalid");
        state.update(Event::Precision("2".into()));
        state.update(Event::Default("1,235".into()));
        assert!(state.field_errors.iter().all(Option::is_none));
        let Outcome::Save(definition) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid currency settings should save: {:?}", state.error);
        };
        assert_eq!(definition.default_value, "1.24");
    }

    #[test]
    fn blur_and_currency_changes_revalidate_the_default() {
        let locale = NumberLocale::new("en-US").unwrap();
        let input = locale
            .format_currency(iso_currency::Currency::EUR, CurrencyFormat::Code, "1.00")
            .unwrap();
        let mut state = State::new_draft(
            Draft {
                default_value: input,
                ..draft()
            },
            Ok(locale),
        );
        state.update(Event::Blur(Field::Default));
        assert!(state.field_errors[Field::Default.index()].is_none());
        state.update(Event::Currency(CurrencyChoice(iso_currency::Currency::USD)));
        assert!(state.field_errors[Field::Default.index()].is_some());
        state.update(Event::Default("2.50".into()));
        assert!(state.field_errors[Field::Default.index()].is_none());
    }

    #[test]
    fn locale_failure_is_reported_without_discarding_the_draft() {
        let mut state = State::new_draft(draft(), Err("locale unavailable".into()));
        state.update(Event::Default("2".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert_eq!(state.error.as_deref(), Some("locale unavailable"));
        assert_eq!(state.draft.default_value, "2");
    }
}
