use super::workspace::{self, WorkspaceState};
use crate::ui::components::stdwidget_value_editor::Event as EditorEvent;
use crate::ui::components::stdwidget_wbs_table::{
    Event as TableEvent, Outcome as TableOutcome, WbsTable,
};
use iced::Task;

impl WorkspaceState {
    pub(super) fn update_table_view(&mut self, event: TableEvent) -> Task<workspace::Message> {
        match self.table.update(event) {
            TableOutcome::Handled => Task::none(),
            TableOutcome::InsertRow(parent) => self.insert_row(parent),
            TableOutcome::StartColumnResize(index) => self.start_column_resize(index),
            TableOutcome::OpenRowMenu(id) => match self.package_code(id) {
                Some(code) => self.open_row_menu(code),
                None => Task::none(),
            },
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
            } => {
                let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
                    return Task::none();
                };
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    focus.chain(self.update_value_editor(EditorEvent::AttributeInput(value)))
                } else {
                    focus
                }
            }
            TableOutcome::ToggleAttribute {
                package_id,
                attribute_id,
                value,
            } => {
                let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
                    return Task::none();
                };
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    focus
                        .chain(self.update_value_editor(EditorEvent::AttributeInput(
                            if value { "Yes" } else { "No" }.into(),
                        )))
                        .chain(self.save_attribute())
                } else {
                    focus
                }
            }
            TableOutcome::ChooseAttribute {
                package_id,
                attribute_id,
                value,
            } => {
                let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
                    return Task::none();
                };
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    focus
                        .chain(self.update_value_editor(EditorEvent::AttributeInput(value)))
                        .chain(self.save_attribute())
                } else {
                    focus
                }
            }
            TableOutcome::SaveAttribute => self.save_attribute(),
        }
    }
}
