//! Builds the Currency settings dialog and its help content.

use super::{CurrencyChoice, CurrencyFormatChoice, Event, Field, State};
use crate::ui::components::stdwidget_choice;
use crate::ui::components::stdwidget_dialog::{self, DialogAction, DialogHelp, HelpContent};
use crate::ui::style::{DialogStyleExt, Style};
use iced::Element;
use iced::widget::{column, row, text};
use iso_currency::IntoEnumIterator;

pub(crate) const CURRENCY_INPUT_ID: &str = "currency-settings-currency";
const FORMAT_INPUT_ID: &str = "currency-settings-format";
const PRECISION_INPUT_ID: &str = "currency-settings-precision";
const DEFAULT_INPUT_ID: &str = "currency-settings-default";

impl State {
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let content = column![]
            .push(
                row![
                    text("Currency").dialog_label(),
                    currency_selector(self.draft.currency),
                ]
                .spacing_field()
                .align_y(iced::Alignment::Center),
            )
            .push(
                row![
                    text("Format").dialog_label(),
                    format_selector(self.draft.format),
                ]
                .spacing_field()
                .align_y(iced::Alignment::Center),
            )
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
            Style::DIALOG_STANDARD_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            "Currency settings",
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
            "Help: Currency Settings",
            [
                "Precision is 0 or 2 decimal places. Use regional number separators.",
                "Ctrl+Enter stages settings; Escape cancels. Save Attributes to apply them.",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        ))
    }
}

pub(in crate::ui::components) fn currency_selector<
    Renderer: iced::advanced::text::Renderer + 'static,
>(
    currency: CurrencyChoice,
) -> Element<'static, Event, iced::Theme, Renderer> {
    stdwidget_choice::focusable(
        iso_currency::Currency::iter().map(CurrencyChoice).collect(),
        Some(currency),
        Event::Currency,
        Some(CURRENCY_INPUT_ID),
    )
}

pub(in crate::ui::components) fn format_selector<
    Renderer: iced::advanced::text::Renderer + 'static,
>(
    format: CurrencyFormatChoice,
) -> Element<'static, Event, iced::Theme, Renderer> {
    stdwidget_choice::focusable(
        vec![CurrencyFormatChoice::Symbol, CurrencyFormatChoice::Code],
        Some(format),
        Event::Format,
        Some(FORMAT_INPUT_ID),
    )
}
