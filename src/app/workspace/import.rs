//! Owns workbook import status and coordinates platform picker completions.

use crate::import::parse_xls;
use crate::model::WorkBreakdownStructure;
use iced::Task;

/// The current stage of the workspace's import workflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ImportStatus {
    #[default]
    Idle,
    Reading,
    Imported,
    Error,
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Completed(u64, Result<Vec<u8>, String>),
}

#[derive(Default)]
pub(crate) struct ImportState {
    pub(crate) status: ImportStatus,
    pub(crate) error: Option<String>,
    next_request: u64,
    active_request: Option<u64>,
}

impl ImportState {
    /// Clears import state while retaining request identity for stale completions.
    pub(super) fn reset_after_close(&mut self) {
        let next_request = self.next_request;
        *self = Self {
            next_request,
            ..Self::default()
        };
    }

    /// Starts a picker request unless an import is already active.
    pub(in crate::app) fn start(&mut self) -> Option<Task<Event>> {
        if self.active_request.is_some() {
            return None;
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("import request counter exhausted");
        let request = self.next_request;
        self.active_request = Some(request);
        self.status = ImportStatus::Reading;
        #[cfg(target_arch = "wasm32")]
        {
            crate::startup::open_file_picker(request);
            Some(Task::none())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Some(Task::perform(
                crate::startup::pick_workbook(),
                move |result| Event::Completed(request, result),
            ))
        }
    }

    /// Accepts only the active request and parses its workbook bytes.
    pub(super) fn complete(
        &mut self,
        request: u64,
        result: Result<Vec<u8>, String>,
    ) -> Option<Result<WorkBreakdownStructure, String>> {
        if self.active_request != Some(request) {
            eprintln!("Ignoring stale workbook import completion {request}.");
            return None;
        }
        self.active_request = None;
        Some(result.and_then(|bytes| {
            parse_xls(&bytes)
                .map(|imported| imported.wbs)
                .map_err(|error| error.to_string())
        }))
    }

    /// Records a successfully installed work breakdown.
    pub(super) fn succeeded(&mut self) {
        self.status = ImportStatus::Imported;
        self.error = None;
    }

    /// Records a picker, parse, or project import error.
    pub(super) fn failed(&mut self, error: String) {
        self.status = ImportStatus::Error;
        self.error = Some(error);
    }

    #[cfg(test)]
    /// Returns the active request ID for routing tests.
    pub(in crate::app) fn active_request(&self) -> u64 {
        self.active_request.expect("an import is active")
    }
}
