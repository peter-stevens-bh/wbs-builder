//! Adapts currency settings to a localized child dialog.

use crate::model::{CurrencyFormat, CurrencySettingsDraft};
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogHandler, DialogOutcome};
use crate::ui::components::{stdwidget_choice, stdwidget_dialog};
use crate::ui::number_locale::NumberLocale;
use crate::ui::style::{
    DIALOG_FIELD_SPACING, DIALOG_LABEL_WIDTH, DIALOG_SETTINGS_HEIGHT, DIALOG_STANDARD_WIDTH, INK,
};
use iced::widget::{column, row, text};
use iced::{Element, Task, color};
use iso_currency::IntoEnumIterator;

pub(crate) const CURRENCY_INPUT_ID: &str = "currency-settings-currency";
const FORMAT_INPUT_ID: &str = "currency-settings-format";
const PRECISION_INPUT_ID: &str = "currency-settings-precision";
const DEFAULT_INPUT_ID: &str = "currency-settings-default";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CurrencyChoice(pub(crate) iso_currency::Currency);

impl std::fmt::Display for CurrencyChoice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} — {}", self.0.code(), self.0.name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CurrencyFormatChoice {
    Symbol,
    Code,
}

impl std::fmt::Display for CurrencyFormatChoice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Symbol => "Symbol",
            Self::Code => "ISO code",
        })
    }
}

