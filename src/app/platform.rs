use super::events::{forward_definitions_key, forward_editor_escape, forward_event};
use super::{App, Message};
use crate::import::parse_xls;
use crate::model::WorkBreakdownStructure;
use crate::ui::ImportStatus;
use iced::{Subscription, Task, window};
use std::time::Duration;

impl App {
    pub(super) fn open_import(&mut self) -> Task<Message> {
        if self.import_status == ImportStatus::Reading {
            return Task::none();
        }
        self.shell.open_menu = None;
        self.import_status = ImportStatus::Reading;
        #[cfg(target_arch = "wasm32")]
        {
            crate::startup::open_file_picker();
            Task::none()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Task::perform(crate::startup::pick_workbook(), Message::ImportSelected)
        }
    }

    pub(super) fn first_frame(&mut self) -> Task<Message> {
        if !self.frame_seen {
            self.frame_seen = true;
            (self.on_ready)();
            #[cfg(target_os = "windows")]
            return window::oldest().map(Message::WindowIdentified);
        }
        Task::none()
    }

    pub(crate) fn subscription(&self) -> Subscription<Message> {
        let events = iced::event::listen_with(forward_event);
        // TextInput captures Escape to unfocus, but the modal must also close.
        let editor_escape = if self.attribute_editor.is_some() || self.shell.attributes_open {
            iced::event::listen_with(forward_editor_escape)
        } else {
            Subscription::none()
        };
        let definitions_keys = if self.shell.attributes_open {
            iced::event::listen_with(forward_definitions_key)
        } else {
            Subscription::none()
        };
        let import_poll =
            iced::time::every(Duration::from_millis(100)).map(|_| Message::PollImport);
        let browser_undo = crate::startup::undo_subscription().map(|_| Message::Undo);
        if self.frame_seen {
            Subscription::batch([
                events,
                import_poll,
                editor_escape,
                definitions_keys,
                browser_undo,
            ])
        } else {
            Subscription::batch([
                events,
                import_poll,
                editor_escape,
                definitions_keys,
                browser_undo,
                window::frames().map(|_| Message::FirstFrame),
            ])
        }
    }

    #[cfg(target_os = "windows")]
    pub(super) fn window_action(
        &self,
        action: impl FnOnce(window::Id) -> Task<Message>,
    ) -> Task<Message> {
        match self.window_id {
            Some(id) => action(id),
            None => {
                eprintln!("Cannot perform window action: the window is not available.");
                Task::none()
            }
        }
    }

    pub(crate) fn apply_import_result(&mut self, result: Result<Vec<u8>, String>) {
        match result
            .and_then(|bytes| parse_xls(&bytes).map_err(|error| error.to_string()))
            .and_then(|imported| self.apply_imported_wbs(imported.wbs))
        {
            Ok(()) => {}
            Err(error) => {
                self.import_status = ImportStatus::Error;
                self.import_error = Some(error);
            }
        }
    }

    pub(super) fn apply_imported_wbs(
        &mut self,
        mut wbs: WorkBreakdownStructure,
    ) -> Result<(), String> {
        let mut definitions = self.definitions.clone();
        definitions
            .reconcile_workbook(&wbs.attribute_names())
            .map_err(|error| error.to_string())?;
        wbs.reconcile_definitions(definitions.clone())
            .map_err(|error| error.to_string())?;
        if self.attribute_editor.is_some() {
            self.close_attribute_editor();
        }
        self.attribute_error = None;
        self.undo_history.clear();
        self.draft_undo.clear();
        self.table.reset(&wbs);
        self.definitions = definitions;
        self.wbs = Some(wbs);
        self.import_status = ImportStatus::Imported;
        self.import_error = None;
        Ok(())
    }
}
