//! Builds the Text settings dialog and its help content.

use super::{Event, Field, State};
use crate::ui::components::help_tooltip::{DialogHelp, HelpContent};
use crate::ui::components::stdwidget_dialog::{self, DialogAction};
use crate::ui::style::{DialogStyleExt, Style};
use iced::Element;
use iced::widget::column;

pub(crate) const MINIMUM_INPUT_ID: &str = "text-settings-min";
const MAXIMUM_INPUT_ID: &str = "text-settings-max";

impl State {
    /// Builds the Text settings view.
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
            .spacing_field()
            .dialog_error_message(self.error.as_deref());
        stdwidget_dialog::panel_with_help(
            Self::SCOPE,
            Style::DIALOG_SETTINGS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            "Text settings",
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
            "Help: Text Settings",
            [
                "Minimum and Maximum are optional non-negative whole numbers.",
                "Lengths count Unicode scalar values.",
                "Enter/Tab moves through fields; Ctrl+Enter saves; Escape cancels.",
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
    use crate::model::TextSettingsDraft;

    #[test]
    fn help_content_is_supplied_and_initially_closed() {
        let state = State::new_draft(TextSettingsDraft::default());
        let content = State::help_content().expect("Text settings provide help");
        assert_eq!(content.accessible_name, "Help: Text Settings");
        assert_eq!(
            content.lines,
            [
                "Minimum and Maximum are optional non-negative whole numbers.",
                "Lengths count Unicode scalar values.",
                "Enter/Tab moves through fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
        );
        assert!(!state.help.is_open());
    }
}
