//! Handles Text settings events and validation.

use super::{Event, Field, Outcome, State};
use crate::model::{AttributeDefinition, AttributeType, TextSettingsDraft};
use crate::ui::components::stdwidget_dialog::{self, DialogHandler};
use iced::keyboard::{self, Key};

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let settings = self.draft.validated()?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Text {
            min_length: settings.min_length,
            max_length: settings.max_length,
        };
        definition.default_value.clear();
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    /// Applies a local field or dialog action.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Minimum(value) => self.draft.min = value,
            Event::Maximum(value) => self.draft.max = value,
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

    /// Routes keyboard actions for the active Text settings dialog.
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
        for (index, error) in self.validate_bounds().into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    fn validate_bounds(&self) -> [Option<String>; 2] {
        let candidate = |min: &str, max: &str| TextSettingsDraft {
            min: min.into(),
            max: max.into(),
        };
        let mut errors = [
            candidate(&self.draft.min, "").validated().err(),
            candidate("", &self.draft.max).validated().err(),
        ];
        if errors[0].is_none() && errors[1].is_none() {
            if let Err(error) = candidate(&self.draft.min, &self.draft.max).validated() {
                errors[Field::Minimum.index()] = Some(error.clone());
                errors[Field::Maximum.index()] = Some(error);
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::help_tooltip::HelpEvent;
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use iced::keyboard::key::Named;

    #[test]
    fn help_events_preserve_invalid_draft_and_validation() {
        let mut state = State::new_draft(TextSettingsDraft {
            min: "bad".into(),
            max: "6".into(),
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
            assert_eq!(state.draft.max, "6");
            assert_eq!(state.error, error);
            assert_eq!(state.touched, touched);
            assert_eq!(state.field_errors, field_errors);
        }
        state.update(Event::Minimum("3".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::Save(_)
        ));
    }

    #[test]
    fn f1_opens_idempotently_and_escape_dismisses_before_cancel() {
        let mut state = State::new_draft(TextSettingsDraft::default());
        let modifiers = keyboard::Modifiers::empty();
        for _ in 0..2 {
            let event = state.key_event(&Key::Named(Named::F1), modifiers).unwrap();
            assert!(matches!(event, Event::Help(HelpEvent::Open)));
            assert!(matches!(state.update(event), Outcome::None));
            assert!(state.help.is_open());
        }
        let event = state
            .key_event(&Key::Named(Named::Escape), modifiers)
            .unwrap();
        assert!(matches!(event, Event::Help(HelpEvent::Dismiss)));
        assert!(matches!(state.update(event), Outcome::None));
        assert!(!state.help.is_open());
        let event = state
            .key_event(&Key::Named(Named::Escape), modifiers)
            .unwrap();
        assert!(matches!(state.update(event), Outcome::Cancel));
    }

    #[test]
    fn invalid_drafts_are_revalidated_without_losing_input() {
        let mut state = State::new_draft(TextSettingsDraft {
            min: "bad".into(),
            ..Default::default()
        });
        state.update(Event::Blur(Field::Minimum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        assert_eq!(state.draft.min, "bad");
        state.update(Event::Minimum("3".into()));
        state.update(Event::Maximum("5".into()));
        assert!(state.field_errors.iter().all(Option::is_none));
    }

    #[test]
    fn inverted_bounds_are_reported_on_both_fields() {
        let mut state = State::new_draft(TextSettingsDraft {
            min: "5".into(),
            max: "3".into(),
            ..Default::default()
        });
        state.update(Event::Blur(Field::Minimum));
        state.update(Event::Blur(Field::Maximum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        assert!(state.field_errors[Field::Maximum.index()].is_some());
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
    }

    #[test]
    fn blank_zero_and_equal_bounds_are_valid() {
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
            let mut state = State::new_draft(draft);
            assert!(matches!(
                state.update(Event::Dialog(DialogAction::Save)),
                Outcome::Save(_)
            ));
        }
    }

    #[test]
    fn length_above_product_limit_is_rejected() {
        let mut state = State::new_draft(TextSettingsDraft {
            max: "161".into(),
            ..Default::default()
        });
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        state.update(Event::Blur(Field::Maximum));
        assert!(
            state.field_errors[Field::Maximum.index()]
                .as_deref()
                .is_some_and(|error| error.contains("160"))
        );
    }

    #[test]
    fn legacy_definition_above_limit_opens_as_editable_invalid_draft() {
        let mut definition = AttributeDefinition::text("Legacy".into());
        definition.kind = AttributeType::Text {
            min_length: Some(161),
            max_length: Some(200),
        };

        let state = State::new(definition);

        assert_eq!(state.draft.min, "161");
        assert_eq!(state.draft.max, "200");
    }

    #[test]
    fn valid_save_returns_complete_definition_and_cancel_returns_none() {
        let mut definition = AttributeDefinition::text("Summary".into());
        definition.default_value = "Legacy".into();
        let mut state = State::new(definition.clone());
        state.update(Event::Minimum("3".into()));
        state.update(Event::Maximum("5".into()));
        let Outcome::Save(saved) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid settings should save");
        };
        assert_eq!(saved.id, definition.id);
        assert_eq!(saved.name, definition.name);
        assert_eq!(saved.visible, definition.visible);
        assert!(saved.default_value.is_empty());
        assert!(matches!(
            saved.kind,
            AttributeType::Text {
                min_length: Some(3),
                max_length: Some(5)
            }
        ));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Cancel)),
            Outcome::Cancel
        ));
    }
}
