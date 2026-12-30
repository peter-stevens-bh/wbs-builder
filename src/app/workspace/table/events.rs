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
        if self.import.status == crate::app::workspace::import::ImportStatus::Reading
            || self.table.is_dragging() && !event.is_move_event()
        {
            return Task::none();
        }
        match self.table.update(event) {
            TableOutcome::Handled => Task::none(),
            TableOutcome::DismissRowMenu => Task::none(),
            TableOutcome::SelectRow {
                package_id,
                clicked_attribute_id,
                focus_after,
            } => self.select_table_row(package_id, clicked_attribute_id, focus_after),
            TableOutcome::InsertRow { action } => {
                let Some(package_id) = self.table.row_menu_package() else {
                    self.table.close_row_menu();
                    return Task::none();
                };
                let Some(code) = self.package_code(package_id) else {
                    self.table.close_row_menu();
                    return Task::none();
                };
                let root = self
                    .project
                    .wbs
                    .as_ref()
                    .and_then(|wbs| wbs.node(&code))
                    .is_some_and(|node| node.parent().is_none());
                if root && !matches!(action, RowMenuAction::NewParent) {
                    self.table.close_row_menu();
                    self.attribute_error = Some("Cannot insert a sibling of the root.".into());
                    return Task::none();
                }
                let insertion = match action {
                    RowMenuAction::AddSiblingBefore => RowInsertion::SiblingBefore,
                    RowMenuAction::AddSiblingAfter => RowInsertion::SiblingAfter,
                    RowMenuAction::NewParent => RowInsertion::NewParent,
                };
                self.table.selected = Some(code);
                self.insert_row(insertion)
            }
            TableOutcome::StartColumnResize(index) => self.start_column_resize(index),
            TableOutcome::OpenRowMenu(id) => match self.package_code(id) {
                Some(code) => self.open_row_menu(code),
                None => Task::none(),
            },
            TableOutcome::OpenSelectedRowMenu => self.open_selected_context_menu(),
            TableOutcome::EditAttribute {
                package_id,
                attribute_id,
            } => match self.cell_address(package_id, attribute_id) {
                Some((code, name)) => self.select_attribute(code, name),
                None => Task::none(),
            },
            TableOutcome::OpenHyperlink {
                package_id,
                attribute_id,
            } => self.open_committed_hyperlink(package_id, attribute_id),
            TableOutcome::OpenMenuHyperlink {
                package_id,
                attribute_id,
            } => self.open_menu_hyperlink(package_id, attribute_id),
            TableOutcome::ScrollRowMenu { session, index } => iced::widget::operation::scroll_to(
                crate::ui::components::stdwidget_wbs_table::row_menu_scroll_id(session),
                iced::widget::operation::AbsoluteOffset {
                    x: None,
                    y: Some(
                        crate::ui::components::stdwidget_wbs_table::row_menu_scroll_offset(index),
                    ),
                },
            ),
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
            TableOutcome::StartMove { source, mode } => self.begin_workpackage_drag(source, mode),
            TableOutcome::MoveCommitted {
                session,
                source,
                target,
            } => self.commit_workpackage_drag(session, source, target),
            TableOutcome::MoveCancelled { source, mode } => {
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

    pub fn select_table_row(
        &mut self,
        package_id: WorkPackageId,
        clicked_attribute_id: Option<AttributeId>,
        focus_after: bool,
    ) -> Task<Message> {
        if self.modal_editor_open() {
            return Task::none();
        }
        let Some(code) = self.package_code(package_id) else {
            return Task::none();
        };
        let clicked_name = clicked_attribute_id.and_then(|id| {
            self.project
                .definitions
                .as_slice()
                .iter()
                .find(|definition| definition.id == id)
                .map(|definition| definition.name.as_str())
        });
        let current = self
            .value_editor
            .draft
            .as_ref()
            .and_then(|editor| match &editor.target {
                AttributeTarget::Existing { code, name } => Some((code, name)),
                AttributeTarget::Package { .. } => None,
            });
        let changes_cell = current.is_some_and(|(current_code, current_name)| {
            current_code != &code || clicked_name.is_some_and(|name| current_name != name)
        });
        if current.is_some() && changes_cell && !self.commit_attribute() {
            return iced::widget::operation::focus(crate::ui::ATTRIBUTE_EDITOR_INPUT_ID);
        }
        self.table.selected = Some(code.clone());
        if !focus_after {
            return Task::none();
        }
        if let Some(id) = clicked_attribute_id
            && self
                .project
                .definitions
                .as_slice()
                .iter()
                .any(|definition| {
                    definition.id == id
                        && matches!(definition.kind, crate::model::AttributeType::Hyperlink)
                })
        {
            return iced::widget::operation::focus(
                crate::ui::components::stdwidget_wbs_table::hyperlink_control_id(package_id, id),
            );
        }
        let definitions = self.project.definitions.as_slice();
        let start = clicked_attribute_id
            .and_then(|id| {
                definitions
                    .iter()
                    .position(|definition| definition.id == id)
            })
            .map_or(0, |index| index + 1);
        let Some(attribute_id) = self
            .project
            .definitions
            .as_slice()
            .iter()
            .skip(start)
            .find(|definition| {
                definition.visible
                    && !matches!(
                        definition.kind,
                        crate::model::AttributeType::Date { .. }
                            | crate::model::AttributeType::Hyperlink
                    )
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
