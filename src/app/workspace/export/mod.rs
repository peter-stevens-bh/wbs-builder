//! Coordinates exports with workspace editing and menu state.

pub(crate) mod mermaid;

use super::{Message, WorkspaceState};
use crate::ui::{Action, CommandId};
use iced::Task;

impl WorkspaceState {
    pub(super) fn start_mermaid_export(&mut self) -> Task<Message> {
        self.shell
            .apply_menu_action(Action::Execute(CommandId::ExportMermaid));
        (self.sync_focus)(self.shell);
        self.mermaid_export.clear_feedback();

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
            self.mermaid_export.start(markdown, suggested_name);
            Task::none()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.mermaid_export
                .start(markdown, suggested_name)
                .map(Message::MermaidExport)
        }
    }
}
