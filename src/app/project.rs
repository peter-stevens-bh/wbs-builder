//! Owns project data and atomic edits, insertion, import, and committed undo.

use crate::model::{
    AttributeDefinitions, AttributeId, CellEdit, EditHistory, HierarchyCode, ReparentResult,
    SiblingPosition, WorkBreakdownStructure, WorkPackageId, WorkPackageSeed,
};
use tree_struct::NodeBuilder;
use wbs_builder_core::persistence::ProjectCandidate;

pub(super) enum Edit {
    Single {
        code: HierarchyCode,
        name: String,
        value: String,
    },
    Package {
        code: HierarchyCode,
        values: Vec<String>,
    },
}

/// Selects the structural relationship created by a row insertion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RowInsertion {
    NewParent,
    AddFirstChild,
    AddLastChild,
    SiblingBefore,
    SiblingAfter,
}

#[derive(Default)]
pub(crate) struct ProjectState {
    pub(crate) wbs: Option<WorkBreakdownStructure>,
    pub(crate) definitions: AttributeDefinitions,
    pub(crate) undo_history: EditHistory,
}

impl ProjectState {
    /// Creates a fresh unnamed project with one hierarchy-1 root package.
    pub(crate) fn new_untitled() -> Self {
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(
                HierarchyCode::parse("1").expect("hierarchy 1 is valid"),
                Vec::new(),
            ))
            .build(),
            Vec::new(),
        )
        .expect("an empty root package is a valid work breakdown");
        let definitions = wbs.definitions().clone();
        Self {
            wbs: Some(wbs),
            definitions,
            undo_history: EditHistory::default(),
        }
    }

    /// Reports whether the project contains work packages or attribute definitions.
    pub(crate) fn has_content(&self) -> bool {
        self.wbs.is_some() || !self.definitions.as_slice().is_empty()
    }

    /// Captures complete committed project state without changing it.
    pub(crate) fn native_document(&self) -> wbs_builder_core::persistence::NativeDocument {
        wbs_builder_core::persistence::NativeDocument::snapshot(
            &self.definitions,
            self.wbs.as_ref(),
        )
    }

    /// Atomically installs a validated native candidate and clears committed undo.
    pub(crate) fn replace_native(&mut self, candidate: ProjectCandidate) {
        let (definitions, wbs) = candidate.into_parts();
        *self = Self {
            wbs,
            definitions,
            undo_history: EditHistory::default(),
        };
    }
}

/// Defines project-level transactions and committed undo operations.
pub(super) trait Project {
    /// Applies definitions and explicit removals without changing the project on failure.
    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String>;

    /// Reconciles and installs an imported work breakdown, clearing committed undo.
    fn import(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String>;
    /// Validates and commits an edit as one undoable operation.
    fn save_edit(&mut self, edit: &Edit) -> Result<(), String>;
    /// Atomically commits any pending edit and inserts the requested row relationship.
    fn insert_row(
        &mut self,
        code: &HierarchyCode,
        insertion: RowInsertion,
        pending: Option<&Edit>,
    ) -> Result<HierarchyCode, String>;
    /// Atomically commits any pending edit and moves a package subtree.
    fn reparent(
        &mut self,
        source: WorkPackageId,
        target: WorkPackageId,
        pending: Option<&Edit>,
    ) -> Result<ReparentResult, String>;
    fn reorder_sibling(
        &mut self,
        source: WorkPackageId,
        target: WorkPackageId,
        position: SiblingPosition,
        pending: Option<&Edit>,
    ) -> Result<ReparentResult, String>;
    fn promote(
        &mut self,
        source: WorkPackageId,
        pending: Option<&Edit>,
    ) -> Result<ReparentResult, String>;
    fn demote(
        &mut self,
        source: WorkPackageId,
        pending: Option<&Edit>,
    ) -> Result<ReparentResult, String>;
    /// Reports whether a committed edit can be undone.
    fn can_undo(&self) -> bool;
    /// Undoes the latest committed edit, returning whether one was available.
    fn undo(&mut self) -> Result<bool, String>;
}

impl Project for ProjectState {
    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String> {
        self.definitions
            .validate_hyperlink_conversions(&definitions)?;
        if let Some(mut wbs) = self.wbs.clone() {
            wbs.apply_definitions_with_removals(definitions.clone(), removed)
                .map_err(|error| error.to_string())?;
            self.undo_history.retain_definitions(&definitions);
            self.wbs = Some(wbs);
        }

        self.definitions = definitions;
        Ok(())
    }

    fn import(&mut self, mut wbs: WorkBreakdownStructure) -> Result<(), String> {
        let mut definitions = self.definitions.clone();
        definitions
            .reconcile_workbook(&wbs.attribute_names())
            .map_err(|error| error.to_string())?;
        wbs.reconcile_definitions(definitions.clone())
            .map_err(|error| error.to_string())?;
        self.undo_history.clear();
        self.definitions = definitions;
        self.wbs = Some(wbs);
        Ok(())
    }

