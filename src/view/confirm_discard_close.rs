//! Renders the discard-before-Close confirmation and owns its focus scope.

use super::{Event, modal_overlay};
use crate::app::workspace;
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::Style;
use iced::Element;
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{column, row, text};

pub(crate) const SCOPE: &str = "confirm-discard-close-dialog";

pub(super) fn panel<Renderer: TextRenderer + 'static>()
-> Element<'static, Event, iced::Theme, Renderer> {
    modal_overlay(stdwidget_dialog::panel(
        SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("Discard unsaved changes?").size(25).color(Style::INK),
            text("Are you sure you want to close the WBS without saving?")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![
            stdwidget_dialog::action(
                "Yes",
                Event::NativeFile(workspace::native_file::Event::ConfirmDiscardClose),
                true,
            ),
            stdwidget_dialog::action(
                "No",
                Event::NativeFile(workspace::native_file::Event::CancelDiscardClose),
                false,
            ),
        ]
        .spacing(8),
    ))
}
