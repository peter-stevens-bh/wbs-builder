//! Owns the Choice settings draft, fields, and events.

use crate::model::{AttributeDefinition, AttributeType, ChoiceSettingsDraft};
use crate::ui::components::help_tooltip::{DialogHelpState, HelpEvent};
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Opened,
    Choices(String),
    Default(String),
    Blur(Field),
    Help(HelpEvent),
    Dialog(DialogAction),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Field {
    Choices,
    Default,
}

impl Field {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Choices => 0,
            Self::Default => 1,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(super) definition: AttributeDefinition,
    pub(super) draft: ChoiceSettingsDraft,
    pub(super) error: Option<String>,
    pub(super) touched: [bool; 2],
    pub(super) field_errors: [Option<String>; 2],
    pub(super) help: DialogHelpState,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl State {
    pub(super) const SCOPE: &str = "choice-settings-dialog";

    /// Creates a dialog around an independent single-choice settings draft.
    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let AttributeType::Choice { choices } = &definition.kind else {
            panic!("Choice editor requires a Choice definition");
        };
        let draft = ChoiceSettingsDraft {
            choices: choices.join(", "),
            default_value: definition.default_value.clone(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(definition: AttributeDefinition, draft: ChoiceSettingsDraft) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: [false; 2],
            field_errors: Default::default(),
            help: DialogHelpState::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: ChoiceSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }
}