    fn save_edit(&mut self, edit: &Edit) -> Result<(), String> {
        let wbs = self
            .wbs
            .as_mut()
            .ok_or("The work breakdown is no longer available.")?;
        let changes = apply_edit(wbs, edit)?;
        self.undo_history.record(changes);
        Ok(())
    }

    fn insert_row(
        &mut self,
        code: &HierarchyCode,
        insertion: RowInsertion,
        pending: Option<&Edit>,
    ) -> Result<HierarchyCode, String> {
        let mut candidate = self
            .wbs
            .clone()
            .ok_or("The work breakdown is no longer available.")?;
        let changes = match pending {
            Some(edit) => apply_edit(&mut candidate, edit)?,
            None => Vec::new(),
        };
        let insertion = match insertion {
            RowInsertion::NewParent => candidate.insert_parent(code),
            RowInsertion::AddFirstChild => candidate.insert_first_child(code),
            RowInsertion::AddLastChild => {
                let last_child = candidate.children(code).and_then(|children| {
                    children
                        .last()
                        .map(|child| child.content.hierarchy_code.clone())
                });
                match last_child {
                    Some(last_child) => {
                        candidate.insert_sibling(&last_child, SiblingPosition::After)
                    }
                    None => candidate.insert_first_child(code),
                }
            }
            RowInsertion::SiblingBefore => candidate.insert_sibling(code, SiblingPosition::Before),
            RowInsertion::SiblingAfter => candidate.insert_sibling(code, SiblingPosition::After),
        }
        .map_err(|error| error.to_string())?;
        self.wbs = Some(candidate);
        self.undo_history.record(changes);
        self.undo_history.remap_codes(&insertion.changed_codes);
        Ok(insertion.inserted_code)
    }

    fn reparent(
        &mut self,
        source: WorkPackageId,
        target: WorkPackageId,
        pending: Option<&Edit>,
    ) -> Result<ReparentResult, String> {
        let mut candidate = self
            .wbs
            .clone()
            .ok_or("The work breakdown is no longer available.")?;
        let changes = match pending {
            Some(edit) => apply_edit(&mut candidate, edit)?,
            None => Vec::new(),
        };
        let result = candidate
            .reparent(source, target)
            .map_err(|error| error.to_string())?;
        self.wbs = Some(candidate);
        self.undo_history.record(changes);
        self.undo_history.remap_codes(&result.changed_codes);
        Ok(result)
    }

    fn reorder_sibling(
        &mut self,
        source: WorkPackageId,
        target: WorkPackageId,
        position: SiblingPosition,
        pending: Option<&Edit>,
    ) -> Result<ReparentResult, String> {
        let mut candidate = self
            .wbs
            .clone()
            .ok_or("The work breakdown is no longer available.")?;
        let changes = match pending {
            Some(edit) => apply_edit(&mut candidate, edit)?,
            None => Vec::new(),
        };
        let result = candidate
            .reorder_sibling(source, target, position)
            .map_err(|error| error.to_string())?;
        self.wbs = Some(candidate);
        self.undo_history.record(changes);
        self.undo_history.remap_codes(&result.changed_codes);
        Ok(result)
    }

    fn promote(
        &mut self,
        source: WorkPackageId,
        pending: Option<&Edit>,
    ) -> Result<ReparentResult, String> {
        let mut candidate = self
            .wbs
            .clone()
            .ok_or("The work breakdown is no longer available.")?;
        let changes = match pending {
            Some(edit) => apply_edit(&mut candidate, edit)?,
            None => Vec::new(),
        };
        let result = candidate
            .promote(source)
            .map_err(|error| error.to_string())?;
        self.wbs = Some(candidate);
        self.undo_history.record(changes);
        self.undo_history.remap_codes(&result.changed_codes);
        Ok(result)
    }

    fn demote(
        &mut self,
        source: WorkPackageId,
        pending: Option<&Edit>,
    ) -> Result<ReparentResult, String> {
        let mut candidate = self
            .wbs
            .clone()
            .ok_or("The work breakdown is no longer available.")?;
        let changes = match pending {
            Some(edit) => apply_edit(&mut candidate, edit)?,
            None => Vec::new(),
        };
        let result = candidate
            .demote(source)
            .map_err(|error| error.to_string())?;
        self.wbs = Some(candidate);
        self.undo_history.record(changes);
        self.undo_history.remap_codes(&result.changed_codes);
        Ok(result)
    }

    fn can_undo(&self) -> bool {
        self.undo_history.can_undo()
    }

