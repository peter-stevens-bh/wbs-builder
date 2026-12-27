//! Coordinates workspace chart menu actions.

use super::{Message, RowInsertion, Workspace, WorkspaceState};
use crate::model::{HierarchyCode, WorkBreakdownStructure, WorkPackageId};
use crate::ui::ViewMode;
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use crate::view::org_chart;
use iced::Task;

impl WorkspaceState {
    /// Opens the chart-only Context menu for a stable work-package target.
    pub(in crate::app) fn open_chart_menu(&mut self, package_id: WorkPackageId) -> Task<Message> {
        if self.chart_interaction_blocked() || self.org_chart_menu.is_open() {
            return Task::none();
        }
        self.open_chart_menu_for(|wbs| {
            wbs.iter()
                .find(|node| node.content.id() == package_id)
                .map(|node| (package_id, node.content.hierarchy_code.clone()))
        })
    }

    /// Opens the chart Context menu from the current chart selection.
    pub(in crate::app) fn open_selected_chart_menu(&mut self) -> Task<Message> {
        if self.chart_interaction_blocked() {
            return Task::none();
        }
        let Some(code) = self.table.selected.clone() else {
            return Task::none();
        };
        self.open_chart_menu_for(|wbs| wbs.node(&code).map(|node| (node.content.id(), code)))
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
        if self.chart_interaction_blocked() {
            self.org_chart_menu.close();
            return Task::none();
        }
        let Some(target) = self.org_chart_menu.target() else {
            return Task::none();
        };
        let Some(target_code) = self.resolve_chart_target(|wbs| {
            wbs.iter()
                .find(|node| node.content.id() == target)
                .map(|node| node.content.hierarchy_code.clone())
        }) else {
            self.org_chart_menu.close();
            return Task::none();
        };
        self.org_chart_menu.close();
        self.table.selected = Some(target_code);
        match Workspace::insert_row(self, RowInsertion::AddLastChild) {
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

    fn resolve_chart_target<T>(
        &mut self,
        lookup: impl FnOnce(&WorkBreakdownStructure) -> Option<T>,
    ) -> Option<T> {
        let target = self.project.wbs.as_ref().and_then(lookup);
        if target.is_none() {
            self.attribute_error =
                Some("The target work package is no longer available.".to_owned());
        }
        target
    }

    fn open_chart_menu_for(
        &mut self,
        lookup: impl FnOnce(&WorkBreakdownStructure) -> Option<(WorkPackageId, HierarchyCode)>,
    ) -> Task<Message> {
        let Some((package_id, code)) = self.resolve_chart_target(lookup) else {
            return Task::none();
        };
        self.table.selected = Some(code);
        self.show_chart_menu(package_id);
        Task::none()
    }

    fn chart_interaction_blocked(&self) -> bool {
        self.shell.view_mode != ViewMode::Tree
            || self.modal_editor_open()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.table.is_dragging()
            || self.import.status == super::import::ImportStatus::Reading
            || self.native_file.is_active()
            || self.native_file.error().is_some()
    }

    fn show_chart_menu(&mut self, package_id: WorkPackageId) {
        self.table.close_row_menu();
        self.shell.menu.open_menu = None;
        self.org_chart_menu.open(package_id);
        self.attribute_error = None;
    }
}
