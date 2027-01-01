//! Owns the Boolean settings draft and events.

use crate::model::{AttributeDefinition, BooleanSettingsDraft};
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Default(String),
    Blur,
    Dialog(DialogAction),
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(super) definition: AttributeDefinition,
    pub(super) draft: BooleanSettingsDraft,
    pub(super) error: Option<String>,
    pub(super) touched: bool,
    pub(super) field_error: Option<String>,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl State {
    pub(super) const SCOPE: &str = "boolean-settings-dialog";

    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let draft = BooleanSettingsDraft {
            default_value: definition.default_value.clone(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(definition: AttributeDefinition, draft: BooleanSettingsDraft) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: false,
            field_error: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: BooleanSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }
}
