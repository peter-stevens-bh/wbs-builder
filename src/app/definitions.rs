use super::{App, Message};
use crate::ui::components::stdwidget_attribute_editor as definitions_editor;
use crate::ui::{Action, FocusTarget, ImportStatus};
use iced::Task;

impl App {
    pub(super) fn add_attribute(&mut self) -> Task<Message> {
        if self.shell.about_open || self.shell.attributes_open {
            return Task::none();
        }
        if self.import_status == ImportStatus::Reading {
            self.attribute_error = Some("Wait for the workbook import to finish.".to_owned());
            return Task::none();
        }
        self.shell.open_menu = None;
        self.shell.attributes_open = true;
        self.shell.focused_target = Some(FocusTarget::AttributesClose);
        self.definitions_draft = Some(definitions_editor::State::new(&self.definitions));
        self.table.stop_resize();
        self.table.context_menu = None;
        crate::startup::sync_attribute_editor(true);
        (self.sync_focus)(self.shell);
        Task::none()
    }

    pub(super) fn update_definitions(&mut self, event: definitions_editor::Event) -> Task<Message> {
        let Some(draft) = self.definitions_draft.as_mut() else {
            return Task::none();
        };
        match draft.update(event) {
            definitions_editor::Outcome::None => Task::none(),
            definitions_editor::Outcome::FocusName(index) => {
                iced::widget::operation::focus(format!("definition-input-{index}"))
            }
            definitions_editor::Outcome::Cancel => self.handle_action(Action::CloseAttributes),
            definitions_editor::Outcome::Save(definitions, removed) => {
                if let Some(mut wbs) = self.wbs.clone() {
                    if let Err(error) =
                        wbs.apply_definitions_with_removals(definitions.clone(), &removed)
                    {
                        if let Some(draft) = &mut self.definitions_draft {
                            draft.error = Some(error.to_string());
                        }
                        return Task::none();
                    }
                    self.table
                        .apply_definitions(&self.definitions, &definitions);
                    self.undo_history.retain_definitions(&definitions);
                    self.wbs = Some(wbs);
                }
                self.definitions = definitions;
                self.attribute_error = None;
                self.handle_action(Action::CloseAttributes)
            }
        }
    }
}
