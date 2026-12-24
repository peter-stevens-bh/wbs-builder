//! Renders native-file error dialogs and owns their focus scope.

use super::{Event, modal_overlay};
use crate::app::workspace;
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::Style;
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{Space, column, row, text};
use iced::{Element, Fill};

pub(crate) const SCOPE: &str = "native-open-error-dialog";

pub(super) fn panel<Renderer: TextRenderer + 'static>(
    error: &str,
    save: bool,
) -> Element<'static, Event, iced::Theme, Renderer> {
    let close = stdwidget_dialog::action(
        "Close",
        Event::NativeFile(workspace::native_file::Event::CloseError),
        true,
    );
    let panel = stdwidget_dialog::panel(
        SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text(if save {
                "Could not save file"
            } else {
                "Could not open file"
            })
            .size(25)
            .color(Style::INK),
            text(error.to_owned()).size(15).color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![Space::new().width(Fill), close],
    );
    modal_overlay(panel)
}
