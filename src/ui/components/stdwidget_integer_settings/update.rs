//! Handles Integer settings events and validation.

use super::{Event, Outcome, State};
use crate::model::{AttributeDefinition, AttributeType, IntegerSettingsDraft};
use crate::ui::components::stdwidget_dialog::{self, DialogHandler};
use iced::keyboard::{self, Key};

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let settings = self.draft.validated()?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Integer {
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
    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Minimum(value) => self.draft.min = value,
            Event::Maximum(value) => self.draft.max = value,
            Event::Default(value) => self.draft.default_value = value,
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
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    /// Routes keyboard actions for the active integer settings dialog.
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

    fn validate_fields(&self) -> [Option<String>; 3] {
        let candidate = |min: &str, max: &str, default_value: &str| IntegerSettingsDraft {
            min: min.into(),
            max: max.into(),
            default_value: default_value.into(),
        };
        let mut errors = [
            candidate(&self.draft.min, "", "").validated().err(),
            candidate("", &self.draft.max, "").validated().err(),
            candidate("", "", &self.draft.default_value)
                .validated()
                .err(),
        ];
        if errors[0].is_none() && errors[1].is_none() {
            if let Err(error) = candidate(&self.draft.min, &self.draft.max, "").validated() {
                errors[0] = Some(error.clone());
                errors[1] = Some(error);
            } else if errors[2].is_none() {
                errors[2] = self.draft.validated().err();
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::stdwidget_dialog::{DialogAction, HelpEvent};
    use crate::ui::components::stdwidget_integer_settings::Field;

    #[test]
    fn help_events_preserve_invalid_draft_and_validation() {
        let mut state = State::new_draft(IntegerSettingsDraft {
            min: "bad".into(),
            max: "8".into(),
            default_value: "3".into(),
        });
        state.update(Event::Blur(Field::Minimum));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        let error = state.error.clone();
        let touched = state.touched;
        let field_errors = state.field_errors.clone();
        for (event, open) in [
            (HelpEvent::Toggle, true),
            (HelpEvent::Toggle, false),
            (HelpEvent::Open, true),
            (HelpEvent::Dismiss, false),
        ] {
            assert!(matches!(state.update(Event::Help(event)), Outcome::None));
            assert_eq!(state.help.is_open(), open);
            assert_eq!(state.draft.min, "bad");
            assert_eq!(state.draft.max, "8");
            assert_eq!(state.draft.default_value, "3");
            assert_eq!(state.error, error);
            assert_eq!(state.touched, touched);
            assert_eq!(state.field_errors, field_errors);
        }
        state.update(Event::Minimum("2".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::Save(_)
        ));
    }

    #[test]
    fn blur_reports_invalid_values_and_revalidates_dependent_fields() {
        let mut state = State::new_draft(IntegerSettingsDraft::default());
        state.update(Event::Minimum("bad".into()));
        assert!(state.field_errors[Field::Minimum.index()].is_none());
        state.update(Event::Blur(Field::Minimum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        state.update(Event::Minimum("5".into()));
        state.update(Event::Maximum("4".into()));
        state.update(Event::Blur(Field::Maximum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        assert!(state.field_errors[Field::Maximum.index()].is_some());
        state.update(Event::Maximum("8".into()));
        assert!(state.field_errors.iter().all(Option::is_none));
        state.update(Event::Default("9".into()));
        state.update(Event::Blur(Field::Default));
        assert!(state.field_errors[Field::Default.index()].is_some());
        state.update(Event::Maximum("10".into()));
        assert!(state.field_errors[Field::Default.index()].is_none());
    }

    #[test]
    fn saving_untouched_invalid_default_highlights_it_without_discarding_the_draft() {
        let mut state = State::new_draft(IntegerSettingsDraft {
            default_value: "9223372036854775808".into(),
            ..IntegerSettingsDraft::default()
        });
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.field_errors[Field::Default.index()].is_some());
        assert_eq!(state.draft.default_value, "9223372036854775808");
    }
}
