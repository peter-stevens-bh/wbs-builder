//! Renders the dirty New prompt and owns its focus scope.

use super::{Event, modal_overlay};
use crate::app::workspace;
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::Style;
use iced::Element;
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{column, row, text};

pub(crate) const SCOPE: &str = "dirty-new-dialog";

pub(super) fn panel<Renderer: TextRenderer + 'static>()
-> Element<'static, Event, iced::Theme, Renderer> {
    modal_overlay(stdwidget_dialog::panel(
        SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("Save changes before creating a new WBS?")
                .size(25)
                .color(Style::INK),
            text("The current WBS has unsaved changes.")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![
            stdwidget_dialog::action(
                "Save",
                Event::NativeFile(workspace::native_file::Event::SaveBeforeNew),
                true,
            ),
            stdwidget_dialog::action(
                "Don't Save",
                Event::NativeFile(workspace::native_file::Event::DoNotSaveBeforeNew),
                false,
            ),
            stdwidget_dialog::action(
                "Cancel",
                Event::NativeFile(workspace::native_file::Event::CancelNew),
                false,
            ),
        ]
        .spacing(8),
    ))
}
