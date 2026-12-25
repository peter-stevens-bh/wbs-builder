//! Routes table outcomes to workspace operations and preserves their tasks.

use super::super::{Message, RowInsertion, WorkspaceState};
use crate::model::{AttributeId, WorkPackageId};
use crate::ui::components::stdwidget_value_editor::Event as EditorEvent;
use crate::ui::components::stdwidget_wbs_table::{
    Event as TableEvent, Outcome as TableOutcome, RowMenuAction, WbsTable,
};
use iced::Task;

impl WorkspaceState {
    /// Delegates a table event and coordinates its outcome with other workspace features.
    pub(in crate::app) fn update_table_view(&mut self, event: TableEvent) -> Task<Message> {
        if self.table.is_dragging() && !event.is_drag_event() {
            return Task::none();
        }
        match self.table.update(event) {
            TableOutcome::Handled => Task::none(),
            TableOutcome::InsertRow(action) => {
                if self.table.selected.is_none() {
                    self.table.close_row_menu();
                    return Task::none();
                }
                self.insert_row(match action {
                    RowMenuAction::AddSiblingBefore => RowInsertion::SiblingBefore,
                    RowMenuAction::AddSiblingAfter => RowInsertion::SiblingAfter,
                    RowMenuAction::NewParent => RowInsertion::NewParent,
                    RowMenuAction::AddChild => RowInsertion::AddFirstChild,
                })
            }
            TableOutcome::StartColumnResize(index) => self.start_column_resize(index),
            TableOutcome::OpenRowMenu(id) => match self.package_code(id) {
                Some(code) => self.open_row_menu(code),
                None => Task::none(),
            },
            TableOutcome::OpenSelectedRowMenu => self.open_selected_row_menu(),
            TableOutcome::EditAttribute {
                package_id,
                attribute_id,
            } => match self.cell_address(package_id, attribute_id) {
                Some((code, name)) => self.select_attribute(code, name),
                None => Task::none(),
            },
            TableOutcome::CellInput {
                package_id,
                attribute_id,
                value,
            } => self.update_table_cell(package_id, attribute_id, value, false),
            TableOutcome::ToggleAttribute {
                package_id,
                attribute_id,
                value,
            } => self.update_table_cell(
                package_id,
                attribute_id,
                if value { "Yes" } else { "No" }.into(),
                true,
            ),
            TableOutcome::ChooseAttribute {
                package_id,
                attribute_id,
                value,
            } => self.update_table_cell(package_id, attribute_id, value, true),
            TableOutcome::SaveAttribute => self.save_attribute_on_enter(),
            TableOutcome::BeginDrag { source, mode } => self.begin_workpackage_drag(source, mode),
            TableOutcome::CommitDrag {
                session,
                source,
                target,
            } => self.commit_workpackage_drag(session, source, target),
            TableOutcome::DragCancelled { source, mode } => {
                self.workpackage_drag_cancelled(source, mode)
            }
        }
    }

    fn update_table_cell(
        &mut self,
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        value: String,
        save: bool,
    ) -> Task<Message> {
        let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
            return Task::none();
        };
        let focus = self.select_attribute(code.clone(), name.clone());
        if !self.editing_attribute(&code, &name) {
            return focus;
        }
        let update = focus.chain(self.update_value_editor(EditorEvent::AttributeInput(value)));
        if save {
            update.chain(self.save_attribute())
        } else {
            update
        }
    }
}
