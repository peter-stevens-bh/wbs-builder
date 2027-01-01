//! Builds the Number settings dialog and its help content.

use super::{Event, Field, State};
use crate::ui::components::stdwidget_dialog::{self, DialogAction, DialogHelp, HelpContent};
use crate::ui::style::{DialogStyleExt, Style};
use iced::Element;
use iced::widget::column;

pub(crate) const PRECISION_INPUT_ID: &str = "number-settings-precision";
const MINIMUM_INPUT_ID: &str = "number-settings-min";
const MAXIMUM_INPUT_ID: &str = "number-settings-max";
const DEFAULT_INPUT_ID: &str = "number-settings-default";

impl State {
    /// Builds the number settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let content = column![]
            .push(stdwidget_dialog::text_field(
                "Precision",
                "",
                &self.draft.precision,
                PRECISION_INPUT_ID,
                Event::Precision,
                Event::Blur(Field::Precision),
                self.field_errors[Field::Precision.index()].as_deref(),
            ))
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
            "Number settings",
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
            "Help: Number Settings",
            [
                "Precision is 0–9 decimal places. Bounds are inclusive and optional.",
                "Use regional number separators. Leave the default empty for no default.",
                "Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        ))
    }
}
