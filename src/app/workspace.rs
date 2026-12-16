use super::project::{Project, ProjectState};
use crate::model::{
    AttributeDefinitions, AttributeId, CellEdit, HierarchyCode, WorkBreakdownStructure,
};
use crate::ui::ImportStatus;
use crate::ui::components::stdwidget_attribute_editor;
use crate::view::wbs_table::{self, WbsTable};

#[derive(Debug, Clone)]
pub(crate) enum AttributeTarget {
    Existing {
        code: HierarchyCode,
        name: String,
    },
    Package {
        code: HierarchyCode,
        values: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct AttributeEditor {
    pub(crate) target: AttributeTarget,
    pub(crate) value: String,
}

pub(crate) struct WorkspaceState {
    pub(crate) project: ProjectState,
    pub(crate) definitions_draft: Option<stdwidget_attribute_editor::State>,
    pub(crate) import_status: ImportStatus,
    pub(crate) import_error: Option<String>,
    pub(crate) attribute_editor: Option<AttributeEditor>,
    pub(crate) attribute_error: Option<String>,
    pub(crate) table: wbs_table::State,
    pub(super) draft_undo: Vec<String>,
}

pub(super) trait Workspace {
    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String>;
    fn import(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String>;
    fn insert_row(&mut self, parent: bool) -> Result<(), String>;
    fn save_attribute(&mut self) -> Result<(), String>;
    fn can_undo(&self) -> bool;
    fn undo(&mut self) -> Result<bool, String>;
}

impl WorkspaceState {
    pub(super) fn new(project: ProjectState) -> Self {
        Self {
            project,
            definitions_draft: None,
            import_status: ImportStatus::Idle,
            import_error: None,
            attribute_editor: None,
            attribute_error: None,
            table: wbs_table::State::default(),
            draft_undo: Vec::new(),
        }
    }

    fn apply_pending_edit(
        &self,
        candidate: &mut WorkBreakdownStructure,
    ) -> Result<Vec<CellEdit>, String> {
        let Some(editor) = &self.attribute_editor else {
            return Ok(Vec::new());
        };
        let editor = canonical_editor(editor, &self.project.definitions)?;
        let AttributeTarget::Existing { code, name } = &editor.target else {
            return Err("Finish the current editor before inserting a row.".to_owned());
        };
        let mut changes = editor_changes(&editor, candidate);
        candidate
            .set_attribute(code, name, editor.value.clone())
            .map_err(|error| error.to_string())?;
        normalize_history_changes(&mut changes, candidate);
        Ok(changes)
    }
}

impl Workspace for WorkspaceState {
    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String> {
        let old = self.project.definitions.clone();
        self.project.apply_definitions(definitions, removed)?;
        if self.project.wbs.is_some() {
            self.table
                .apply_definitions(&old, &self.project.definitions);
        }
        Ok(())
    }

    fn import(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String> {
        self.project.import(wbs)?;
        self.draft_undo.clear();
        self.table
            .reset(self.project.wbs.as_ref().expect("imported WBS exists"));
        self.attribute_error = None;
        self.import_status = ImportStatus::Imported;
        self.import_error = None;
        Ok(())
    }

    fn insert_row(&mut self, parent: bool) -> Result<(), String> {
        self.table.context_menu = None;
        let code = self
            .table
            .selected
            .as_ref()
            .ok_or("No work package is selected.")?;
        let mut candidate = self
            .project
            .wbs
            .clone()
            .ok_or("The work breakdown is no longer available.")?;
        let changes = self.apply_pending_edit(&mut candidate)?;
        let insertion = if parent {
            candidate.insert_parent(code)
        } else {
            candidate.insert_first_child(code)
        }
        .map_err(|error| error.to_string())?;
        self.project.wbs = Some(candidate);
        self.project.undo_history.record(changes);
        self.project
            .undo_history
            .remap_codes(&insertion.changed_codes);
        self.table.selected = Some(insertion.inserted_code);
        Ok(())
    }

    fn save_attribute(&mut self) -> Result<(), String> {
        let editor = self
            .attribute_editor
            .as_ref()
            .ok_or("No attribute editor is open.")?;
        let editor = canonical_editor(editor, &self.project.definitions)?;
        let wbs = self
            .project
            .wbs
            .as_mut()
            .ok_or("The work breakdown is no longer available.")?;
        let mut changes = editor_changes(&editor, wbs);
        match &editor.target {
            AttributeTarget::Existing { code, name } => {
                wbs.set_attribute(code, name, editor.value.clone())
            }
            AttributeTarget::Package { code, values } => wbs.set_attributes(code, values.clone()),
        }
        .map_err(|error| error.to_string())?;
        normalize_history_changes(&mut changes, wbs);
        self.project.undo_history.record(changes);
        Ok(())
    }

    fn can_undo(&self) -> bool {
        match &self.attribute_editor {
            Some(editor) => {
                matches!(editor.target, AttributeTarget::Existing { .. })
                    && !self.draft_undo.is_empty()
            }
            None => self.project.undo_history.can_undo(),
        }
    }

    fn undo(&mut self) -> Result<bool, String> {
        if let Some(editor) = &mut self.attribute_editor {
            if let Some(previous) = self.draft_undo.pop() {
                editor.value = previous;
                return Ok(true);
            }
            return Ok(false);
        }
        if !self.project.undo_history.can_undo() {
            return Ok(false);
        }
        let wbs = self
            .project
            .wbs
            .as_mut()
            .ok_or("The work breakdown is no longer available.")?;
        self.project
            .undo_history
            .undo(wbs)
            .map_err(|error| error.to_string())?;
        Ok(true)
    }
}

fn canonical_editor(
    editor: &AttributeEditor,
    definitions: &AttributeDefinitions,
) -> Result<AttributeEditor, String> {
    let mut editor = editor.clone();
    match &mut editor.target {
        AttributeTarget::Existing { name, .. } => {
            let definition = definitions
                .as_slice()
                .iter()
                .find(|definition| definition.name == *name)
                .ok_or_else(|| format!("Attribute '{name}' is no longer available."))?;
            editor.value = crate::ui::number_locale::parse(&definition.kind, &editor.value)
                .map_err(|error| format!("'{name}': {error}"))?;
        }
        AttributeTarget::Package { values, .. } => {
            if values.len() != definitions.as_slice().len() {
                return Err("The package attribute fields are no longer available.".to_owned());
            }
            for (definition, value) in definitions.as_slice().iter().zip(values.iter_mut()) {
                *value = crate::ui::number_locale::parse(&definition.kind, value)
                    .map_err(|error| format!("'{}': {error}", definition.name))?;
            }
        }
    }
    Ok(editor)
}

fn editor_changes(editor: &AttributeEditor, wbs: &WorkBreakdownStructure) -> Vec<CellEdit> {
    let (code, values) = match &editor.target {
        AttributeTarget::Existing { code, name } => {
            return wbs
                .definitions()
                .as_slice()
                .iter()
                .find(|definition| definition.name == *name)
                .and_then(|definition| {
                    wbs.attribute_by_id(code, definition.id)
                        .filter(|old| *old != editor.value)
                        .map(|old| {
                            vec![CellEdit {
                                code: code.clone(),
                                attribute_id: definition.id,
                                before: old.to_owned(),
                                after: editor.value.clone(),
                            }]
                        })
                })
                .unwrap_or_default();
        }

        AttributeTarget::Package { code, values } => (code, values),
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

fn normalize_history_changes(changes: &mut Vec<CellEdit>, wbs: &WorkBreakdownStructure) {
    for edit in changes.iter_mut() {
        edit.after = wbs
            .attribute_by_id(&edit.code, edit.attribute_id)
            .expect("successfully saved attribute exists")
            .to_owned();
    }
    changes.retain(|edit| edit.before != edit.after);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{HierarchyCode, WorkPackageSeed};
    use tree_struct::NodeBuilder;

    #[test]
    fn rejected_definition_change_preserves_project_and_table_widths() {
        let code = HierarchyCode::parse("1").unwrap();
        let root = NodeBuilder::new(WorkPackageSeed::new(code, vec!["long".into()])).build();
        let wbs = WorkBreakdownStructure::new(root, vec!["Name".into()]).unwrap();
        let mut workspace = WorkspaceState::new(ProjectState::default());
        workspace.import(wbs).unwrap();
        let original_wbs = workspace.project.wbs.clone();
        let original_definitions = workspace.project.definitions.clone();
        let original_widths = workspace.table.column_widths.clone();
        let mut changed = original_definitions.clone();
        changed
            .set_text_settings(0, None, Some(2), "".into())
            .unwrap();

        assert!(workspace.apply_definitions(changed, &[]).is_err());
        assert_eq!(workspace.project.wbs, original_wbs);
        assert_eq!(workspace.project.definitions, original_definitions);
        assert_eq!(workspace.table.column_widths, original_widths);
    }
}
