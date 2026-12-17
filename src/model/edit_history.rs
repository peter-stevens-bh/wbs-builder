//! Records committed cell edits and applies undo across hierarchy changes.

use super::{
    AttributeDefinitions, AttributeId, AttributeValidationError, HierarchyCode,
    WorkBreakdownStructure,
};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone)]
pub struct CellEdit {
    pub code: HierarchyCode,
    pub attribute_id: AttributeId,
    pub before: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoError {
    Changed { code: HierarchyCode, name: String },
    Invalid(AttributeValidationError),
}

impl fmt::Display for UndoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Changed { code, name } => write!(
                formatter,
                "Cannot undo: attribute '{name}' for work package '{code}' has changed."
            ),
            Self::Invalid(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for UndoError {}

#[derive(Debug, Default)]
pub struct EditHistory {
    entries: Vec<Vec<CellEdit>>,
}

impl EditHistory {
    /// Records a nonempty group of cell edits as one undo step.
    pub fn record(&mut self, changes: Vec<CellEdit>) {
        if !changes.is_empty() {
            self.entries.push(changes);
        }
    }

    /// Reports whether a committed edit group is available to undo.
    pub fn can_undo(&self) -> bool {
        !self.entries.is_empty()
    }

    /// Discards all committed undo entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Drops or updates history entries that no longer fit the current definitions.
    pub fn retain_definitions(&mut self, definitions: &AttributeDefinitions) {
        for changes in &mut self.entries {
            changes.retain_mut(|edit| {
                let Some(definition) = definitions
                    .as_slice()
                    .iter()
                    .find(|definition| definition.id == edit.attribute_id)
                else {
                    return false;
                };
                let (Ok(before), Ok(after)) = (
                    definition.normalize_value(&edit.before),
                    definition.normalize_value(&edit.after),
                ) else {
                    return false;
                };
                edit.before = before;
                edit.after = after;
                edit.before != edit.after
            });
        }
        self.entries.retain(|changes| !changes.is_empty());
    }

    /// Apply one lookup per pre-insertion code; mapped values may themselves be keys.
    pub fn remap_codes(&mut self, mapping: &HashMap<HierarchyCode, HierarchyCode>) {
        for edit in self.entries.iter_mut().flatten() {
            if let Some(code) = mapping.get(&edit.code) {
                edit.code = code.clone();
            }
        }
    }

    /// Undo one committed edit atomically, retaining history if validation fails.
    pub fn undo(&mut self, wbs: &mut WorkBreakdownStructure) -> Result<bool, UndoError> {
        let Some(changes) = self.entries.last() else {
            return Ok(false);
        };
        let mut candidate = wbs.clone();
        for edit in changes {
            undo_cell(&mut candidate, edit)?;
        }
        *wbs = candidate;
        self.entries.pop();
        Ok(true)
    }
}

fn undo_cell(wbs: &mut WorkBreakdownStructure, edit: &CellEdit) -> Result<(), UndoError> {
    let name = &wbs
        .definitions()
        .as_slice()
        .iter()
        .find(|definition| definition.id == edit.attribute_id)
        .ok_or(UndoError::Invalid(AttributeValidationError::UnknownId(
            edit.attribute_id,
        )))?
        .name;
    if wbs.attribute_by_id(&edit.code, edit.attribute_id) != Some(edit.after.as_str()) {
        return Err(UndoError::Changed {
            code: edit.code.clone(),
            name: name.clone(),
        });
    }
    wbs.set_attribute_by_id(&edit.code, edit.attribute_id, edit.before.clone())
        .map_err(UndoError::Invalid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::WorkPackageSeed;
    use tree_struct::NodeBuilder;

    #[test]
    fn undo_tracks_original_nodes_through_overlapping_code_remaps() {
        let code = |value| HierarchyCode::parse(value).unwrap();
        let package = |value| WorkPackageSeed::new(code(value), vec![value.to_owned()]);
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(NodeBuilder::new(package("1.1")))
                .child(NodeBuilder::new(package("1.2")))
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut history = EditHistory::default();
        let attribute_id = wbs.definitions().as_slice()[0].id;
        let first_id = wbs.node(&code("1.1")).unwrap().content.id();
        let second_id = wbs.node(&code("1.2")).unwrap().content.id();
        for old in ["1.1", "1.2"] {
            wbs.set_attribute(&code(old), "Name", format!("{old} edited"))
                .unwrap();
            history.record(vec![CellEdit {
                code: code(old),
                attribute_id,
                before: old.into(),
                after: format!("{old} edited"),
            }]);
        }
        let result = wbs.insert_first_child(&code("1")).unwrap();
        history.remap_codes(&result.changed_codes);
        assert_eq!(history.undo(&mut wbs), Ok(true));
        assert_eq!(wbs.node(&code("1.3")).unwrap().content.id(), second_id);
        assert_eq!(wbs.attribute(&code("1.3"), "Name"), Some("1.2"));
        assert_eq!(history.undo(&mut wbs), Ok(true));
        assert_eq!(wbs.node(&code("1.2")).unwrap().content.id(), first_id);
        assert_eq!(wbs.attribute(&code("1.2"), "Name"), Some("1.1"));
        assert_eq!(wbs.attribute(&code("1.1"), "Name"), Some(""));
        assert_eq!(history.undo(&mut wbs), Ok(false));
    }
}
