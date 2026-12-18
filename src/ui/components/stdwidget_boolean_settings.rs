//! Adapts the Boolean settings draft to a child settings dialog.

use crate::model::{BooleanSettings, BooleanSettingsDraft};
use crate::ui::style::{
    DIALOG_ACTION_PADDING, DIALOG_ACTION_SPACING, DIALOG_FIELD_SPACING, DIALOG_INPUT_PADDING,
    DIALOG_LABEL_WIDTH, DIALOG_PADDING, DIALOG_SETTINGS_WIDTH, INK, attribute_input_style,
    control_style, panel_style,
};
use iced::widget::{Space, button, column, container, row, text, text_input};
use iced::{Element, Fill, color};

pub(crate) const DEFAULT_INPUT_ID: &str = "boolean-settings-default";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Default(String),
    FocusDefault,
    Save,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: BooleanSettingsDraft,
    error: Option<String>,
}

pub(crate) enum Outcome {
    None,
    FocusDefault,
    Save(BooleanSettings),
    Cancel,
}

impl State {
    /// Creates a dialog around an independent Boolean settings draft.
    pub(crate) fn new(draft: BooleanSettingsDraft) -> Self {
        Self { draft, error: None }
    }

    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Default(value) => self.draft.default_value = value,
            Event::FocusDefault => return Outcome::FocusDefault,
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

    /// Builds the Boolean settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let mut content = column![
            text("Yes/No settings").size(22).color(INK),
            text("Use Yes, No, true, false, 1, or 0; leave empty for no default.")
                .size(13)
                .color(INK),
            text("Ctrl+Enter applies; Escape cancels.")
                .size(13)
                .color(INK),
            row![
                text("Default")
                    .width(DIALOG_LABEL_WIDTH)
                    .size(14)
                    .color(INK),
                text_input("", &self.draft.default_value)
                    .id(DEFAULT_INPUT_ID)
                    .on_input(Event::Default)
                    .on_submit(Event::Save)
                    .padding(DIALOG_INPUT_PADDING)
                    .style(attribute_input_style)
                    .width(Fill),
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center),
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
