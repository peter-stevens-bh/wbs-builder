//! Owns the Number settings draft, fields, and events.

use crate::model::{AttributeDefinition, AttributeType, NumberSettingsDraft};
use crate::ui::components::help_tooltip::DialogHelpState;
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome, HelpEvent};
use crate::ui::number_locale::NumberLocale;

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Precision(String),
    Minimum(String),
    Maximum(String),
    Default(String),
    Blur(Field),
    Help(HelpEvent),
    Dialog(DialogAction),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Field {
    Precision,
    Minimum,
    Maximum,
    Default,
}

impl Field {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Precision => 0,
            Self::Minimum => 1,
            Self::Maximum => 2,
            Self::Default => 3,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(super) definition: AttributeDefinition,
    pub(super) draft: NumberSettingsDraft,
    pub(super) locale: Result<NumberLocale, String>,
    pub(super) error: Option<String>,
    pub(super) touched: [bool; 4],
    pub(super) field_errors: [Option<String>; 4],
    pub(super) help: DialogHelpState,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl State {
    pub(super) const SCOPE: &str = "number-settings-dialog";

    /// Creates a dialog around localized, independently editable settings.
    pub(crate) fn new(
        definition: AttributeDefinition,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        let AttributeType::Number {
            precision,
            min,
            max,
        } = &definition.kind
        else {
            panic!("Number editor requires a Number definition");
        };
        let format = |value: &rust_decimal::Decimal| {
            locale
                .as_ref()
                .ok()
                .and_then(|locale| locale.format(&value.to_string()).ok())
                .unwrap_or_else(|| value.to_string())
        };
        let draft = NumberSettingsDraft {
            precision: precision.to_string(),
            min: min.as_ref().map(format).unwrap_or_default(),
            max: max.as_ref().map(format).unwrap_or_default(),
            default_value: locale
                .as_ref()
                .ok()
                .and_then(|locale| locale.format(&definition.default_value).ok())
                .unwrap_or_else(|| definition.default_value.clone()),
        };
        Self::from_definition(definition, draft, locale)
    }

    fn from_definition(
        definition: AttributeDefinition,
        draft: NumberSettingsDraft,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        Self {
            definition,
            draft,
            locale,
            error: None,
            touched: [false; 4],
            field_errors: Default::default(),
            help: DialogHelpState::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(
        draft: NumberSettingsDraft,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft, locale)
    }

    #[cfg(test)]
    pub(in crate::ui::components) fn field_error(&self, field: Field) -> Option<&str> {
        self.field_errors[field.index()].as_deref()
    }
}
