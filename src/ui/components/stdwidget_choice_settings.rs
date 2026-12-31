//! Adapts the single-choice settings draft to a child settings dialog.

use crate::model::{AttributeDefinition, AttributeType, ChoiceSettingsDraft};
use crate::ui::components::help_tooltip::{DialogHelp, HelpContent, HelpEvent};
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogHandler, DialogOutcome};
use crate::ui::components::{stdwidget_choice, stdwidget_dialog};
use crate::ui::style::{DialogStyleExt, Style};
use iced::keyboard::{self, Key};
use iced::widget::{column, row, text};
use iced::{Element, Task};

pub(crate) const CHOICES_INPUT_ID: &str = "choice-settings-choices";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Opened,
    Choices(String),
    Default(String),
    Blur(Field),
    Help(HelpEvent),
    Dialog(DialogAction),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Field {
    Choices,
    Default,
}

impl Field {
    fn index(self) -> usize {
        match self {
            Self::Choices => 0,
            Self::Default => 1,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    definition: AttributeDefinition,
    draft: ChoiceSettingsDraft,
    error: Option<String>,
    touched: [bool; 2],
    field_errors: [Option<String>; 2],
    help_open: bool,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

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
    const SCOPE: &str = "choice-settings-dialog";

    /// Creates a dialog around an independent single-choice settings draft.
    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let AttributeType::Choice { choices } = &definition.kind else {
            panic!("Choice editor requires a Choice definition");
        };
        let draft = ChoiceSettingsDraft {
            choices: choices.join(", "),
            default_value: definition.default_value.clone(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(definition: AttributeDefinition, draft: ChoiceSettingsDraft) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: [false; 2],
            field_errors: Default::default(),
            help_open: false,
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: ChoiceSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }

    fn refresh_field_errors(&mut self) {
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
        for (index, error) in [choices_error, default_error].into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    fn help_content() -> Option<HelpContent> {
        Some(HelpContent::new(
            "Help: Choice Settings",
            [
                "Enter distinct choices separated by commas.",
                "The default must match a choice, or be empty.",
                "Choose a default from the list; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        ))
    }

    pub(crate) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        stdwidget_dialog::settings_key_event(
            key,
            modifiers,
            self.help_open,
            || Self::help_content().is_some(),
            Event::Help,
            Event::Dialog,
        )
    }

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
                match event {
                    HelpEvent::Toggle => self.help_open = !self.help_open,
                    HelpEvent::Open => self.help_open = true,
                    HelpEvent::Dismiss => self.help_open = false,
                }
                return Outcome::None;
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    /// Builds the single-choice settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let choices: Vec<String> = self
            .draft
            .choices
            .split(',')
            .map(str::trim)
            .filter(|choice| !choice.is_empty())
            .map(str::to_owned)
            .collect();
        let default_value = self
            .draft
            .validated()
            .map(|settings| settings.default_value)
            .unwrap_or_else(|_| self.draft.default_value.clone());
        let default_missing = !default_value.is_empty() && !choices.contains(&default_value);
        let default_error = if default_missing {
            Some(format!(
                "Previous default '{}' is not a choice; select a value or (empty).",
                self.draft.default_value
            ))
        } else {
            self.field_errors[Field::Default.index()].clone()
        };
        let choice = stdwidget_choice::ChoiceView::new(&choices, &default_value)
            .view_valid_options_focusable(default_error.is_some())
            .map(|event| match event {
                stdwidget_choice::Event::Opened => Event::Opened,
                stdwidget_choice::Event::Selected(value) => Event::Default(value),
            });
        let mut default_field = column![stdwidget_dialog::observe_blur(
            choice,
            Event::Blur(Field::Default)
        )]
        .spacing_field();
        if let Some(error) = default_error {
            default_field = default_field.push(text(error).dialog_error());
        }
        let content = column![]
            .push(stdwidget_dialog::text_field(
                "Choices",
                "",
                &self.draft.choices,
                CHOICES_INPUT_ID,
                Event::Choices,
                Event::Blur(Field::Choices),
                self.field_errors[Field::Choices.index()].as_deref(),
            ))
            .push(
                row![text("Default").dialog_label(), default_field,]
                    .spacing_field()
                    .align_y(iced::Alignment::Center),
            )
            .spacing_field();
        let content = content.dialog_error_message(self.error.as_deref());
        stdwidget_dialog::panel_with_help(
            Self::SCOPE,
            Style::DIALOG_SETTINGS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            "Choice settings",
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
            Self::help_content()
                .map(|content| DialogHelp::new(content, self.help_open, Event::Help)),
        )
    }
}

/// Keeps text-input focus within the choice settings dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;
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

        assert!(!state.help_open);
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
