//! Renders the About dialog and owns its focus scope.

use super::{Event, modal_overlay};
use crate::ui::Action;
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::Style;
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{Space, column, row, text};
use iced::{Element, Fill};

pub(crate) const SCOPE: &str = "about-dialog";

pub(super) fn panel<Renderer: TextRenderer + 'static>()
-> Element<'static, Event, iced::Theme, Renderer> {
    let close = stdwidget_dialog::action("Close", Event::Action(Action::CloseAbout), true);
    let panel = stdwidget_dialog::panel(
        SCOPE,
        Style::DIALOG_ABOUT_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("About WBS Builder").size(25).color(Style::INK),
            text("A foundation for thoughtful project planning.")
                .size(16)
                .color(Style::MUTED),
            text("Open and save complete JSON, XML, or YAML WBS files, or import an Excel work breakdown.")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![Space::new().width(Fill), close],
    );
    modal_overlay(panel)
}
