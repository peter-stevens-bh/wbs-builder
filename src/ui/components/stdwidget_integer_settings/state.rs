//! Owns the Integer settings draft, fields, and events.

use crate::model::{AttributeDefinition, AttributeType, IntegerSettingsDraft};
use crate::ui::components::help_tooltip::DialogHelpState;
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome, HelpEvent};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Minimum(String),
    Maximum(String),
    Default(String),
    Blur(Field),
    Help(HelpEvent),
    Dialog(DialogAction),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Field {
    Minimum,
    Maximum,
    Default,
}

impl Field {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Minimum => 0,
            Self::Maximum => 1,
            Self::Default => 2,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(super) definition: AttributeDefinition,
    pub(super) draft: IntegerSettingsDraft,
    pub(super) error: Option<String>,
    pub(super) touched: [bool; 3],
    pub(super) field_errors: [Option<String>; 3],
    pub(super) help: DialogHelpState,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl State {
    pub(super) const SCOPE: &str = "integer-settings-dialog";

    /// Creates a dialog around an independent integer settings draft.
    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let AttributeType::Integer { min, max } = definition.kind else {
            panic!("Integer editor requires an Integer definition");
        };
        let draft = IntegerSettingsDraft {
            min: min.map(|value| value.to_string()).unwrap_or_default(),
            max: max.map(|value| value.to_string()).unwrap_or_default(),
            default_value: definition.default_value.clone(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(definition: AttributeDefinition, draft: IntegerSettingsDraft) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: [false; 3],
            field_errors: Default::default(),
            help: DialogHelpState::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: IntegerSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }
}
