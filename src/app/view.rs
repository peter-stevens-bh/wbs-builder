use super::workspace::{self, WorkspaceState};
use crate::ui::components::stdwidget_wbs_table::{ContextMenuEvent, Event as TableEvent};
use iced::Task;

impl WorkspaceState {
    pub(super) fn update_table_view(&mut self, event: TableEvent) -> Task<workspace::Message> {
        match event {
            TableEvent::StartColumnResize(index) => self.start_column_resize(index),
            TableEvent::OpenRowMenu(id) => match self.package_code(id) {
                Some(code) => self.open_row_menu(code),
                None => Task::none(),
            },
            TableEvent::ContextMenu(event) => match event {
                ContextMenuEvent::Dismiss => {
                    self.table.context_menu = None;
                    Task::none()
                }
                ContextMenuEvent::InsertParent => self.insert_row(true),
                ContextMenuEvent::InsertChild => self.insert_row(false),
            },
            TableEvent::EditAttribute {
                package_id,
                attribute_id,
            } => match self.cell_address(package_id, attribute_id) {
                Some((code, name)) => self.select_attribute(code, name),
                None => Task::none(),
            },
            TableEvent::CellInput {
                package_id,
                attribute_id,
                value,
            } => {
                let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
                    return Task::none();
                };
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    self.update_attribute_input(value);
                    Task::none()
                } else {
                    focus
                }
            }
            TableEvent::ToggleAttribute {
                package_id,
                attribute_id,
                value,
            } => {
                let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
                    return Task::none();
                };
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    self.update_attribute_input(if value { "Yes" } else { "No" }.into());
                    self.save_attribute()
                } else {
                    focus
                }
            }
            TableEvent::ChooseAttribute {
                package_id,
                attribute_id,
                value,
            } => {
                let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
                    return Task::none();
                };
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    self.update_attribute_input(value);
                    self.save_attribute()
                } else {
                    focus
                }
            }
            TableEvent::SaveAttribute => self.save_attribute(),
        }
    }
}
