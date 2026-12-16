use super::workspace::{self, WorkspaceState};
use crate::ui::components::stdwidget_wbs_table::{ContextMenuEvent, Event as TableEvent};
use iced::Task;

impl WorkspaceState {
    pub(super) fn update_table_view(&mut self, event: TableEvent) -> Task<workspace::Message> {
        match event {
            TableEvent::StartColumnResize(index) => self.start_column_resize(index),
            TableEvent::OpenRowMenu(code) => self.open_row_menu(code),
            TableEvent::ContextMenu(event) => match event {
                ContextMenuEvent::Dismiss => {
                    self.table.context_menu = None;
                    Task::none()
                }
                ContextMenuEvent::InsertParent => self.insert_row(true),
                ContextMenuEvent::InsertChild => self.insert_row(false),
            },
            TableEvent::EditAttribute { code, name } => self.select_attribute(code, name),
            TableEvent::CellInput { code, name, value } => {
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    self.update_attribute_input(value);
                    Task::none()
                } else {
                    focus
                }
            }
            TableEvent::ToggleAttribute { code, name, value } => {
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    self.update_attribute_input(if value { "Yes" } else { "No" }.into());
                    self.save_attribute()
                } else {
                    focus
                }
            }
            TableEvent::ChooseAttribute { code, name, value } => {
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
