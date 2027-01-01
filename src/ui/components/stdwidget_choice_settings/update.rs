//! Handles Choice settings events and validation.

use super::{Event, Outcome, State};
use crate::model::{AttributeDefinition, AttributeType, ChoiceSettingsDraft};
use crate::ui::components::stdwidget_dialog::{self, DialogHandler};
use iced::keyboard::{self, Key};

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let settings = self.draft.validated()?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Choice {
            choices: settings.choices,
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
            Event::Opened => return Outcome::None,
            Event::Choices(value) => self.draft.choices = value,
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
        let choices_error = ChoiceSettingsDraft {
            choices: self.draft.choices.clone(),
            default_value: String::new(),
        }
        .validated()
        .err();
        let default_error = if choices_error.is_none() {
            self.draft.validated().err()
        } else {
            None
        };
        [choices_error, default_error]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::help_tooltip::HelpEvent;
    use crate::ui::components::stdwidget_choice_settings::Field;
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use iced::keyboard::{Modifiers, key::Named};

    #[test]
    fn default_selection_and_removed_choices_are_validated() {
        let mut state = State::new_draft(ChoiceSettingsDraft {
            choices: "Open, Done, 0".into(),
            default_value: String::new(),
        });
        state.update(Event::Default("0".into()));
        let Outcome::Save(settings) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("a numeric choice should be a valid default");
        };
        assert_eq!(settings.default_value, "0");

        state.update(Event::Choices("Open, Done".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert_eq!(state.draft.default_value, "0");
        state.update(Event::Default("Done".into()));
        let Outcome::Save(settings) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("a listed default should save");
        };
        assert_eq!(settings.default_value, "Done");
        state.update(Event::Default(String::new()));
        let Outcome::Save(settings) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("an empty default should save");
        };
        assert_eq!(settings.default_value, "");
    }

    #[test]
    fn blur_and_save_validate_choices_and_revalidate_the_default() {
        let mut state = State::new_draft(ChoiceSettingsDraft {
            choices: "Open, open".into(),
            default_value: "Open".into(),
        });
        state.update(Event::Blur(Field::Choices));
        assert!(state.field_errors[Field::Choices.index()].is_some());
        state.update(Event::Choices("Open, Done".into()));
        assert!(state.field_errors[Field::Choices.index()].is_none());
        state.update(Event::Blur(Field::Default));
        state.update(Event::Choices("Done".into()));
        assert!(state.field_errors[Field::Default.index()].is_some());
        state.update(Event::Default("Done".into()));
        assert!(state.field_errors[Field::Default.index()].is_none());

        let mut untouched = State::new_draft(ChoiceSettingsDraft {
            choices: "One,".into(),
            default_value: String::new(),
        });
        assert!(matches!(
            untouched.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(untouched.field_errors[Field::Choices.index()].is_some());
        assert_eq!(untouched.draft.choices, "One,");
    }

    #[test]
    fn help_routes_keyboard_actions_without_changing_invalid_draft() {
        let mut state = State::new_draft(ChoiceSettingsDraft {
            choices: "One, one".into(),
            default_value: "One".into(),
        });
        state.update(Event::Blur(Field::Choices));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        let draft = state.draft.clone();
        let error = state.error.clone();
        let field_errors = state.field_errors.clone();

        assert!(!state.help.is_open());
        assert!(matches!(
            state.key_event(&iced::keyboard::Key::Named(Named::F1), Modifiers::empty()),
            Some(Event::Help(HelpEvent::Open))
        ));
        state.update(Event::Help(HelpEvent::Open));
        assert_eq!(state.draft, draft);
        assert_eq!(state.error, error);
        assert_eq!(state.field_errors, field_errors);

        assert!(matches!(
            state.key_event(
                &iced::keyboard::Key::Named(Named::Escape),
                Modifiers::empty()
            ),
            Some(Event::Help(HelpEvent::Dismiss))
        ));
        state.update(Event::Help(HelpEvent::Dismiss));
        assert_eq!(state.draft, draft);
        assert_eq!(state.error, error);
        assert_eq!(state.field_errors, field_errors);
        assert!(matches!(
            state.key_event(
                &iced::keyboard::Key::Named(Named::Escape),
                Modifiers::empty()
            ),
            Some(Event::Dialog(DialogAction::Cancel))
        ));
    }

    #[test]
    fn help_content_preserves_choice_guidance() {
        let content = State::help_content().expect("Choice Settings provides help");
        assert_eq!(content.accessible_name, "Help: Choice Settings");
        assert_eq!(
            content.lines,
            [
                "Enter distinct choices separated by commas.",
                "The default must match a choice, or be empty.",
                "Choose a default from the list; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
        );
    }
}
