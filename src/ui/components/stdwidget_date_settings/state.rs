//! Owns the Date settings draft, fields, and events.

use crate::model::{
    AttributeDefinition, AttributeType, DateFormat, DatePresentation, DateSettingsDraft,
};
use crate::ui::components::help_tooltip::{DialogHelpState, HelpEvent};
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Format(DateFormat),
    Pattern(String),
    Minimum(String),
    Maximum(String),
    Default(String),
    Blur(Field),
    Help(HelpEvent),
    Dialog(DialogAction),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Format,
    Pattern,
    Minimum,
    Maximum,
    Default,
}

impl Field {
    pub(super) fn index(self) -> usize {
        match self {
            Field::Format => 0,
            Field::Pattern => 1,
            Field::Minimum => 2,
            Field::Maximum => 3,
            Field::Default => 4,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(super) definition: AttributeDefinition,
    pub(super) draft: DateSettingsDraft,
    pub(super) error: Option<String>,
    pub(super) touched: [bool; 5],
    pub(super) field_errors: [Option<String>; 5],
    pub(super) help: DialogHelpState,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl State {
    pub(super) const SCOPE: &str = "date-settings-dialog";

    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let AttributeType::Date {
            presentation,
            min,
            max,
        } = &definition.kind
        else {
            panic!("Date editor requires a Date definition");
        };
        let (format, custom_pattern) = match presentation {
            DatePresentation::Short => (DateFormat::Short, String::new()),
            DatePresentation::Medium => (DateFormat::Medium, String::new()),
            DatePresentation::Long => (DateFormat::Long, String::new()),
            DatePresentation::Custom(pattern) => (DateFormat::Custom, pattern.clone()),
        };
        let draft = DateSettingsDraft {
            format,
            custom_pattern,
            min: min.clone().unwrap_or_default(),
            max: max.clone().unwrap_or_default(),
            default_value: definition.default_value.clone(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(definition: AttributeDefinition, draft: DateSettingsDraft) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: [false; 5],
            field_errors: [None, None, None, None, None],
            help: DialogHelpState::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: DateSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }
}
