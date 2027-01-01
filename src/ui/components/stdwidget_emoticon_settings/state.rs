//! Owns the Emoticon settings draft and local events.

use crate::model::{AttributeDefinition, AttributeType, EmoticonOption, EmoticonOptionId};
use crate::ui::components::stdwidget_dialog::DialogAction;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Picker {
    Icon(EmoticonOptionId),
    Default,
}

#[derive(Debug, Clone)]
pub(super) struct Row {
    pub(super) option: EmoticonOption,
    pub(super) touched: bool,
    pub(super) error: Option<String>,
    pub(super) removal_error: Option<String>,
}

/// Local events for the independently staged Emoticon settings draft.
#[derive(Debug, Clone)]
pub(crate) enum Event {
    Add,
    Remove(EmoticonOptionId),
    Icon(EmoticonOptionId, String),
    Description(EmoticonOptionId, String),
    Default(Option<EmoticonOptionId>),
    Blur(EmoticonOptionId),
    Toggle(Picker),
    PickerMove(bool),
    PickerConfirm,
    PickerCancel,
    PickerTab(bool),
    Dialog(DialogAction),
}

/// Owns a cloned complete definition and incomplete row drafts.
///
/// Apply returns the complete validated definition to the parent for staging;
/// Cancel returns no definition and never mutates the project.
#[derive(Debug, Clone)]
pub(crate) struct State {
    pub(super) definition: AttributeDefinition,
    pub(super) rows: Vec<Row>,
    pub(super) default: Option<EmoticonOptionId>,
    pub(super) used: HashSet<EmoticonOptionId>,
    pub(super) error: Option<String>,
    pub(super) picker: Option<(Picker, usize)>,
}

impl State {
    pub(crate) fn new(definition: AttributeDefinition, used: HashSet<EmoticonOptionId>) -> Self {
        let AttributeType::Emoticon { options } = &definition.kind else {
            panic!("Emoticon settings require an Emoticon definition");
        };
        Self {
            rows: options
                .iter()
                .cloned()
                .map(|option| Row {
                    option,
                    touched: false,
                    error: None,
                    removal_error: None,
                })
                .collect(),
            default: definition.default_value.parse().ok(),
            definition,
            used,
            error: None,
            picker: None,
        }
    }
}
