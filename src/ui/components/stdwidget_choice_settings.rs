//! Adapts the single-choice settings draft to a child settings dialog.

use crate::model::{ChoiceSettings, ChoiceSettingsDraft};
use crate::ui::components::stdwidget_dialog::DialogAction;
use crate::ui::components::{stdwidget_choice, stdwidget_dialog};
use crate::ui::style::{
    DIALOG_FIELD_SPACING, DIALOG_LABEL_WIDTH, DIALOG_SETTINGS_HEIGHT, DIALOG_SETTINGS_WIDTH, ERROR,
    INK,
};
use iced::widget::{column, row, text};
use iced::{Element, Task, color};

pub(crate) const CHOICES_INPUT_ID: &str = "choice-settings-choices";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Choices(String),
    Default(String),
    Blur(Field),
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
    draft: ChoiceSettingsDraft,
    error: Option<String>,
    touched: [bool; 2],
    field_errors: [Option<String>; 2],
}

pub(crate) enum Outcome {
    None,
    MoveFocus(bool),
    Save(ChoiceSettings),
    Cancel,
}

impl State {
    /// Creates a dialog around an independent single-choice settings draft.
    pub(crate) fn new(draft: ChoiceSettingsDraft) -> Self {
        Self {
            draft,
            error: None,
            touched: [false; 2],
            field_errors: Default::default(),
        }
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

    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Choices(value) => self.draft.choices = value,
            Event::Default(value) => self.draft.default_value = value,
            Event::Blur(field) => {
                self.touched[field.index()] = true;
                self.refresh_field_errors();
                return Outcome::None;
            }
            Event::Dialog(DialogAction::MoveFocus(reverse)) => return Outcome::MoveFocus(reverse),
            Event::Dialog(DialogAction::Save) => {
                self.touched.fill(true);
                self.refresh_field_errors();
                match self.draft.validated() {
                    Ok(settings) => return Outcome::Save(settings),
                    Err(error) => {
                        self.error = Some(error);
                        return Outcome::None;
                    }
                }
            }
            Event::Dialog(DialogAction::Cancel) => return Outcome::Cancel,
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
            .map(|stdwidget_choice::Event::Selected(value)| Event::Default(value));
        let mut default_field = column![stdwidget_dialog::observe_blur(
            choice,
            Event::Blur(Field::Default)
        )]
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = default_error {
            default_field = default_field.push(text(error).size(14).color(ERROR));
        }
        let mut content = column![
            text("Choice settings").size(22).color(INK),
            text("Enter distinct choices separated by commas.")
                .size(13)
                .color(INK),
            text("The default must match a choice, or be empty.")
                .size(13)
                .color(INK),
            text("Choose a default from the list; Ctrl+Enter saves; Escape cancels.")
                .size(13)
                .color(INK),
            text("Save stages these settings; save Attributes to apply them.")
                .size(13)
                .color(INK),
            stdwidget_dialog::text_field(
                "Choices",
                "",
                &self.draft.choices,
                CHOICES_INPUT_ID,
                Event::Choices,
                Event::Blur(Field::Choices),
                self.field_errors[Field::Choices.index()].as_deref(),
            ),
            row![
                text("Default")
                    .width(DIALOG_LABEL_WIDTH)
                    .size(14)
                    .color(INK),
                default_field,
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }
        stdwidget_dialog::panel(
            stdwidget_dialog::CHOICE_SCOPE,
            DIALOG_SETTINGS_WIDTH,
            DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
        )
    }
}

/// Keeps text-input focus within the choice settings dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::CHOICE_SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_selection_and_removed_choices_are_validated() {
        let mut state = State::new(ChoiceSettingsDraft {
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
        let mut state = State::new(ChoiceSettingsDraft {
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

        let mut untouched = State::new(ChoiceSettingsDraft {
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
}
