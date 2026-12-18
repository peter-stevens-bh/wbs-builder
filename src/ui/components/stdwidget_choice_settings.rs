//! Adapts the single-choice settings draft to a child settings dialog.

use crate::model::{ChoiceSettings, ChoiceSettingsDraft};
use crate::ui::components::{stdwidget_choice, stdwidget_dialog};
use crate::ui::style::{
    DIALOG_FIELD_SPACING, DIALOG_INPUT_PADDING, DIALOG_LABEL_WIDTH, DIALOG_SETTINGS_HEIGHT,
    DIALOG_SETTINGS_WIDTH, INK, attribute_input_style,
};
use iced::widget::{column, row, text, text_input};
use iced::{Element, Fill, Task, color};

pub(crate) const CHOICES_INPUT_ID: &str = "choice-settings-choices";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Choices(String),
    Default(String),
    MoveFocus(bool),
    Save,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: ChoiceSettingsDraft,
    error: Option<String>,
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
        Self { draft, error: None }
    }

    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Choices(value) => self.draft.choices = value,
            Event::Default(value) => self.draft.default_value = value,
            Event::MoveFocus(reverse) => return Outcome::MoveFocus(reverse),
            Event::Save => match self.draft.validated() {
                Ok(settings) => return Outcome::Save(settings),
                Err(error) => {
                    self.error = Some(error);
                    return Outcome::None;
                }
            },
            Event::Cancel => return Outcome::Cancel,
        }
        self.error = None;
        Outcome::None
    }

    /// Builds the single-choice settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        fn field(
            label: &'static str,
            value: &str,
            id: &'static str,
            event: fn(String) -> Event,
        ) -> Element<'static, Event> {
            row![
                text(label).width(DIALOG_LABEL_WIDTH).size(14).color(INK),
                text_input("", value)
                    .id(id)
                    .on_input(event)
                    .padding(DIALOG_INPUT_PADDING)
                    .style(attribute_input_style)
                    .width(Fill),
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center)
            .into()
        }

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
            field(
                "Choices",
                &self.draft.choices,
                CHOICES_INPUT_ID,
                Event::Choices
            ),
            row![
                text("Default")
                    .width(DIALOG_LABEL_WIDTH)
                    .size(14)
                    .color(INK),
                stdwidget_choice::ChoiceView::new(&choices, &default_value)
                    .view_valid_options_focusable()
                    .map(|stdwidget_choice::Event::Selected(value)| Event::Default(value)),
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if default_missing {
            content = content.push(
                text(format!(
                    "Previous default '{}' is not a choice; select a value or (empty).",
                    self.draft.default_value
                ))
                .size(14)
                .color(color!(0xf14c4c)),
            );
        }
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }
        stdwidget_dialog::panel(
            stdwidget_dialog::CHOICE_SCOPE,
            DIALOG_SETTINGS_WIDTH,
            DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(Event::Save, Event::Cancel),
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
        let Outcome::Save(settings) = state.update(Event::Save) else {
            panic!("a numeric choice should be a valid default");
        };
        assert_eq!(settings.default_value, "0");

        state.update(Event::Choices("Open, Done".into()));
        assert!(matches!(state.update(Event::Save), Outcome::None));
        assert_eq!(state.draft.default_value, "0");
        state.update(Event::Default("Done".into()));
        let Outcome::Save(settings) = state.update(Event::Save) else {
            panic!("a listed default should save");
        };
        assert_eq!(settings.default_value, "Done");
        state.update(Event::Default(String::new()));
        let Outcome::Save(settings) = state.update(Event::Save) else {
            panic!("an empty default should save");
        };
        assert_eq!(settings.default_value, "");
    }
}
