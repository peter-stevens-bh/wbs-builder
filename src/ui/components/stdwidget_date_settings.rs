//! Adapts the initial Date settings to a child dialog.

use crate::model::{DateSettings, DateSettingsDraft};
use crate::ui::style::{INK, control_style, panel_style};
use iced::widget::{Space, button, column, container, row, text};
use iced::{Element, Fill};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Save,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: DateSettingsDraft,
}

pub(crate) enum Outcome {
    Save(DateSettings),
    Cancel,
}

impl State {
    pub(crate) fn new(draft: DateSettingsDraft) -> Self {
        Self { draft }
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Save => Outcome::Save(self.draft.validated()),
            Event::Cancel => Outcome::Cancel,
        }
    }

    pub(crate) fn view(&self) -> Element<'static, Event> {
        container(
            column![
                text("Date settings").size(22).color(INK),
                text("Medium presentation; no minimum, maximum, or default. Additional settings will be available later.")
                    .size(14)
                    .color(INK),
                text("Ctrl+Enter applies; Escape cancels.").size(13).color(INK),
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
            ]
            .spacing(12),
        )
        .padding(24)
        .width(440)
        .style(panel_style)
        .into()
    }
}
