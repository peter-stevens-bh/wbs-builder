//! Owns the Text settings draft, fields, and events.

use crate::model::{AttributeDefinition, AttributeType, TextSettingsDraft};
use crate::ui::components::help_tooltip::{DialogHelpState, HelpEvent};
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome};

/// Local messages emitted by the Text settings view.
#[derive(Debug, Clone)]
pub(crate) enum Event {
    Minimum(String),
    Maximum(String),
    Blur(Field),
    Help(HelpEvent),
    Dialog(DialogAction),
}

/// Editable Text fields used for error-indexing and focus recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Minimum,
    Maximum,
}

impl Field {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Minimum => 0,
            Self::Maximum => 1,
        }
    }
}

/// Owned child-dialog state for one Text definition.
#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(super) definition: AttributeDefinition,
    pub(super) draft: TextSettingsDraft,
    pub(super) error: Option<String>,
    pub(super) touched: [bool; 2],
    pub(super) field_errors: [Option<String>; 2],
    pub(super) help: DialogHelpState,
}

/// Terminal or continuing result of handling a Text settings event.
///
/// Save contains the complete updated definition. Cancel contains no value.
pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl State {
    pub(super) const SCOPE: &str = "text-settings-dialog";

    /// Creates an isolated draft from a complete Text definition.
    ///
    /// The definition is cloned and is not mutated before a successful Save.
    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let AttributeType::Text {
            min_length,
            max_length,
        } = definition.kind
        else {
            panic!("Text editor requires a Text definition");
        };
        let draft = TextSettingsDraft {
            min: min_length
                .map(|value| value.to_string())
                .unwrap_or_default(),
            max: max_length
                .map(|value| value.to_string())
                .unwrap_or_default(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(definition: AttributeDefinition, draft: TextSettingsDraft) -> Self {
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
    pub(super) fn new_draft(draft: TextSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }
}
