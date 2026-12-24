//! Renders the continue-after-save Open prompt and owns its focus scope.

use super::{Event, modal_overlay};
use crate::app::workspace;
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::Style;
use iced::Element;
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{column, row, text};

pub(crate) const SCOPE: &str = "continue-open-dialog";

pub(super) fn panel<Renderer: TextRenderer + 'static>()
-> Element<'static, Event, iced::Theme, Renderer> {
    modal_overlay(stdwidget_dialog::panel(
        SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("File saved").size(25).color(Style::INK),
            text("Continue opening another WBS?")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![
            stdwidget_dialog::action(
                "Continue Opening",
                Event::NativeFile(workspace::native_file::Event::ContinueOpening),
                true,
            ),
            stdwidget_dialog::action(
                "Stop After Saving",
                Event::NativeFile(workspace::native_file::Event::StopAfterSaving),
                false,
            ),
        ]
        .spacing(8),
    ))
}
