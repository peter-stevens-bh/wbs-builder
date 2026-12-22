//! Adapts the TEMPLATEsettings draft to a child settings dialog.

use crate::model::{TEMPLATESettings, TEMPLATESettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogHandler, DialogOutcome};
use crate::ui::style::{DIALOG_FIELD_SPACING, DIALOG_SETTINGS_HEIGHT, DIALOG_SETTINGS_WIDTH, INK};
use iced::widget::{Space, column, row, text};
use iced::{Element, Fill, Task, color};

pub(crate) const DEFAULT_INPUT_ID: &str = "TEMPLATE-settings-default";
const HELP_TEXT: &str = "TEMPLATE HELP\n\nSave stages these settings; save Attributes to apply them. Escape cancels.";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    // If there is a default value, this event carries it. Otherwise remove it
    Default(String),
    // Add any additional events for this field as needed
    Blur,
    Dialog(DialogAction),
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: TEMPLATESettingsDraft,
    error: Option<String>,
    touched: bool,
    field_error: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Field {
    // List all fields in order as they appear in the dialog
    Default,
}

impl Field {
    fn index(self) -> usize {
        match self {
            // Match each field to its corresponding index, start from 0
          Self::Choices => 0,
        }
    }
}

pub(crate) type Outcome = DialogOutcome<TEMPLATESettings>;

impl DialogHandler for State {
    type Saved = TEMPLATESettings;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched = true;
        self.field_error = self.draft.validated().err();
        self.draft.validated()
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    pub(crate) fn new(draft: TEMPLATESettingsDraft) -> Self {
        Self {
            draft,
            error: None,
            touched: false,
            field_error: None
        }
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {

            Event::Default(value) => self.draft.default_value = value,
            Event::Blur => {
                self.touched = true;
                self.field_error = self.draft.validated().err();
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        if self.touched {
            self.field_error = self.draft.validated().err();
        }
        Outcome::None
    }


    /// Mounted in the outer modal's actual available viewport, not the Attributes stack.


    pub(crate) fn view<Renderer: iced::advanced::text::Renderer + 'static>(
        &self,
    ) -> Element<'static, Event, iced::Theme, Renderer> {
        let mut content = column![
            // Header row with the title of the dialog
            row![
                text("TEMPLATE").size(22).color(INK),
                Space::new().width(Fill)
            ],
            // Default value input field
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
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }

        //
        stdwidget_dialog::panel(
            stdwidget_dialog::TEMPLATE_SCOPE,
            DIALOG_SETTINGS_WIDTH,
            DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
        )
    }
}

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::TEMPLATE_SCOPE, reverse)
}


#[cfg(test)]
mod tests {
    use super::*;

}
