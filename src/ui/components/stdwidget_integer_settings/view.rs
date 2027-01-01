//! Builds the Integer settings dialog and its help content.

use super::{Event, Field, State};
use crate::ui::components::stdwidget_dialog::{self, DialogAction, DialogHelp, HelpContent};
use crate::ui::style::{DialogStyleExt, Style};
use iced::Element;
use iced::widget::column;

pub(crate) const MINIMUM_INPUT_ID: &str = "integer-settings-min";
const MAXIMUM_INPUT_ID: &str = "integer-settings-max";
const DEFAULT_INPUT_ID: &str = "integer-settings-default";

impl State {
    /// Builds the integer settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let content = column![]
            .push(stdwidget_dialog::text_field(
                "Minimum",
                "",
                &self.draft.min,
                MINIMUM_INPUT_ID,
                Event::Minimum,
                Event::Blur(Field::Minimum),
                self.field_errors[Field::Minimum.index()].as_deref(),
            ))
            .push(stdwidget_dialog::text_field(
                "Maximum",
                "",
                &self.draft.max,
                MAXIMUM_INPUT_ID,
                Event::Maximum,
                Event::Blur(Field::Maximum),
                self.field_errors[Field::Maximum.index()].as_deref(),
            ))
            .push(stdwidget_dialog::text_field(
                "Default",
                "",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Event::Blur(Field::Default),
                self.field_errors[Field::Default.index()].as_deref(),
            ))
            .spacing_field()
            .dialog_error_message(self.error.as_deref());
        stdwidget_dialog::panel_with_help(
            Self::SCOPE,
            Style::DIALOG_SETTINGS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            "Integer settings",
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
            Self::help_content()
                .map(|content| DialogHelp::new(content, self.help.is_open(), Event::Help)),
        )
    }

    pub(super) fn help_content() -> Option<HelpContent> {
        Some(HelpContent::new(
            "Help: Integer Settings",
            [
                "Bounds are inclusive; leave them empty for no limit.",
                "Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::IntegerSettingsDraft;

    #[test]
    fn help_content_is_supplied_and_initially_closed() {
        let state = State::new_draft(IntegerSettingsDraft::default());
        let content = State::help_content().expect("Integer settings provide help");
        assert_eq!(content.accessible_name, "Help: Integer Settings");
        assert_eq!(
            content.lines,
            [
                "Bounds are inclusive; leave them empty for no limit.",
                "Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
        );
        assert!(!state.help.is_open());
    }
}
