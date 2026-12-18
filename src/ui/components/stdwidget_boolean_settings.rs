//! Adapts the Boolean settings draft to a child settings dialog.

use crate::model::{BooleanSettings, BooleanSettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::{
    DIALOG_FIELD_SPACING, DIALOG_INPUT_PADDING, DIALOG_LABEL_WIDTH, DIALOG_SETTINGS_HEIGHT,
    DIALOG_SETTINGS_WIDTH, INK, attribute_input_style,
};
use iced::widget::{column, row, text, text_input};
use iced::{Element, Fill, color};

pub(crate) const DEFAULT_INPUT_ID: &str = "boolean-settings-default";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Default(String),
    MoveFocus(bool),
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
    MoveFocus(bool),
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

    /// Builds the Boolean settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let mut content = column![
            text("Yes/No settings").size(22).color(INK),
            text("Use Yes, No, true, false, 1, or 0; leave empty for no default.")
                .size(13)
                .color(INK),
            text("Save stages these settings; save Attributes to apply them. Escape cancels.")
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
        stdwidget_dialog::panel(
            stdwidget_dialog::BOOLEAN_SCOPE,
            DIALOG_SETTINGS_WIDTH,
            DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(Event::Save, Event::Cancel),
        )
    }
}
