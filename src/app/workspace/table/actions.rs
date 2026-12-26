//! Coordinates WBS table selection, context menus, resizing, and row insertion.

use super::super::{Message, RowInsertion, Workspace, WorkspaceState, project_edit};
use crate::app::project::Edit;
use crate::app::project::Project;
use crate::model::{HierarchyCode, WorkPackageId};
use crate::ui::ViewMode;
use crate::ui::components::stdwidget_wbs_table::DragMode;
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use iced::Task;

impl WorkspaceState {
    /// Starts an approved pointer or keyboard work-package move.
    pub(in crate::app) fn begin_workpackage_drag(
        &mut self,
        source: WorkPackageId,
        mode: DragMode,
    ) -> Task<Message> {
        if !self.can_begin_workpackage_drag() {
            return Task::none();
        }
        let Some(wbs) = self.project.wbs.as_ref() else {
            return Task::none();
        };
        match self.table.start_drag(source, mode, wbs) {
            Ok(_) => {
                self.shell.menu.open_menu = None;
                self.shell.menu.focused_target = None;
                (self.sync_focus)(self.shell);
                self.table.stop_resize();
                Task::none()
            }
            Err(error) => {
                self.attribute_error = Some(error);
                Task::none()
            }
        }
    }

    /// Atomically commits the pending cell draft and active move.
    pub(in crate::app) fn commit_workpackage_drag(
        &mut self,
        session: u64,
        source: WorkPackageId,
        target: WorkPackageId,
    ) -> Task<Message> {
        let Some(active) = self.table.drag_presentation() else {
            return Task::none();
        };
        if active.session != session || active.source != source {
            return Task::none();
        }
        if self.shell.view_mode == ViewMode::Tree
            && self.project.wbs.as_ref().is_some_and(|wbs| {
                wbs.iter()
                    .find(|node| node.content.id() == target)
                    .is_some_and(|node| node.parent().is_none())
            })
        {
            self.fail_workpackage_drag("The root work package cannot receive a moved package.".into());
            return self.drag_focus_after_cancel(source);
        }
        let pending = match self
            .value_editor
            .draft
            .as_ref()
            .map(|editor| {
                editor
                    .canonical(&self.project.definitions)
                    .map(project_edit)
            })
            .transpose()
        {
            Ok(pending) => pending,
            Err(error) => {
                self.fail_workpackage_drag(error.to_owned());
                return self.drag_focus_after_cancel(source);
            }
        };
        if matches!(pending, Some(Edit::Package { .. })) {
            self.fail_workpackage_drag("Finish the current editor before moving a row.".into());
            return self.drag_focus_after_cancel(source);
        }
        match self.project.reparent(source, target, pending.as_ref()) {
            Ok(result) => {
                self.table.complete_drag(result.moved_code);
                if self.inline_editor_open() {
                    self.close_attribute_editor();
                }
                self.shell.menu.open_menu = None;
                self.shell.menu.focused_target = None;
                (self.sync_focus)(self.shell);
                self.attribute_error = None;
                self.native_file.mark_dirty();
                match self.shell.view_mode {
                    ViewMode::Tree => Task::none(),
                    ViewMode::Grid => iced::widget::operation::focus(
                        crate::ui::components::stdwidget_wbs_table::drag_grip_id(source),
                    ),
                }
            }
            Err(error) => {
                self.fail_workpackage_drag(error);
                self.drag_focus_after_cancel(source)
            }
        }
    }

    /// Completes an explicit cancellation routed by the table.
    pub(in crate::app) fn workpackage_drag_cancelled(
        &mut self,
        source: WorkPackageId,
        _mode: DragMode,
    ) -> Task<Message> {
        self.drag_focus_after_cancel(source)
    }

    /// Cancels the current move after a cursor or focus loss.
    pub(in crate::app) fn cancel_workpackage_drag(&mut self) -> Task<Message> {
        let Some(cancellation) = self.table.cancel_drag() else {
            return Task::none();
        };
        self.workpackage_drag_cancelled(cancellation.source, cancellation.mode)
    }

    fn fail_workpackage_drag(&mut self, error: String) {
        self.table.cancel_drag();
        self.attribute_error = Some(error);
    }

    fn drag_focus_after_cancel(&mut self, source: WorkPackageId) -> Task<Message> {
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = None;
        (self.sync_focus)(self.shell);
        if self.inline_editor_open() {
            iced::widget::operation::focus(crate::ui::ATTRIBUTE_EDITOR_INPUT_ID)
        } else {
            match self.shell.view_mode {
                ViewMode::Tree => Task::none(),
                ViewMode::Grid => iced::widget::operation::focus(
                    crate::ui::components::stdwidget_wbs_table::drag_grip_id(source),
                ),
            }
        }
    }

    fn can_begin_workpackage_drag(&self) -> bool {
        matches!(self.shell.view_mode, ViewMode::Grid | ViewMode::Tree)
            && self.project.wbs.is_some()
            && !self.shell.attributes_open
            && !self.shell.about_open
            && self.shell.menu.open_menu.is_none()
            && self.table.context_menu.is_none()
            && !self.table.is_resizing()
            && !self.table.is_dragging()
            && !self.modal_editor_open()
            && self.import.status != super::super::import::ImportStatus::Reading
            && !self.native_file.is_active()
            && self.native_file.error().is_none()
    }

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
        let Some(root) = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(&code))
            .map(|node| node.parent().is_none())
        else {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        };
        if let Err(error) = self.table.open_row_menu(code, root) {
            self.attribute_error = Some(error.to_owned());
            return Task::none();
        }
        self.shell.menu.open_menu = None;
        self.attribute_error = None;
        Task::none()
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
        let Some(root) = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(code))
            .map(|node| node.parent().is_none())
        else {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        };
        if let Err(error) = self.table.open_selected_row_menu(root) {
            self.attribute_error = Some(error.to_owned());
            return Task::none();
        }
        self.shell.menu.open_menu = None;
        self.attribute_error = None;
        Task::none()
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
