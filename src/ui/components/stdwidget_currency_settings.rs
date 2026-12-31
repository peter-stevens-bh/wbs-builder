//! Adapts currency settings to a localized child dialog.

use crate::model::{AttributeDefinition, AttributeType, CurrencyFormat, CurrencySettingsDraft};
use crate::ui::components::stdwidget_dialog::{
    DialogAction, DialogHandler, DialogHelp, DialogOutcome, HelpContent, HelpEvent,
};
use crate::ui::components::{stdwidget_choice, stdwidget_dialog};
use crate::ui::number_locale::NumberLocale;
use crate::ui::style::{DialogStyleExt, Style};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{column, row, text};
use iced::{Element, Task};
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
    Help(HelpEvent),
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
    definition: AttributeDefinition,
    draft: Draft,
    locale: Result<NumberLocale, String>,
    error: Option<String>,
    touched: [bool; 2],
    field_errors: [Option<String>; 2],
    help_open: bool,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<AttributeDefinition, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let draft = self.validated()?;
        let locale = self.locale.as_ref().map_err(Clone::clone)?;
        let precision = draft
            .precision
            .parse::<u32>()
            .map_err(|_| "precision must be 0 or 2.".to_owned())?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Currency {
            currency: draft.currency.0,
            format: draft.format.into(),
            precision,
        };
        definition.default_value =
            locale.parse_currency(draft.currency.0, draft.format.into(), &draft.default_value)?;
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    const SCOPE: &str = "currency-settings-dialog";

    pub(crate) fn new(
        definition: AttributeDefinition,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        let AttributeType::Currency {
            currency,
            format,
            precision,
        } = &definition.kind
        else {
            panic!("Currency editor requires a Currency definition");
        };
        let draft = Draft {
            currency: CurrencyChoice(*currency),
            format: match format {
                CurrencyFormat::Symbol => CurrencyFormatChoice::Symbol,
                CurrencyFormat::Code => CurrencyFormatChoice::Code,
            },
            precision: precision.to_string(),
            default_value: locale
                .as_ref()
                .ok()
                .and_then(|locale| {
                    locale
                        .format_currency(*currency, *format, &definition.default_value)
                        .ok()
                })
                .unwrap_or_else(|| definition.default_value.clone()),
        };
        Self::from_definition(definition, draft, locale)
    }

    fn from_definition(
        definition: AttributeDefinition,
        draft: Draft,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        Self {
            definition,
            draft,
            locale,
            error: None,
            touched: [false; 2],
            field_errors: Default::default(),
            help_open: false,
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: Draft, locale: Result<NumberLocale, String>) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft, locale)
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

    fn help_content() -> Option<HelpContent> {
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

    pub(crate) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        match key.as_ref() {
            Key::Named(Named::F1) if Self::help_content().is_some() => {
                Some(Event::Help(HelpEvent::Open))
            }
            Key::Named(Named::Escape) if self.help_open => Some(Event::Help(HelpEvent::Dismiss)),
            Key::Named(Named::Escape) => Some(Event::Dialog(DialogAction::Cancel)),
            Key::Named(Named::Enter) if modifiers.control() => {
                Some(Event::Dialog(DialogAction::Save))
            }
            _ => stdwidget_dialog::navigation_direction(key, modifiers)
                .map(|reverse| Event::Dialog(DialogAction::MoveFocus(reverse))),
        }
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
            Event::Help(event) => {
                match event {
                    HelpEvent::Toggle => self.help_open = !self.help_open,
                    HelpEvent::Open => self.help_open = true,
                    HelpEvent::Dismiss => self.help_open = false,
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
                .map(|content| DialogHelp::new(content, self.help_open, Event::Help)),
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
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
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
    fn help_content_is_supplied_and_initially_closed() {
        let state = State::new_draft(draft(), NumberLocale::new("de-DE"));
        let content = State::help_content().expect("Currency settings provide help");
        assert_eq!(content.accessible_name, "Help: Currency Settings");
        assert_eq!(
            content.lines,
            [
                "Precision is 0 or 2 decimal places. Use regional number separators.",
                "Ctrl+Enter stages settings; Escape cancels. Save Attributes to apply them.",
            ]
        );
        assert!(!state.help_open);
    }

    #[test]
    fn help_events_preserve_invalid_draft_validation_and_locale_errors() {
        for locale in [NumberLocale::new("de-DE"), Err("locale unavailable".into())] {
            let mut state = State::new_draft(draft(), locale);
            state.update(Event::Precision("1".into()));
            state.update(Event::Default("invalid".into()));
            state.update(Event::Blur(Field::Default));
            assert!(matches!(
                state.update(Event::Dialog(DialogAction::Save)),
                Outcome::None
            ));
            let before = format!("{state:?}");
            for (event, open) in [
                (HelpEvent::Toggle, true),
                (HelpEvent::Toggle, false),
                (HelpEvent::Open, true),
                (HelpEvent::Open, true),
                (HelpEvent::Dismiss, false),
            ] {
                assert!(matches!(state.update(Event::Help(event)), Outcome::None));
                assert_eq!(state.help_open, open);
                let mut closed = state.clone();
                closed.help_open = false;
                assert_eq!(format!("{closed:?}"), before);
            }
        }
    }

    #[test]
    fn save_validates_untouched_fields_and_keeps_corrections() {
        let mut state = State::new_draft(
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
        let Outcome::Save(definition) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid currency settings should save: {:?}", state.error);
        };
        assert_eq!(definition.default_value, "1.24");
    }

    #[test]
    fn blur_and_currency_changes_revalidate_the_default() {
        let locale = NumberLocale::new("en-US").unwrap();
        let input = locale
            .format_currency(iso_currency::Currency::EUR, CurrencyFormat::Code, "1.00")
            .unwrap();
        let mut state = State::new_draft(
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
        let mut state = State::new_draft(draft(), Err("locale unavailable".into()));
        state.update(Event::Default("2".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert_eq!(state.error.as_deref(), Some("locale unavailable"));
        assert_eq!(state.draft.default_value, "2");
    }
}
