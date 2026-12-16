use super::workspace::Workspace;
use super::{App, Message};
use crate::model::HierarchyCode;
use crate::ui::ViewMode;
use crate::view::wbs_table::WbsTable;
use iced::Task;

impl App {
    pub(super) fn start_column_resize(&mut self, index: usize) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Grid
            || self.shell.open_menu.is_some()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.modal_editor_open()
        {
            return Task::none();
        }
        let save = if self.inline_editor_open() {
            let save = self.save_attribute();
            if self.workspace.attribute_editor.is_some() {
                return save;
            }
            save
        } else {
            Task::none()
        };
        if let Err(error) = self.workspace.table.start_resize(index) {
            self.workspace.attribute_error = Some(error.to_owned());
        }
        save
    }

    pub(super) fn open_row_menu(&mut self, code: HierarchyCode) -> Task<Message> {
        if self.modal_editor_open() || self.shell.about_open || self.shell.attributes_open {
            return Task::none();
        }
        if self
            .workspace
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.node(&code))
            .is_none()
        {
            self.workspace.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        }
        let Some(position) = self.workspace.table.cursor_position() else {
            self.workspace.attribute_error =
                Some("The pointer position is not available.".to_owned());
            return Task::none();
        };
        self.workspace.table.stop_resize();
        self.workspace.table.selected = Some(code);
        self.workspace.table.context_menu = Some(position);
        self.shell.open_menu = None;
        self.workspace.attribute_error = None;
        Task::none()
    }

    pub(super) fn insert_row(&mut self, parent: bool) -> Task<Message> {
        match self.workspace.insert_row(parent) {
            Ok(()) => {
                if self.inline_editor_open() {
                    self.close_attribute_editor();
                }
                self.workspace.attribute_error = None;
            }
            Err(error) => self.workspace.attribute_error = Some(error),
        }
        Task::none()
    }
}
