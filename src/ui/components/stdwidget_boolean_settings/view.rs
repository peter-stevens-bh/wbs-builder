//! Builds the Boolean settings dialog.

use super::{Event, State};
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::{DialogStyleExt, Style};
use iced::widget::{Space, column, row, text};
use iced::{Element, Fill};

pub(crate) const DEFAULT_INPUT_ID: &str = "boolean-settings-default";
const HELP_TEXT: &str = "Use Yes, No, true, false, 1, or 0; leave empty for no default.\n\nSave stages these settings; save Attributes to apply them. Escape cancels.";

impl State {
    /// Mounted in the outer modal's actual available viewport, not the Attributes stack.

    pub(crate) fn view<Renderer: iced::advanced::text::Renderer + 'static>(
        &self,
    ) -> Element<'static, Event, iced::Theme, Renderer> {
        let content = column![
            row![
                text("Yes/No settings").dialog_title(),
                Space::new().width(Fill)
            ],
            stdwidget_dialog::text_field(
                "Default",
                "",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Event::Blur,
                self.field_error.as_deref(),
            ),
        ]
        .spacing_field();
        content
            .dialog_error_message(self.error.as_deref())
            .into_save_cancel_panel(
                Self::SCOPE,
                Style::DIALOG_SETTINGS_WIDTH,
                Style::DIALOG_SETTINGS_HEIGHT,
                Event::Dialog,
            )
    }
}
