//! Renders the help trigger and popover.

use super::{DialogHelp, HelpContent, HelpEvent};
use crate::ui::components::dismissible_popover::DismissiblePopover;
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::{Style, panel_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{Space, button, column, container, row, text};
use iced::{Element, Fill, Theme};

const HELP_WIDTH: f32 = 300.0;

pub(crate) fn header<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    title: &'static str,
    help: &DialogHelp<'a, Message>,
    id: iced::widget::Id,
    popover: &DismissiblePopover,
) -> Element<'a, Message, Theme, Renderer> {
    let toggle = (help.on_event)(HelpEvent::Toggle);
    let trigger = stdwidget_dialog::focusable_control_with_id(
        button(text("?")).on_press(toggle.clone()).into(),
        toggle,
        Some(id),
    );
    row![
        text(title),
        Space::new().width(Fill),
        popover.trigger(trigger),
    ]
    .spacing(Style::DIALOG_ACTION_SPACING)
    .align_y(iced::Alignment::Center)
    .into()
}

pub(crate) fn popover<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    content: &HelpContent,
    observer: &DismissiblePopover,
) -> Element<'a, Message, Theme, Renderer> {
    let mut guidance = column![];
    for line in &content.lines {
        guidance = guidance.push(text(line.clone()));
    }
    let popover = container(guidance)
        .width(HELP_WIDTH)
        .padding(12)
        .clip(true)
        .style(panel_style);
    observer.top_right(popover.into(), [38.0, 24.0])
}
