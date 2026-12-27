//! Coordinates WBS table selection, context menus, resizing, and row insertion.

use super::super::{Message, RowInsertion, Workspace, WorkspaceState, project_edit};
use crate::app::project::Edit;
use crate::app::project::Project;
use crate::model::{HierarchyCode, SiblingPosition, WorkPackageId};
use crate::ui::ViewMode;
use crate::ui::components::stdwidget_wbs_table::DragMode;
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use crate::view::org_chart;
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

    pub(in crate::app) fn move_selected_left(&mut self) -> Task<Message> {
        self.move_selected_sibling(false)
    }

    pub(in crate::app) fn move_selected_right(&mut self) -> Task<Message> {
        self.move_selected_sibling(true)
    }

    pub(in crate::app) fn promote_selected(&mut self) -> Task<Message> {
        let Some(source) = self.selected_package_id() else {
            return Task::none();
        };
        let pending = match self.pending_hierarchy_move_edit() {
            Ok(pending) => pending,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        match self.project.promote(source, pending.as_ref()) {
            Ok(result) => self.complete_hierarchy_move(source, result.moved_code),
            Err(error) => {
                self.attribute_error = Some(error);
                Task::none()
            }
        }
    }

    pub(in crate::app) fn demote_selected(&mut self) -> Task<Message> {
        let Some(source) = self.selected_package_id() else {
            return Task::none();
        };
        let pending = match self.pending_hierarchy_move_edit() {
            Ok(pending) => pending,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        match self.project.demote(source, pending.as_ref()) {
            Ok(result) => self.complete_hierarchy_move(source, result.moved_code),
            Err(error) => {
                self.attribute_error = Some(error);
                Task::none()
            }
        }
    }

    fn move_selected_sibling(&mut self, right: bool) -> Task<Message> {
        let Some(source) = self.selected_package_id() else {
            return Task::none();
        };
        let Some(source_code) = self.table.selected.clone() else {
            return Task::none();
        };
        let Some(parent_code) = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.parent_code(&source_code))
        else {
            return Task::none();
        };
        let Some(siblings) = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.child_codes(parent_code))
        else {
            return Task::none();
        };
        let Some(index) = siblings.iter().position(|code| *code == &source_code) else {
            return Task::none();
        };
        let (target_index, position) = if right {
            (index.checked_add(1), SiblingPosition::After)
        } else {
            (index.checked_sub(1), SiblingPosition::Before)
        };
        let Some(target_index) = target_index else {
            return Task::none();
        };
        let Some(target_code) = siblings.get(target_index).copied() else {
            return Task::none();
        };
        let target = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(target_code))
            .map(|node| node.content.id());
        let Some(target) = target else {
            return Task::none();
        };
        let pending = match self.pending_hierarchy_move_edit() {
            Ok(pending) => pending,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        match self
            .project
            .reorder_sibling(source, target, position, pending.as_ref())
        {
            Ok(result) => self.complete_hierarchy_move(source, result.moved_code),
            Err(error) => {
                self.attribute_error = Some(error);
                Task::none()
            }
        }
    }

    fn selected_package_id(&self) -> Option<WorkPackageId> {
        let code = self.table.selected.as_ref()?;
        self.project
            .wbs
            .as_ref()?
            .node(code)
            .map(|node| node.content.id())
    }

    fn pending_hierarchy_move_edit(&self) -> Result<Option<Edit>, String> {
        let pending = self
            .value_editor
            .draft
            .as_ref()
            .map(|editor| {
                editor
                    .canonical(&self.project.definitions)
                    .map(project_edit)
            })
            .transpose()?;
        if matches!(pending, Some(Edit::Package { .. })) {
            return Err("Finish the current editor before moving a row.".into());
        }
        Ok(pending)
    }

    fn complete_hierarchy_move(
        &mut self,
        source: WorkPackageId,
        moved_code: HierarchyCode,
    ) -> Task<Message> {
        if self.inline_editor_open() {
            self.close_attribute_editor();
        }
        self.table.selected = Some(moved_code);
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
        let move_result = if self.shell.view_mode == ViewMode::Tree {
            self.project.reparent(source, target, pending.as_ref())
        } else {
            self.project.reparent(source, target, pending.as_ref())
        };
        match move_result {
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
            && !self.org_chart_menu.is_open()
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

    /// Opens the chart-only Add child menu for a stable work-package target.
    pub(in crate::app) fn open_chart_menu(&mut self, package_id: WorkPackageId) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Tree
            || self.modal_editor_open()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.table.is_dragging()
            || self.import.status == super::super::import::ImportStatus::Reading
            || self.native_file.is_active()
            || self.native_file.error().is_some()
            || self.org_chart_menu.is_open()
        {
            return Task::none();
        }
        let Some(node) = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.iter().find(|node| node.content.id() == package_id))
        else {
            self.attribute_error =
                Some("The target work package is no longer available.".to_owned());
            return Task::none();
        };
        self.table.selected = Some(node.content.hierarchy_code.clone());
        self.table.close_row_menu();
        self.shell.menu.open_menu = None;
        self.org_chart_menu.open(package_id);
        self.attribute_error = None;
        Task::none()
    }

    /// Opens the chart Add child menu from the current chart selection.
    pub(in crate::app) fn open_selected_chart_menu(&mut self) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Tree
            || self.modal_editor_open()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.table.is_dragging()
            || self.import.status == super::super::import::ImportStatus::Reading
            || self.native_file.is_active()
            || self.native_file.error().is_some()
        {
            return Task::none();
        }
        let Some(code) = self.table.selected.clone() else {
            return Task::none();
        };
        let Some(package_id) = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(&code).map(|node| node.content.id()))
        else {
            self.attribute_error =
                Some("The target work package is no longer available.".to_owned());
            return Task::none();
        };
        self.table.close_row_menu();
        self.shell.menu.open_menu = None;
        self.org_chart_menu.open(package_id);
        self.attribute_error = None;
        Task::none()
    }

    /// Routes chart-menu dismissal and Add child activation.
    pub(in crate::app) fn update_chart_menu(
        &mut self,
        event: org_chart::ContextMenuEvent,
    ) -> Task<Message> {
        match event {
            org_chart::ContextMenuEvent::Dismiss => self.dismiss_chart_menu(),
            org_chart::ContextMenuEvent::Activate => self.activate_chart_add_child(),
            org_chart::ContextMenuEvent::Previous | org_chart::ContextMenuEvent::Next => {
                Task::none()
            }
        }
    }

    fn dismiss_chart_menu(&mut self) -> Task<Message> {
        let Some(target) = self.org_chart_menu.target() else {
            self.org_chart_menu.close();
            return Task::none();
        };
        self.org_chart_menu.close();
        let Some(code) = self.project.wbs.as_ref().and_then(|wbs| {
            wbs.iter()
                .find(|node| node.content.id() == target)
                .map(|node| node.content.hierarchy_code.clone())
        }) else {
            return Task::none();
        };
        self.table.selected = Some(code);
        crate::ui::components::stdwidget_dialog::focus_first_owned(org_chart::chart_card_scope_id(
            target,
        ))
    }

    fn activate_chart_add_child(&mut self) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Tree
            || self.modal_editor_open()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.table.is_dragging()
            || self.import.status == super::super::import::ImportStatus::Reading
            || self.native_file.is_active()
            || self.native_file.error().is_some()
        {
            self.org_chart_menu.close();
            return Task::none();
        }
        let Some(target) = self.org_chart_menu.target() else {
            return Task::none();
        };
        let Some(target_code) = self.project.wbs.as_ref().and_then(|wbs| {
            wbs.iter()
                .find(|node| node.content.id() == target)
                .map(|node| node.content.hierarchy_code.clone())
        }) else {
            self.org_chart_menu.close();
            self.attribute_error =
                Some("The target work package is no longer available.".to_owned());
            return Task::none();
        };
        self.org_chart_menu.close();
        self.table.selected = Some(target_code);
        match Workspace::insert_row(self, RowInsertion::AddFirstChild) {
            Ok(()) => {
                if self.inline_editor_open() {
                    self.close_attribute_editor();
                }
                self.attribute_error = None;
                let Some(code) = self.table.selected.clone() else {
                    return Task::none();
                };
                let Some(package_id) = self
                    .project
                    .wbs
                    .as_ref()
                    .and_then(|wbs| wbs.node(&code).map(|node| node.content.id()))
                else {
                    return Task::none();
                };
                crate::ui::components::stdwidget_dialog::focus_first_owned(
                    org_chart::chart_card_scope_id(package_id),
                )
            }
            Err(error) => {
                self.attribute_error = Some(error);
                crate::ui::components::stdwidget_dialog::focus_first_owned(
                    org_chart::chart_card_scope_id(target),
                )
            }
        }
    }

    /// Opens the row menu for the current selection without requiring a pointer.
    pub(in crate::app) fn open_selected_row_menu(&mut self) -> Task<Message> {
        if self.shell.view_mode == ViewMode::Tree {
            return self.open_selected_chart_menu();
        }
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
