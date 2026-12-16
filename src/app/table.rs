use super::editor::{canonical_editor, editor_changes, normalize_history_changes};
use super::{App, AttributeTarget, Message};
use crate::model::{CellEdit, HierarchyCode, WorkBreakdownStructure};
use crate::ui::ViewMode;
use crate::view::wbs_table::WbsTable;
use iced::Task;

impl App {
    pub(super) fn start_column_resize(&mut self, index: usize) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Grid
            || self.shell.open_menu.is_some()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.modal_editor_open()
        {
            return Task::none();
        }
        let save = if self.inline_editor_open() {
            let save = self.save_attribute();
            if self.attribute_editor.is_some() {
                return save;
            }
            save
        } else {
            Task::none()
        };
        if let Err(error) = self.table.start_resize(index) {
            self.attribute_error = Some(error.to_owned());
        }
        save
    }

    pub(super) fn open_row_menu(&mut self, code: HierarchyCode) -> Task<Message> {
        if self.modal_editor_open() || self.shell.about_open || self.shell.attributes_open {
            return Task::none();
        }
        if self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(&code))
            .is_none()
        {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        }
        let Some(position) = self.table.cursor_position() else {
            self.attribute_error = Some("The pointer position is not available.".to_owned());
            return Task::none();
        };
        self.table.stop_resize();
        self.table.selected = Some(code);
        self.table.context_menu = Some(position);
        self.shell.open_menu = None;
        self.attribute_error = None;
        Task::none()
    }

    pub(super) fn insert_row(&mut self, parent: bool) -> Task<Message> {
        self.table.context_menu = None;
        let Some(code) = self.table.selected.clone() else {
            self.attribute_error = Some("No work package is selected.".to_owned());
            return Task::none();
        };
        let Some(mut candidate) = self.project.wbs.clone() else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let changes = match self.apply_pending_edit(&mut candidate) {
            Ok(changes) => changes,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        let insertion = if parent {
            candidate.insert_parent(&code)
        } else {
            candidate.insert_first_child(&code)
        };
        match insertion {
            Ok(result) => {
                self.project.wbs = Some(candidate);
                self.project.undo_history.record(changes);
                self.project.undo_history.remap_codes(&result.changed_codes);
                self.table.selected = Some(result.inserted_code);
                if self.inline_editor_open() {
                    self.close_attribute_editor();
                }
                self.attribute_error = None;
            }
            Err(error) => self.attribute_error = Some(error.to_string()),
        }
        Task::none()
    }

    pub(super) fn apply_pending_edit(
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
