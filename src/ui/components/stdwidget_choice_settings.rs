//! Adapts the single-choice settings draft to a child settings dialog.

use crate::model::{ChoiceSettings, ChoiceSettingsDraft};
use crate::ui::style::{
    DIALOG_ACTION_PADDING, DIALOG_ACTION_SPACING, DIALOG_FIELD_SPACING, DIALOG_INPUT_PADDING,
    DIALOG_LABEL_WIDTH, DIALOG_PADDING, DIALOG_SETTINGS_WIDTH, INK, attribute_input_style,
    control_style, panel_style,
};
use iced::widget::{Space, button, column, container, row, text, text_input};
use iced::{Element, Fill, Task, color};

pub(crate) const CHOICES_INPUT_ID: &str = "choice-settings-choices";
const DEFAULT_INPUT_ID: &str = "choice-settings-default";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Choices(String),
    Default(String),
    MoveFocus,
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
    MoveFocus,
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
            Event::MoveFocus => return Outcome::MoveFocus,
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
                    .on_submit(Event::Save)
                    .padding(DIALOG_INPUT_PADDING)
                    .style(attribute_input_style)
                    .width(Fill),
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center)
            .into()
        }

        let mut content = column![
            text("Choice settings").size(22).color(INK),
            text("Enter distinct choices separated by commas.")
                .size(13)
                .color(INK),
            text("The default must match a choice, or be empty.")
                .size(13)
                .color(INK),
            text("Tab moves between fields; Ctrl+Enter applies; Escape cancels.")
                .size(13)
                .color(INK),
            field(
                "Choices",
                &self.draft.choices,
                CHOICES_INPUT_ID,
                Event::Choices
            ),
            field(
                "Default",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default
            ),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }
        content = content.push(
            row![
                Space::new().width(Fill),
                button(text("Cancel"))
                    .padding(DIALOG_ACTION_PADDING)
                    .style(|_, status| control_style(status, false, false))
                    .on_press(Event::Cancel),
                button(text("Apply"))
                    .padding(DIALOG_ACTION_PADDING)
                    .style(|_, status| control_style(status, false, true))
                    .on_press(Event::Save),
            ]
            .spacing(DIALOG_ACTION_SPACING),
        );
        container(content)
            .padding(DIALOG_PADDING)
            .width(DIALOG_SETTINGS_WIDTH)
            .style(panel_style)
            .into()
    }
}

/// Moves focus between choice settings without entering the parent dialog.
pub(crate) fn move_focus() -> Task<Event> {
    use iced::widget::operation::{focus, is_focused};

    is_focused(CHOICES_INPUT_ID).then(|choices| {
        focus(if choices {
            DEFAULT_INPUT_ID
        } else {
            CHOICES_INPUT_ID
        })
    })
}