    fn undo(&mut self) -> Result<bool, String> {
        if !self.undo_history.can_undo() {
            return Ok(false);
        }
        let wbs = self
            .wbs
            .as_mut()
            .ok_or("The work breakdown is no longer available.")?;
        self.undo_history
            .undo(wbs)
            .map_err(|error| error.to_string())?;
        Ok(true)
    }
}

fn apply_edit(wbs: &mut WorkBreakdownStructure, edit: &Edit) -> Result<Vec<CellEdit>, String> {
    let mut changes = edit_changes(edit, wbs);
    match edit {
        Edit::Single { code, name, value } => wbs.set_attribute(code, name, value.clone()),
        Edit::Package { code, values } => wbs.set_attributes(code, values.clone()),
    }
    .map_err(|error| error.to_string())?;
    for edit in &mut changes {
        edit.after = wbs
            .attribute_by_id(&edit.code, edit.attribute_id)
            .expect("successfully saved attribute exists")
            .to_owned();
    }
    changes.retain(|edit| edit.before != edit.after);
    Ok(changes)
}

fn edit_changes(edit: &Edit, wbs: &WorkBreakdownStructure) -> Vec<CellEdit> {
    let (code, values) = match edit {
        Edit::Single { code, name, value } => {
            return wbs
                .definitions()
                .as_slice()
                .iter()
                .find(|definition| definition.name == *name)
                .and_then(|definition| {
                    wbs.attribute_by_id(code, definition.id)
                        .filter(|old| *old != value.as_str())
                        .map(|old| {
                            vec![CellEdit {
                                code: code.clone(),
                                attribute_id: definition.id,
                                before: old.to_owned(),
                                after: value.clone(),
                            }]
                        })
                })
                .unwrap_or_default();
        }
        Edit::Package { code, values } => (code, values),
    };
    wbs.definitions()
        .as_slice()
        .iter()
        .zip(values)
        .filter_map(|(definition, after)| {
            wbs.attribute_by_id(code, definition.id)
                .filter(|before| *before != after)
                .map(|before| CellEdit {
                    code: code.clone(),
                    attribute_id: definition.id,
                    before: before.to_owned(),
                    after: after.clone(),
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AttributeDefinition, AttributeType, HierarchyCode, WorkPackageSeed};
    use tree_struct::NodeBuilder;
    use wbs_builder_core::persistence::{
        AttributeDefinitionDocument, AttributeKindDocument, CURRENT_SCHEMA_VERSION, NativeDocument,
        WorkPackageDocument,
    };

    fn insertion_project() -> ProjectState {
        let package = |code: &str, value: &str| {
            WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Root"))
                .child(NodeBuilder::new(package("1.1", "First")))
                .child(
                    NodeBuilder::new(package("1.2", "Second"))
                        .child(NodeBuilder::new(package("1.2.1", "Detail"))),
                )
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut project = ProjectState::default();
        project.import(wbs).unwrap();
        project
    }

    fn project_package_id(project: &ProjectState, value: &str) -> crate::model::WorkPackageId {
        project
            .wbs
            .as_ref()
            .unwrap()
            .node(&HierarchyCode::parse(value).unwrap())
            .unwrap()
            .content
            .id()
    }

    #[test]
    fn reparent_compacts_both_lists_and_remaps_prior_cell_undo_to_final_codes() {
        // The target itself shifts when the earlier source is removed, and its
        // existing children have gaps that must be compacted.
        let package = |code: &str, value: &str| {
            WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Root"))
                .child(
                    NodeBuilder::new(package("1.1", "Source"))
                        .child(NodeBuilder::new(package("1.1.1", "Moved detail"))),
                )
                .child(
                    NodeBuilder::new(package("1.2", "Target"))
                        .child(NodeBuilder::new(package("1.2.2", "Existing")))
                        .child(NodeBuilder::new(package("1.2.4", "Other"))),
                )
                .child(
                    NodeBuilder::new(package("1.3", "Tail"))
                        .child(NodeBuilder::new(package("1.3.1", "Tail detail"))),
                )
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut project = ProjectState::default();
        project.import(wbs).unwrap();
        let source = project_package_id(&project, "1.1");
        let target = project_package_id(&project, "1.2");
        for code in ["1.1.1", "1.2.2", "1.3.1"] {
            project
                .save_edit(&Edit::Single {
                    code: HierarchyCode::parse(code).unwrap(),
                    name: "Name".into(),
                    value: format!("Edited {code}"),
                })
                .unwrap();
        }

        let result = project.reparent(source, target, None).unwrap();

        assert_eq!(result.moved_code, HierarchyCode::parse("1.1.3").unwrap());
        for (old, new) in [
            ("1.1", "1.1.3"),
            ("1.1.1", "1.1.3.1"),
            ("1.2", "1.1"),
            ("1.2.2", "1.1.1"),
            ("1.2.4", "1.1.2"),
            ("1.3", "1.2"),
            ("1.3.1", "1.2.1"),
        ] {
            assert_eq!(
                result
                    .changed_codes
                    .get(&HierarchyCode::parse(old).unwrap()),
                Some(&HierarchyCode::parse(new).unwrap()),
                "mapping for {old}"
            );
        }
        for (code, original) in [
            ("1.2.1", "Tail detail"),
            ("1.1.1", "Existing"),
            ("1.1.3.1", "Moved detail"),
        ] {
            assert!(project.undo().unwrap());
            assert_eq!(
                project
                    .wbs
                    .as_ref()
                    .unwrap()
                    .attribute(&HierarchyCode::parse(code).unwrap(), "Name"),
                Some(original)
            );
        }
        assert!(!project.can_undo());
        assert_eq!(project_package_id(&project, "1.1.3"), source);
        assert_eq!(project_package_id(&project, "1.1"), target);
    }

    #[test]
    fn demote_compacts_gapped_siblings_and_remaps_prior_cell_undo() {
        // The destination parent shifts as its sibling is demoted beneath it.
        let package = |code: &str, value: &str| {
            WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Root"))
                .child(
                    NodeBuilder::new(package("1.2", "Parent"))
                        .child(NodeBuilder::new(package("1.2.2", "Existing"))),
                )
                .child(NodeBuilder::new(package("1.4", "Source")))
                .child(NodeBuilder::new(package("1.5", "Tail")))
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut project = ProjectState::default();
        project.import(wbs).unwrap();
        let source = project_package_id(&project, "1.4");
        for code in ["1.2.2", "1.5"] {
            project
                .save_edit(&Edit::Single {
                    code: HierarchyCode::parse(code).unwrap(),
                    name: "Name".into(),
                    value: format!("Edited {code}"),
                })
                .unwrap();
        }

        let result = project.demote(source, None).unwrap();

        assert_eq!(result.moved_code, HierarchyCode::parse("1.1.2").unwrap());
        for (old, new) in [
            ("1.2", "1.1"),
            ("1.2.2", "1.1.1"),
            ("1.4", "1.1.2"),
            ("1.5", "1.2"),
        ] {
            assert_eq!(
                result
                    .changed_codes
                    .get(&HierarchyCode::parse(old).unwrap()),
                Some(&HierarchyCode::parse(new).unwrap()),
                "mapping for {old}"
            );
        }
        for (code, original) in [("1.2", "Tail"), ("1.1.1", "Existing")] {
            assert!(project.undo().unwrap());
            assert_eq!(
                project
                    .wbs
                    .as_ref()
                    .unwrap()
                    .attribute(&HierarchyCode::parse(code).unwrap(), "Name"),
                Some(original)
            );
        }
        assert!(!project.can_undo());
        assert_eq!(project_package_id(&project, "1.1.2"), source);
    }

    #[test]
    fn promote_maps_rebased_remaining_child_directly_to_its_final_code() {
        // The remaining child is renumbered once within its parent, then
        // rebased again when the parent's own sibling list is compacted.
        let package = |code: &str, value: &str| {
            WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Root"))
                .child(
                    NodeBuilder::new(package("1.2", "Parent"))
                        .child(NodeBuilder::new(package("1.2.2", "Source")))
                        .child(NodeBuilder::new(package("1.2.4", "Remaining"))),
                )
                .child(NodeBuilder::new(package("1.4", "Tail")))
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut project = ProjectState::default();
        project.import(wbs).unwrap();
        let source = project_package_id(&project, "1.2.2");
        project
            .save_edit(&Edit::Single {
                code: HierarchyCode::parse("1.2.4").unwrap(),
                name: "Name".into(),
                value: "Edited".into(),
            })
            .unwrap();

        let result = project.promote(source, None).unwrap();

        assert_eq!(result.moved_code, HierarchyCode::parse("1.2").unwrap());
        assert_eq!(
            result
                .changed_codes
                .get(&HierarchyCode::parse("1.2.4").unwrap()),
            Some(&HierarchyCode::parse("1.1.1").unwrap())
        );
        assert!(project.undo().unwrap());
        assert_eq!(
            project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&HierarchyCode::parse("1.1.1").unwrap(), "Name"),
            Some("Remaining")
        );
        assert_eq!(project_package_id(&project, "1.2"), source);
        assert!(!project.can_undo());
    }

    #[test]
    fn reparent_commits_pending_edit_only_and_preserves_the_structure_after_undo() {
        let mut project = insertion_project();
        let source = project_package_id(&project, "1.1");
        let target = project_package_id(&project, "1.2");

        let result = project
            .reparent(
                source,
                target,
                Some(&Edit::Single {
                    code: HierarchyCode::parse("1.1").unwrap(),
                    name: "Name".into(),
                    value: "Updated".into(),
                }),
            )
            .unwrap();

        assert_eq!(result.moved_code, HierarchyCode::parse("1.1.2").unwrap());
        assert_eq!(
            project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&result.moved_code, "Name"),
            Some("Updated")
        );
        assert!(project.can_undo());
        assert!(project.undo().unwrap());
        assert_eq!(
            project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&result.moved_code, "Name"),
            Some("First")
        );
        assert!(
            project
                .wbs
                .as_ref()
                .unwrap()
                .node(&result.moved_code)
                .is_some()
        );
        assert!(!project.can_undo());
    }

    #[test]
    fn reparent_remaps_prior_cell_undo_without_recording_structural_move() {
        let mut project = insertion_project();
        let old_source = HierarchyCode::parse("1.2").unwrap();
        project
            .save_edit(&Edit::Single {
                code: old_source.clone(),
                name: "Name".into(),
                value: "Updated".into(),
            })
            .unwrap();
        let source = project_package_id(&project, "1.2");
        let target = project_package_id(&project, "1.1");

        let result = project.reparent(source, target, None).unwrap();

        assert_eq!(
            result.changed_codes.get(&old_source),
            Some(&HierarchyCode::parse("1.1.1").unwrap())
        );
        assert!(project.can_undo());
        assert!(project.undo().unwrap());
        let moved = HierarchyCode::parse("1.1.1").unwrap();
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&moved, "Name"),
            Some("Second")
        );
        assert!(
            project
                .wbs
                .as_ref()
                .unwrap()
                .node(&HierarchyCode::parse("1.1.1.1").unwrap())
                .is_some()
        );
        assert!(!project.can_undo());
    }

    #[test]
    fn reparent_without_pending_edit_has_no_undo_entry() {
        let mut project = insertion_project();
        let source = project_package_id(&project, "1.2");
        let target = project_package_id(&project, "1.1");

        project.reparent(source, target, None).unwrap();

        assert!(!project.can_undo());
    }

    #[test]
    fn reparent_rolls_back_invalid_pending_edit_without_changing_history() {
        let mut project = insertion_project();
        project
            .save_edit(&Edit::Single {
                code: HierarchyCode::parse("1").unwrap(),
                name: "Name".into(),
                value: "Edited root".into(),
            })
            .unwrap();
        let before = project.wbs.clone();
        let source = project_package_id(&project, "1.1");
        let target = project_package_id(&project, "1.2");

        let error = project
            .reparent(
                source,
                target,
                Some(&Edit::Single {
                    code: HierarchyCode::parse("1.1").unwrap(),
                    name: "Missing".into(),
                    value: "invalid".into(),
                }),
            )
            .unwrap_err();

        assert!(error.contains("Missing"));
        assert_eq!(project.wbs, before);
        assert!(project.can_undo());
        assert!(project.undo().unwrap());
        assert_eq!(
            project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&HierarchyCode::parse("1").unwrap(), "Name"),
            Some("Root")
        );
        assert!(!project.can_undo());
    }

    #[test]
    fn reparent_failure_discards_valid_pending_edit_and_preserves_history() {
        let mut project = insertion_project();
        project
            .save_edit(&Edit::Single {
                code: HierarchyCode::parse("1.1").unwrap(),
                name: "Name".into(),
                value: "Prior".into(),
            })
            .unwrap();
        let before = project.wbs.clone();
        let source = project_package_id(&project, "1.2");
        let target = project_package_id(&project, "1.2.1");

        assert!(
            project
                .reparent(
                    source,
                    target,
                    Some(&Edit::Single {
                        code: HierarchyCode::parse("1.2").unwrap(),
                        name: "Name".into(),
                        value: "Pending".into(),
                    }),
                )
                .is_err()
        );

        assert_eq!(project.wbs, before);
        assert!(project.can_undo());
        assert!(project.undo().unwrap());
        assert_eq!(
            project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&HierarchyCode::parse("1.1").unwrap(), "Name"),
            Some("First")
        );
        assert_eq!(
            project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&HierarchyCode::parse("1.2").unwrap(), "Name"),
            Some("Second")
        );
        assert!(!project.can_undo());
    }