impl From<CurrencyFormatChoice> for CurrencyFormat {
    fn from(format: CurrencyFormatChoice) -> Self {
        match format {
            CurrencyFormatChoice::Symbol => Self::Symbol,
            CurrencyFormatChoice::Code => Self::Code,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Currency(CurrencyChoice),
    Format(CurrencyFormatChoice),
    Precision(String),
    Default(String),
    Blur(Field),
    Dialog(DialogAction),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Field {
    Precision,
    Default,
}

impl Field {
    fn index(self) -> usize {
        match self {
            Self::Precision => 0,
            Self::Default => 1,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Draft {
    pub currency: CurrencyChoice,
    pub format: CurrencyFormatChoice,
    pub precision: String,
    pub default_value: String,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: Draft,
    locale: Result<NumberLocale, String>,
    error: Option<String>,
    touched: [bool; 2],
    field_errors: [Option<String>; 2],
}

pub(crate) type Outcome = DialogOutcome<Draft>;

impl DialogHandler for State {
    type Saved = Draft;

    fn save(&mut self) -> Result<Draft, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        self.validated()
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    pub(crate) fn new(draft: Draft, locale: Result<NumberLocale, String>) -> Self {
        Self {
            draft,
            locale,
            error: None,
            touched: [false; 2],
            field_errors: Default::default(),
        }
    }

    fn canonical(&self, precision: &str, default_value: String) -> CurrencySettingsDraft {
        CurrencySettingsDraft {
            currency: self.draft.currency.0,
            format: self.draft.format.into(),
            precision: precision.to_owned(),
            default_value,
        }
    }

    fn refresh_field_errors(&mut self) {
        let precision_error = self
            .canonical(&self.draft.precision, String::new())
            .validated()
            .err();
        let default_error = self.locale.as_ref().ok().and_then(|locale| {
            locale
                .parse_currency(
                    self.draft.currency.0,
                    self.draft.format.into(),
                    &self.draft.default_value,
                )
                .and_then(|value| {
                    let precision = if precision_error.is_some() {
                        "2"
                    } else {
                        &self.draft.precision
                    };
                    self.canonical(precision, value).validated().map(|_| ())
                })
                .err()
        });
        for (index, error) in [precision_error, default_error].into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    fn validated(&self) -> Result<Draft, String> {
        let locale = self.locale.as_ref().map_err(Clone::clone)?;
        let default = locale
            .parse_currency(
                self.draft.currency.0,
                self.draft.format.into(),
                &self.draft.default_value,
            )
            .map_err(|error| format!("Default: {error}"))?;
        let settings = self.canonical(&self.draft.precision, default).validated()?;
        Ok(Draft {
            currency: self.draft.currency,
            format: self.draft.format,
            precision: settings.precision.to_string(),
            default_value: locale.format(&settings.default_value)?,
        })
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Currency(value) => self.draft.currency = value,
            Event::Format(value) => self.draft.format = value,
            Event::Precision(value) => self.draft.precision = value,
            Event::Default(value) => self.draft.default_value = value,
            Event::Blur(field) => {
                self.touched[field.index()] = true;
                self.refresh_field_errors();
                if let Err(error) = &self.locale {
                    self.error = Some(error.clone());
                }
                return Outcome::None;
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    pub(crate) fn view(&self) -> Element<'static, Event> {
        let mut content = column![
            text("Currency settings").size(22).color(INK),
            text("Precision is 0 or 2 decimal places. Use regional number separators.")
                .size(13)
                .color(INK),
            text("Ctrl+Enter stages settings; Escape cancels. Save Attributes to apply them.")
                .size(13)
                .color(INK),
            row![
                text("Currency")
                    .width(DIALOG_LABEL_WIDTH)
                    .size(14)
                    .color(INK),
                currency_selector(self.draft.currency),
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center),
            row![
                text("Format").width(DIALOG_LABEL_WIDTH).size(14).color(INK),
                format_selector(self.draft.format),
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center),
            stdwidget_dialog::text_field(
                "Precision",
                "",
                &self.draft.precision,
                PRECISION_INPUT_ID,
                Event::Precision,
                Event::Blur(Field::Precision),
                self.field_errors[Field::Precision.index()].as_deref()
            ),
            stdwidget_dialog::text_field(
                "Default",
                "",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Event::Blur(Field::Default),
                self.field_errors[Field::Default.index()].as_deref()
            ),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }
        stdwidget_dialog::panel(
            stdwidget_dialog::CURRENCY_SCOPE,
            DIALOG_STANDARD_WIDTH,
            DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
        )
    }
}

pub(super) fn currency_selector<Renderer: iced::advanced::text::Renderer + 'static>(
    currency: CurrencyChoice,
) -> Element<'static, Event, iced::Theme, Renderer> {
    stdwidget_choice::focusable(
        iso_currency::Currency::iter().map(CurrencyChoice).collect(),
        Some(currency),
        Event::Currency,
        Some(CURRENCY_INPUT_ID),
    )
}

pub(super) fn format_selector<Renderer: iced::advanced::text::Renderer + 'static>(
    format: CurrencyFormatChoice,
) -> Element<'static, Event, iced::Theme, Renderer> {
    stdwidget_choice::focusable(
        vec![CurrencyFormatChoice::Symbol, CurrencyFormatChoice::Code],
        Some(format),
        Event::Format,
        Some(FORMAT_INPUT_ID),
    )
}

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::CURRENCY_SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> Draft {
        Draft {
            currency: CurrencyChoice(iso_currency::Currency::EUR),
            format: CurrencyFormatChoice::Code,
            precision: "2".into(),
            default_value: String::new(),
        }
    }

    #[test]
    fn save_validates_untouched_fields_and_keeps_corrections() {
        let mut state = State::new(
            Draft {
                precision: "1".into(),
                default_value: "invalid".into(),
                ..draft()
            },
            NumberLocale::new("de-DE"),
        );
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.field_errors[Field::Precision.index()].is_some());
        assert!(state.field_errors[Field::Default.index()].is_some());
        assert_eq!(state.draft.default_value, "invalid");
        state.update(Event::Precision("2".into()));
        state.update(Event::Default("1,235".into()));
        assert!(state.field_errors.iter().all(Option::is_none));
        let Outcome::Save(settings) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid currency settings should save: {:?}", state.error);
        };
        assert_eq!(settings.default_value, "1,24");
    }

    #[test]
    fn blur_and_currency_changes_revalidate_the_default() {
        let locale = NumberLocale::new("en-US").unwrap();
        let input = locale
            .format_currency(iso_currency::Currency::EUR, CurrencyFormat::Code, "1.00")
            .unwrap();
        let mut state = State::new(
            Draft {
                default_value: input,
                ..draft()
            },
            Ok(locale),
        );
        state.update(Event::Blur(Field::Default));
        assert!(state.field_errors[Field::Default.index()].is_none());
        state.update(Event::Currency(CurrencyChoice(iso_currency::Currency::USD)));
        assert!(state.field_errors[Field::Default.index()].is_some());
        state.update(Event::Default("2.50".into()));
        assert!(state.field_errors[Field::Default.index()].is_none());
    }

    #[test]
    fn locale_failure_is_reported_without_discarding_the_draft() {
        let mut state = State::new(draft(), Err("locale unavailable".into()));
        state.update(Event::Default("2".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert_eq!(state.error.as_deref(), Some("locale unavailable"));
        assert_eq!(state.draft.default_value, "2");
    }
}
