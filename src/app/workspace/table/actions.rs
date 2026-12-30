//! Coordinates WBS table selection, context menus, resizing, and row insertion.

use super::super::{Message, RowInsertion, Workspace, WorkspaceState};
use crate::model::HierarchyCode;
use crate::ui::ViewMode;
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use iced::Task;

impl WorkspaceState {
    /// Starts a resize when the table is available, committing an inline draft first.
    pub(in crate::app) fn start_column_resize(&mut self, index: usize) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Grid
            || self.shell.menu.open_menu.is_some()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.table.is_dragging()
            || self.modal_editor_open()
        {
            return Task::none();
        }
        let save = if self.inline_editor_open() {
            let save = self.save_attribute();
            if self.value_editor.draft.is_some() {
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

    /// Opens a row context menu after checking modal state and package availability.
    pub(in crate::app) fn open_row_menu(&mut self, code: HierarchyCode) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Grid
            || self.modal_editor_open()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.table.is_dragging()
        {
            return Task::none();
        }
        let Some((package_id, root)) = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(&code))
            .map(|node| (node.content.id(), node.parent().is_none()))
        else {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        };
        if !self.table.has_menu_pointer() {
            self.attribute_error = Some("The pointer position is not available.".to_owned());
            return Task::none();
        }
        let (focus, allowed) = self.select_for_context_menu(package_id);
        if !allowed {
            return focus;
        }
        if let Err(error) = self.table.open_row_menu(code, root) {
            self.attribute_error = Some(error.to_owned());
            return focus;
        }
        self.table.set_row_menu_links(
            package_id,
            crate::ui::components::stdwidget_hyperlink::link_choices(&self.project.definitions),
        );
        self.shell.menu.open_menu = None;
        self.attribute_error = None;
        focus
    }

    /// Opens the row menu for the current selection without requiring a pointer.
    pub(in crate::app) fn open_selected_row_menu(&mut self) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Grid
            || self.modal_editor_open()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.table.is_dragging()
        {
            return Task::none();
        }
        let Some(code) = self.table.selected.as_ref() else {
            return Task::none();
        };
        let Some((package_id, root)) = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(code))
            .map(|node| (node.content.id(), node.parent().is_none()))
        else {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        };
        let (focus, allowed) = self.select_for_context_menu(package_id);
        if !allowed {
            return focus;
        }
        if let Err(error) = self.table.open_selected_row_menu(root) {
            self.attribute_error = Some(error.to_owned());
            return focus;
        }
        self.table.set_row_menu_links(
            package_id,
            crate::ui::components::stdwidget_hyperlink::link_choices(&self.project.definitions),
        );
        self.shell.menu.open_menu = None;
        self.attribute_error = None;
        focus
    }

    /// Inserts a row and coordinates the editor and error state.
    pub(in crate::app) fn insert_row(&mut self, insertion: RowInsertion) -> Task<Message> {
        match Workspace::insert_row(self, insertion) {
            Ok(()) => {
                if self.inline_editor_open() {
                    self.close_attribute_editor();
                }
                self.attribute_error = None;
                if let Some(task) = self.focus_first_sibling_attribute(insertion) {
                    return task;
                }
            }
            Err(error) => self.attribute_error = Some(error),
        }
        Task::none()
    }

    fn focus_first_sibling_attribute(&self, insertion: RowInsertion) -> Option<Task<Message>> {
        if !matches!(
            insertion,
            RowInsertion::SiblingBefore | RowInsertion::SiblingAfter
        ) {
            return None;
        }
        let code = self.table.selected.as_ref()?;
        let package_id = self.project.wbs.as_ref()?.node(code)?.content.id();
        let attribute_id = self
            .project
            .definitions
            .as_slice()
            .iter()
            .find(|definition| definition.visible)?
            .id;
        Some(crate::ui::components::stdwidget_dialog::focus_first_owned(
            crate::ui::components::stdwidget_wbs_table::attribute_cell_scope_id(
                package_id,
                attribute_id,
            ),
        ))
    }
}
