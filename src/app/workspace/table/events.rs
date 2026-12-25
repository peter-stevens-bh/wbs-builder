//! Routes table outcomes to workspace operations and preserves their tasks.

use super::super::{Message, RowInsertion, WorkspaceState};
use crate::model::{AttributeId, WorkPackageId};
use crate::ui::components::stdwidget_value_editor::{AttributeTarget, Event as EditorEvent};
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
            TableOutcome::SelectRow {
                package_id,
                focus_first_attribute,
            } => self.select_table_row(package_id, focus_first_attribute),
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

    fn select_table_row(
        &mut self,
        package_id: WorkPackageId,
        focus_first_attribute: bool,
    ) -> Task<Message> {
        if self.modal_editor_open() {
            return Task::none();
        }
        let Some(code) = self.package_code(package_id) else {
            return Task::none();
        };
        let current_code =
            self.value_editor
                .draft
                .as_ref()
                .and_then(|editor| match &editor.target {
                    AttributeTarget::Existing { code, .. } => Some(code),
                    AttributeTarget::Package { .. } => None,
                });
        if current_code.is_some_and(|current| current != &code) && !self.commit_attribute() {
            return iced::widget::operation::focus(crate::ui::ATTRIBUTE_EDITOR_INPUT_ID);
        }
        self.table.selected = Some(code.clone());
        if !focus_first_attribute {
            return Task::none();
        }
        let Some(attribute_id) = self
            .project
            .definitions
            .as_slice()
            .iter()
            .find(|definition| {
                definition.visible
                    && !matches!(definition.kind, crate::model::AttributeType::Date { .. })
            })
            .map(|definition| definition.id)
        else {
            return Task::none();
        };
        let package_id = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(&code))
            .expect("selected package exists")
            .content
            .id();
        crate::ui::components::stdwidget_dialog::focus_first_owned(
            crate::ui::components::stdwidget_wbs_table::attribute_cell_scope_id(
                package_id,
                attribute_id,
            ),
        )
    }
}
