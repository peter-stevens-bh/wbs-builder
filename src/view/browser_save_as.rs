//! Renders the browser Save As dialog and owns its focus scope.

use super::{Event, modal_overlay};
use crate::app::workspace;
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::{DialogStyleExt, Style, attribute_input_style, control_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{button, column, row, text};
use iced::{Element, Fill};
use wbs_builder_core::persistence::NativeFileFormat;

pub(crate) const SCOPE: &str = "browser-save-as-dialog";

pub(super) fn panel<Renderer: TextRenderer + 'static>(
    dialog: &workspace::native_file::BrowserSaveAs,
) -> Element<'static, Event, iced::Theme, Renderer> {
    const FILENAME_ID: &str = "browser-save-filename";
    let invalid = dialog.error.is_some();
    let input = iced::widget::text_input("File name", &dialog.filename)
        .id(FILENAME_ID)
        .on_input(|filename| {
            Event::NativeFile(workspace::native_file::Event::SaveFilenameChanged(filename))
        })
        .padding_dialog_input()
        .style(move |theme, status| {
            let mut style = attribute_input_style(theme, status);
            if invalid {
                style.border.color = Style::ERROR;
            }
            style
        })
        .width(Fill);
    let filename = stdwidget_dialog::observe_blur(
        input,
        Event::NativeFile(workspace::native_file::Event::ValidateBrowserSaveAs),
    );
    let formats = [
        (NativeFileFormat::Json, "JSON"),
        (NativeFileFormat::Xml, "XML"),
        (NativeFileFormat::Yaml, "YAML"),
    ]
    .into_iter()
    .fold(row![].spacing(8), |choices, (format, label)| {
        let selected = dialog.format == format;
        choices.push(
            button(text(label).size(14))
                .padding([8, 14])
                .style(move |_, status| control_style(status, false, selected))
                .on_press(Event::NativeFile(
                    workspace::native_file::Event::SaveFormatSelected(format),
                )),
        )
    });
    let mut content = column![
        text("Save WBS file as").size(25).color(Style::INK),
        column![text("File name").dialog_label(), filename,].spacing(6),
        column![text("Format").dialog_label(), formats].spacing(6),
    ]
    .spacing(Style::DIALOG_SECTION_SPACING);
    if let Some(error) = &dialog.error {
        content = content.push(text(error.clone()).dialog_error());
    }
    let save = stdwidget_dialog::action(
        "Save",
        Event::NativeFile(workspace::native_file::Event::ConfirmBrowserSaveAs),
        true,
    );
    let cancel = stdwidget_dialog::action(
        "Cancel",
        Event::NativeFile(workspace::native_file::Event::CancelBrowserSaveAs),
        false,
    );
    modal_overlay(stdwidget_dialog::panel(
        SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        content,
        row![save, cancel].spacing(8),
    ))
}
