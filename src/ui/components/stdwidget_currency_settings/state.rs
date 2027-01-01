//! Owns the Currency settings draft, fields, and events.

use crate::model::{AttributeDefinition, AttributeType, CurrencyFormat};
use crate::ui::components::help_tooltip::DialogHelpState;
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome, HelpEvent};
use crate::ui::number_locale::NumberLocale;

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
    pub(super) fn index(self) -> usize {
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
    pub(super) definition: AttributeDefinition,
    pub(super) draft: Draft,
    pub(super) locale: Result<NumberLocale, String>,
    pub(super) error: Option<String>,
    pub(super) touched: [bool; 2],
    pub(super) field_errors: [Option<String>; 2],
    pub(super) help: DialogHelpState,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl State {
    pub(super) const SCOPE: &str = "currency-settings-dialog";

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
            help: DialogHelpState::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: Draft, locale: Result<NumberLocale, String>) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft, locale)
    }
}
