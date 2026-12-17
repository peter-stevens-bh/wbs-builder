//! Adapts the integer settings draft to a child settings dialog.

use crate::model::{IntegerSettings, IntegerSettingsDraft};
use crate::ui::style::{INK, attribute_input_style, control_style, panel_style};
use iced::widget::{Space, button, column, container, row, text, text_input};
use iced::{Element, Fill, Task, color};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Minimum(String),
    Maximum(String),
    Default(String),
    MoveFocus(bool),
    Save,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: IntegerSettingsDraft,
    error: Option<String>,
}

pub(crate) enum Outcome {
    None,
    MoveFocus(bool),
    Save(IntegerSettings),
    Cancel,
}

impl State {
    /// Creates a dialog around an independent integer settings draft.
    pub(crate) fn new(draft: IntegerSettingsDraft) -> Self {
        Self { draft, error: None }
    }

    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Minimum(value) => self.draft.min = value,
            Event::Maximum(value) => self.draft.max = value,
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

    /// Builds the integer settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        fn field(
            label: &'static str,
            value: &str,
            id: &'static str,
            event: fn(String) -> Event,
        ) -> Element<'static, Event> {
            row![
                text(label).width(100).size(14).color(INK),
                text_input("", value)
                    .id(id)
                    .on_input(event)
                    .on_submit(Event::Save)
                    .padding(8)
                    .style(attribute_input_style)
                    .width(Fill),
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center)
            .into()
        }

        let mut content = column![
            text("Integer settings").size(22).color(INK),
            text("Bounds are inclusive; leave them empty for no limit.")
                .size(13)
                .color(INK),
            text("Tab moves between fields; Ctrl+Enter applies; Escape cancels.")
                .size(13)
                .color(INK),
            field(
                "Minimum",
                &self.draft.min,
                "integer-settings-min",
                Event::Minimum
            ),
            field(
                "Maximum",
                &self.draft.max,
                "integer-settings-max",
                Event::Maximum
            ),
            field(
                "Default",
                &self.draft.default_value,
                "integer-settings-default",
                Event::Default
            ),
        ]
        .spacing(12);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }

        content = content.push(
            row![
                Space::new().width(Fill),
                button(text("Cancel"))
                    .padding([10, 16])
                    .style(|_, status| control_style(status, false, false))
                    .on_press(Event::Cancel),
                button(text("Apply"))
                    .padding([10, 16])
                    .style(|_, status| control_style(status, false, true))
                    .on_press(Event::Save),
            ]
            .spacing(8),
        );
        container(content)
            .padding(24)
            .width(440)
            .style(panel_style)
            .into()
    }
}

/// Moves focus among dialog fields without entering the parent dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    use iced::widget::operation::{focus, is_focused};

    is_focused("integer-settings-min").then(move |minimum| {
        if minimum {
            focus(if reverse {
                "integer-settings-default"
            } else {
                "integer-settings-max"
            })
        } else {
            is_focused("integer-settings-max").then(move |maximum| {
                focus(if maximum {
                    if reverse {
                        "integer-settings-min"
                    } else {
                        "integer-settings-default"
                    }
                } else if reverse {
                    "integer-settings-max"
                } else {
                    "integer-settings-min"
                })
            })
        }
    })
}
