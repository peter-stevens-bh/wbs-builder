use super::{App, Message};
use crate::ui::components::stdwidget_wbs_table::{ContextMenuEvent, Event as TableEvent};
use crate::view::{Event as ViewEvent, org_chart, value_editor};
use iced::Task;
#[cfg(target_os = "windows")]
use iced::window;

impl App {
    pub(super) fn update_view(&mut self, event: ViewEvent) -> Task<Message> {
        match event {
            ViewEvent::Action(_) if self.modal_editor_open() => Task::none(),
            ViewEvent::Action(action) => self.handle_action(action),
            ViewEvent::OpenAddAttribute if self.workspace.attribute_editor.is_none() => {
                self.add_attribute()
            }
            ViewEvent::OpenAddAttribute => Task::none(),
            ViewEvent::Definition(event) => self.update_definitions(event),
            ViewEvent::Table(event) => self.update_table_view(event),
            ViewEvent::Tree(org_chart::Event::EditPackage(code)) => self.edit_package(code),
            ViewEvent::ValueEditor(event) => match event {
                value_editor::Event::AttributeInput(value) => self.update_attribute_input(value),
                value_editor::Event::PackageInput { index, value } => {
                    self.update_package_input(index, value)
                }
                value_editor::Event::Save => self.save_attribute(),
                value_editor::Event::Cancel => {
                    self.close_attribute_editor();
                    Task::none()
                }
            },
            #[cfg(target_os = "windows")]
            ViewEvent::WindowControl(control) => self.control_window(control),
            #[cfg(target_os = "windows")]
            ViewEvent::DragWindow => self.window_action(window::drag),
            #[cfg(target_os = "windows")]
            ViewEvent::ResizeWindow(direction) => {
                self.window_action(|id| window::drag_resize(id, direction))
            }
        }
    }

    fn update_table_view(&mut self, event: TableEvent) -> Task<Message> {
        match event {
            TableEvent::StartColumnResize(index) => self.start_column_resize(index),
            TableEvent::OpenRowMenu(code) => self.open_row_menu(code),
            TableEvent::ContextMenu(event) => match event {
                ContextMenuEvent::Dismiss => {
                    self.workspace.table.context_menu = None;
                    Task::none()
                }
                ContextMenuEvent::InsertParent => self.insert_row(true),
                ContextMenuEvent::InsertChild => self.insert_row(false),
            },
            TableEvent::EditAttribute { code, name } => self.select_attribute(code, name),
            TableEvent::CellInput { code, name, value } => {
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    self.update_attribute_input(value)
                } else {
                    focus
                }
            }
            TableEvent::ToggleAttribute { code, name, value } => {
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    let _ = self.update_attribute_input(if value { "Yes" } else { "No" }.into());
                    self.save_attribute()
                } else {
                    focus
                }
            }
            TableEvent::ChooseAttribute { code, name, value } => {
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    let _ = self.update_attribute_input(value);
                    self.save_attribute()
                } else {
                    focus
                }
            }
            TableEvent::SaveAttribute => self.save_attribute(),
        }
    }
}
