//! Coordinates workbook selection, parsing, and import results in the workspace.

use super::workspace::{self, Workspace, WorkspaceState};
use crate::import::parse_xls;
use crate::model::WorkBreakdownStructure;
use crate::ui::ImportStatus;
use iced::Task;

impl WorkspaceState {
    /// Starts a workbook import if one is not already in progress.
    pub(super) fn open_import(&mut self) -> Task<workspace::Message> {
        if self.import_status == ImportStatus::Reading {
            return Task::none();
        }
        self.shell.menu.open_menu = None;
        self.import_status = ImportStatus::Reading;
        #[cfg(target_arch = "wasm32")]
        {
            crate::startup::open_file_picker();
            Task::none()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Task::perform(
                crate::startup::pick_workbook(),
                workspace::Message::ImportSelected,
            )
        }
    }

    /// Parses the selected bytes and records an import result or error.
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

    /// Installs an imported WBS and closes any active value editor.
    pub(super) fn apply_imported_wbs(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String> {
        self.import(wbs)?;
        if self.value_editor.draft.is_some() {
            self.close_attribute_editor();
        }
        Ok(())
    }
}
