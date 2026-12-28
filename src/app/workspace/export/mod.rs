//! Coordinates exports with workspace editing and menu state.

mod mermaid;

use super::{Message, WorkspaceState};
use crate::ui::{Action, CommandId};
use iced::Task;

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) use mermaid::{Completion, Event as MermaidEvent};

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub(crate) enum Event {
    Mermaid(mermaid::Event),
}

#[derive(Default)]
pub(crate) struct State {
    mermaid: mermaid::State,
}

impl State {
    pub(crate) fn feedback(&self) -> Option<&str> {
        self.mermaid.feedback()
    }

    pub(super) fn clear_feedback(&mut self) {
        self.mermaid.clear_feedback();
    }

    pub(super) fn reset(&mut self) {
        self.mermaid.reset();
    }

    pub(super) fn is_running(&self) -> bool {
        self.mermaid.is_running()
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn active_request(&self) -> Option<u64> {
        self.mermaid.active_request()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn start_mermaid(&mut self, markdown: String, suggested_name: String) -> Task<Event> {
        self.mermaid
            .start(markdown, suggested_name)
            .map(Event::Mermaid)
    }

    #[cfg(target_arch = "wasm32")]
    fn start_mermaid(&mut self, markdown: String, suggested_name: String) {
        self.mermaid.start(markdown, suggested_name);
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn update(&mut self, event: Event) -> Task<Event> {
        match event {
            Event::Mermaid(event) => self.mermaid.update(event).map(Event::Mermaid),
        }
    }
}

impl WorkspaceState {
    pub(super) fn start_mermaid_export(&mut self) -> Task<Message> {
        self.shell
            .apply_menu_action(Action::Execute(CommandId::ExportMermaid));
        (self.sync_focus)(self.shell);
        self.export.clear_feedback();

        if self.value_editor.draft.is_some() && !self.commit_attribute() {
            return iced::widget::operation::focus(crate::ui::ATTRIBUTE_EDITOR_INPUT_ID);
        }
        let Some(wbs) = self.project.wbs.as_ref() else {
            return Task::none();
        };
        let markdown = crate::view::mermaid::serialize(wbs);
        let suggested_name = self
            .native_file
            .associated_display_name()
            .map(|name| format!("{name}.md"))
            .unwrap_or_else(|| "work-breakdown-structure.md".to_owned());

        #[cfg(target_arch = "wasm32")]
        {
            self.export.start_mermaid(markdown, suggested_name);
            Task::none()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.export
                .start_mermaid(markdown, suggested_name)
                .map(Message::Export)
        }
    }
}