    #[test]
    fn row_insertions_are_typed_and_structural_only() {
        let code = HierarchyCode::parse("1.2").unwrap();
        for (insertion, expected) in [
            (RowInsertion::NewParent, "1.2"),
            (RowInsertion::AddFirstChild, "1.2.1"),
            (RowInsertion::AddLastChild, "1.2.2"),
            (RowInsertion::SiblingBefore, "1.2"),
            (RowInsertion::SiblingAfter, "1.3"),
        ] {
            let mut project = insertion_project();
            assert_eq!(
                project.insert_row(&code, insertion, None).unwrap(),
                HierarchyCode::parse(expected).unwrap()
            );
            assert!(!project.can_undo());
            assert_eq!(project.wbs.as_ref().unwrap().iter().count(), 5);
        }
    }

    #[test]
    fn first_child_insertion_still_shifts_existing_child_and_undo() {
        let mut project = insertion_project();
        let parent = HierarchyCode::parse("1.2").unwrap();
        let old_child = HierarchyCode::parse("1.2.1").unwrap();
        let old_id = project_package_id(&project, "1.2.1");
        project
            .save_edit(&Edit::Single {
                code: old_child.clone(),
                name: "Name".into(),
                value: "Changed".into(),
            })
            .unwrap();
        assert_eq!(
            project
                .insert_row(&parent, RowInsertion::AddFirstChild, None)
                .unwrap(),
            old_child
        );
        let moved = HierarchyCode::parse("1.2.2").unwrap();
        assert_eq!(project_package_id(&project, "1.2.2"), old_id);
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&moved, "Name"),
            Some("Changed")
        );
        assert!(project.undo().unwrap());
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&moved, "Name"),
            Some("Detail")
        );
    }

    #[test]
    fn last_child_unknown_parent_reports_error_without_changes() {
        let mut project = insertion_project();
        let before = project.wbs.clone();
        assert!(
            project
                .insert_row(
                    &HierarchyCode::parse("1.9").unwrap(),
                    RowInsertion::AddLastChild,
                    None
                )
                .is_err()
        );
        assert_eq!(project.wbs, before);
    }

    #[test]
    fn insertion_commits_only_pending_cell_edit_and_remaps_undo() {
        let mut project = insertion_project();
        let target = HierarchyCode::parse("1.2").unwrap();
        let inserted = project
            .insert_row(
                &target,
                RowInsertion::SiblingBefore,
                Some(&Edit::Single {
                    code: target.clone(),
                    name: "Name".into(),
                    value: "Updated".into(),
                }),
            )
            .unwrap();

        assert_eq!(inserted, HierarchyCode::parse("1.2").unwrap());
        let moved = HierarchyCode::parse("1.3").unwrap();
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&moved, "Name"),
            Some("Updated")
        );
        assert!(project.can_undo());
        assert!(project.undo().unwrap());
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&moved, "Name"),
            Some("Second")
        );
        assert!(project.wbs.as_ref().unwrap().node(&inserted).is_some());
        assert!(!project.can_undo());
    }

    #[test]
    fn new_untitled_creates_one_generated_root_without_definitions_or_undo() {
        let first = ProjectState::new_untitled();
        let second = ProjectState::new_untitled();
        let first_root = &first.wbs.as_ref().unwrap().root().content;
        let second_root = &second.wbs.as_ref().unwrap().root().content;

        assert_eq!(first.wbs.as_ref().unwrap().iter().count(), 1);
        assert_eq!(
            first_root.hierarchy_code,
            HierarchyCode::parse("1").unwrap()
        );
        assert!(first_root.attributes().is_empty());
        assert_ne!(first_root.id(), second_root.id());
        assert!(first.definitions.as_slice().is_empty());
        assert!(!first.can_undo());
    }

    #[test]
    fn has_content_covers_package_definition_and_empty_projects() {
        let mut project = ProjectState::default();
        assert!(!project.has_content());

        project
            .definitions
            .insert_text(0, "Definition only")
            .unwrap();
        assert!(project.has_content());

        let code = HierarchyCode::parse("1").unwrap();
        let package_only = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code, Vec::new())).build(),
            Vec::new(),
        )
        .unwrap();
        let mut project = ProjectState::default();
        project.wbs = Some(package_only);
        assert!(project.has_content());

        let mut populated = ProjectState::default();
        populated.definitions.insert_text(0, "Name").unwrap();
        populated.wbs = Some(
            WorkBreakdownStructure::new(
                NodeBuilder::new(WorkPackageSeed::new(
                    HierarchyCode::parse("1").unwrap(),
                    vec!["Package".into()],
                ))
                .build(),
                vec!["Name".into()],
            )
            .unwrap(),
        );
        assert!(populated.has_content());
    }

    #[test]
    fn rejected_definition_update_preserves_project() {
        let code = HierarchyCode::parse("1").unwrap();
        let tree = NodeBuilder::new(WorkPackageSeed::new(code, vec!["long".into()])).build();
        let wbs = WorkBreakdownStructure::new(tree, vec!["Name".into()]).unwrap();
        let mut project = ProjectState::default();
        project.import(wbs).unwrap();
        let old_wbs = project.wbs.clone();
        let old_definitions = project.definitions.clone();
        let mut changed = old_definitions.clone();
        changed.set_text_settings(0, None, Some(2)).unwrap();
        assert!(project.apply_definitions(changed, &[]).is_err());
        assert_eq!(project.wbs, old_wbs);
        assert_eq!(project.definitions, old_definitions);
    }

    #[test]
    fn hyperlink_conversion_is_rejected_with_or_without_a_wbs() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Link").unwrap();
        let mut changed = definitions.clone();
        let mut rows = changed.as_slice().to_vec();
        rows[0].change_type(AttributeType::Hyperlink);
        changed.replace_all(rows).unwrap();

        let mut empty = ProjectState {
            definitions: definitions.clone(),
            ..ProjectState::default()
        };
        assert!(empty.apply_definitions(changed.clone(), &[]).is_err());
        assert_eq!(empty.definitions, definitions);

        let code = HierarchyCode::parse("1").unwrap();
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code, vec![String::new()])).build(),
            vec!["Link".into()],
        )
        .unwrap();
        let mut populated = ProjectState::default();
        populated.import(wbs).unwrap();
        let before = populated.wbs.clone();
        let old_definitions = populated.definitions.clone();
        let mut rows = old_definitions.as_slice().to_vec();
        rows[0].change_type(AttributeType::Hyperlink);
        let mut candidate = old_definitions.clone();
        candidate.replace_all(rows).unwrap();
        assert!(populated.apply_definitions(candidate, &[]).is_err());
        assert_eq!(populated.wbs, before);
        assert_eq!(populated.definitions, old_definitions);
    }

    #[test]
    fn new_hyperlinks_are_empty_and_matching_workbook_columns_are_rejected_atomically() {
        let code = HierarchyCode::parse("1").unwrap();
        let mut project = ProjectState::default();
        let initial = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code.clone(), vec!["before".into()])).build(),
            vec!["Name".into()],
        )
        .unwrap();
        project.import(initial).unwrap();
        project
            .save_edit(&Edit::Single {
                code: code.clone(),
                name: "Name".into(),
                value: "after".into(),
            })
            .unwrap();
        let mut link = AttributeDefinition::text("Docs".into());
        link.change_type(AttributeType::Hyperlink);
        let mut second_link = AttributeDefinition::text("Reference".into());
        second_link.change_type(AttributeType::Hyperlink);
        let mut rows = project.definitions.as_slice().to_vec();
        rows.push(link);
        rows.push(second_link);
        let mut candidate = project.definitions.clone();
        candidate.replace_all(rows).unwrap();
        project.apply_definitions(candidate, &[]).unwrap();
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&code, "Docs"),
            Some("")
        );
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&code, "Reference"),
            Some("")
        );
        let link = crate::model::HyperlinkValue::new("Notes".into(), "https://example.com/".into())
            .unwrap()
            .encode();
        project
            .save_edit(&Edit::Single {
                code: code.clone(),
                name: "Docs".into(),
                value: link.clone(),
            })
            .unwrap();
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&code, "Docs"),
            Some(link.as_str())
        );
        let before_conversion = project.wbs.clone();
        let mut rows = project.definitions.as_slice().to_vec();
        rows[1].change_type(AttributeType::text());
        let mut converted = project.definitions.clone();
        converted.replace_all(rows).unwrap();
        let error = project.apply_definitions(converted, &[]).unwrap_err();
        assert!(error.contains("nonempty Hyperlink"), "{error}");
        assert_eq!(project.wbs, before_conversion);
        assert!(project.can_undo());
        assert!(project.undo().unwrap());
        assert_eq!(
            project.wbs.as_ref().unwrap().attribute(&code, "Docs"),
            Some("")
        );

        let before = project.wbs.clone();
        let definitions = project.definitions.clone();
        let incoming = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code, vec![String::new()])).build(),
            vec!["Docs".into()],
        )
        .unwrap();
        let error = project.import(incoming).unwrap_err();
        assert!(
            error.contains("Docs") && error.contains("Hyperlink"),
            "{error}"
        );
        assert_eq!(project.wbs, before);
        assert_eq!(project.definitions, definitions);
        assert!(project.can_undo());
    }

    #[test]
    fn native_replacement_commits_all_supported_states_and_clears_undo() {
        let code = HierarchyCode::parse("1").unwrap();
        let mut project = ProjectState::default();
        project
            .import(
                WorkBreakdownStructure::new(
                    NodeBuilder::new(WorkPackageSeed::new(code.clone(), vec!["old".into()]))
                        .build(),
                    vec!["Name".into()],
                )
                .unwrap(),
            )
            .unwrap();
        project
            .save_edit(&Edit::Single {
                code,
                name: "Name".into(),
                value: "edited".into(),
            })
            .unwrap();
        assert!(project.can_undo());

        let candidate = ProjectCandidate::try_from(native_document(true)).unwrap();
        project.replace_native(candidate);
        let populated = project.wbs.clone().expect("populated replacement");
        assert_eq!(project.definitions, populated.definitions().clone());
        assert_eq!(populated.attribute_names(), ["Complete"]);
        assert!(!project.can_undo());

        project.replace_native(ProjectCandidate::try_from(native_document(false)).unwrap());
        assert!(project.wbs.is_none());
        assert_eq!(project.definitions.as_slice().len(), 1);
        assert!(!project.can_undo());

        project.replace_native(
            ProjectCandidate::try_from(NativeDocument {
                schema_version: CURRENT_SCHEMA_VERSION,
                attribute_definitions: vec![],
                work_packages: vec![],
            })
            .unwrap(),
        );
        assert!(project.wbs.is_none());
        assert!(project.definitions.as_slice().is_empty());
        assert!(!project.can_undo());
    }

    #[test]
    fn project_state_snapshot_uses_the_committed_definitions_and_preorder() {
        let document = native_document(true);
        let mut project = ProjectState::default();
        project.replace_native(ProjectCandidate::try_from(document.clone()).unwrap());

        assert_eq!(project.native_document(), document);
    }

    fn native_document(populated: bool) -> NativeDocument {
        let id = "00000000-0000-4000-8000-000000000001";
        NativeDocument {
            schema_version: CURRENT_SCHEMA_VERSION,
            attribute_definitions: vec![AttributeDefinitionDocument {
                id: id.into(),
                name: "Complete".into(),
                kind: AttributeKindDocument::YesNo {},
                visible: true,
                default_value: "No".into(),
            }],
            work_packages: if populated {
                vec![WorkPackageDocument {
                    id: "00000000-0000-4000-8000-000000000101".into(),
                    hierarchy_code: "1".into(),
                    attributes: vec![wbs_builder_core::persistence::AttributeValueDocument {
                        definition_id: id.into(),
                        value: "Yes".into(),
                    }],
                }]
            } else {
                vec![]
            },
        }
    }

    #[test]
    fn date_conversion_and_import_rejections_preserve_project_and_undo() {
        let code = HierarchyCode::parse("1").unwrap();
        let tree = NodeBuilder::new(WorkPackageSeed::new(
            code.clone(),
            vec!["2024-02-29".into(), "old".into()],
        ))
        .build();
        let wbs = WorkBreakdownStructure::new(tree, vec!["Due".into(), "Name".into()]).unwrap();
        let mut project = ProjectState::default();
        project.import(wbs).unwrap();
        project
            .save_edit(&Edit::Single {
                code: code.clone(),
                name: "Name".into(),
                value: "edited".into(),
            })
            .unwrap();
        let before = project.wbs.clone();
        let definitions = project.definitions.clone();
        let mut changed = definitions.clone();
        changed.set_date_settings(0).unwrap();
        let error = project.apply_definitions(changed, &[]).unwrap_err();
        assert!(error.contains("converting nonempty values"), "{error}");
        assert_eq!(project.wbs, before);
        assert_eq!(project.definitions, definitions);
        assert!(project.can_undo());

        project
            .save_edit(&Edit::Single {
                code: code.clone(),
                name: "Due".into(),
                value: String::new(),
            })
            .unwrap();
        let mut changed = project.definitions.clone();
        changed.set_date_settings(0).unwrap();
        project.apply_definitions(changed, &[]).unwrap();
        let before = project.wbs.clone();
        let definitions = project.definitions.clone();
        let incoming = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(
                code,
                vec!["not a date".into(), "imported".into()],
            ))
            .build(),
            vec!["Due".into(), "Name".into()],
        )
        .unwrap();
        let error = project.import(incoming).unwrap_err();
        assert!(
            error.contains("Due") && error.contains("not yet supported"),
            "{error}"
        );
        assert_eq!(project.wbs, before);
        assert_eq!(project.definitions, definitions);
        assert!(project.can_undo());
    }

    #[test]
    fn workbook_without_date_column_imports_with_empty_date() {
        let mut project = ProjectState::default();
        project.definitions.insert_text(0, "Due").unwrap();
        project.definitions.set_date_settings(0).unwrap();
        let code = HierarchyCode::parse("1").unwrap();
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code.clone(), vec!["A".into()])).build(),
            vec!["Name".into()],
        )
        .unwrap();
        project.import(wbs).unwrap();
        assert_eq!(project.wbs.unwrap().attribute(&code, "Due"), Some(""));
    }

    #[test]
    fn date_bounds_reject_existing_values_atomically_and_defaults_fill_new_packages() {
        use crate::model::{DatePresentation, DateSettings};
        let code = HierarchyCode::parse("1").unwrap();
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code.clone(), vec![String::new()])).build(),
            vec!["Due".into()],
        )
        .unwrap();
        let mut project = ProjectState::default();
        project.import(wbs).unwrap();
        let mut definitions = project.definitions.clone();
        definitions.set_date_settings(0).unwrap();
        project.apply_definitions(definitions, &[]).unwrap();
        project
            .wbs
            .as_mut()
            .unwrap()
            .set_attribute(&code, "Due", "2024-02-29".into())
            .unwrap();
        let before = project.wbs.clone();
        let mut changed = project.definitions.clone();
        changed
            .set_date_presentation(
                0,
                DateSettings {
                    presentation: DatePresentation::Medium,
                    min: Some("2024-03-01".into()),
                    max: None,
                    default_value: String::new(),
                },
            )
            .unwrap();
        let error = project.apply_definitions(changed, &[]).unwrap_err();
        assert!(
            error.contains("Due") && error.contains("1") && error.contains("minimum"),
            "{error}"
        );
        assert_eq!(project.wbs, before);
        let mut changed = project.definitions.clone();
        changed
            .set_date_presentation(
                0,
                DateSettings {
                    presentation: DatePresentation::Medium,
                    min: Some("2024-02-29".into()),
                    max: Some("2024-03-01".into()),
                    default_value: "2024-03-01".into(),
                },
            )
            .unwrap();
        project.apply_definitions(changed, &[]).unwrap();
        let child = project
            .wbs
            .as_mut()
            .unwrap()
            .insert_first_child(&code)
            .unwrap()
            .inserted_code;
        let wbs = project.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute(&code, "Due"), Some("2024-02-29"));
        assert_eq!(wbs.attribute(&child, "Due"), Some("2024-03-01"));
    }
}
