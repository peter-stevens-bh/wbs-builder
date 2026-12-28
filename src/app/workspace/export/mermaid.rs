//! Owns the Mermaid export lifecycle and platform delivery feedback.

#[cfg(not(target_arch = "wasm32"))]
mod native_io;

#[cfg(not(target_arch = "wasm32"))]
use iced::Task;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Completion {
    Saved,
    Cancelled,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub(crate) enum Event {
    Completed(u64, Result<Completion, String>),
}

#[derive(Default)]
pub(crate) struct State {
    feedback: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    next_request: u64,
    #[cfg(not(target_arch = "wasm32"))]
    active_request: Option<u64>,
}

impl State {
    pub(crate) fn feedback(&self) -> Option<&str> {
        self.feedback.as_deref()
    }

    pub(in crate::app::workspace) fn clear_feedback(&mut self) {
        self.feedback = None;
    }

    /// Invalidates pending work without reusing its request identity.
    pub(in crate::app::workspace) fn reset(&mut self) {
        self.feedback = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.active_request = None;
        }
    }

    pub(in crate::app::workspace) fn is_running(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.active_request.is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    #[cfg(test)]
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn active_request(&self) -> Option<u64> {
        self.active_request
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn start(&mut self, markdown: String, suggested_name: String) -> Task<Event> {
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("Mermaid export request counter exhausted");
        let request = self.next_request;
        self.active_request = Some(request);
        Task::perform(
            native_io::save_as(markdown, suggested_name),
            move |result| Event::Completed(request, result),
        )
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn start(&mut self, markdown: String, suggested_name: String) {
        self.feedback = Some(
            if crate::startup::download_markdown(markdown, suggested_name) {
                "Markdown download handed to the browser; saving is not verified.".to_owned()
            } else {
                "Markdown download could not be started.".to_owned()
            },
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(in crate::app::workspace) fn update(&mut self, event: Event) -> Task<Event> {
        let Event::Completed(request, result) = event;
        if self.active_request != Some(request) {
            eprintln!("Ignoring stale Mermaid export completion {request}.");
            return Task::none();
        }
        self.active_request = None;
        self.feedback = Some(match result {
            Ok(Completion::Saved) => "Mermaid Markdown exported.".to_owned(),
            Ok(Completion::Cancelled) => "Export cancelled.".to_owned(),
            Err(error) => format!("Mermaid export failed: {error}"),
        });
        Task::none()
    }
}
