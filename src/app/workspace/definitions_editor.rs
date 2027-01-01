//! Coordinates the definitions editor with workspace state and focus.

use super::import::ImportStatus;
use super::{DefinitionOpener, Message, Workspace, WorkspaceState};
use crate::ui::components::stdwidget_attribute_editor as definitions_editor;
use crate::ui::components::stdwidget_attribute_editor::DefinitionsEditor;
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use crate::ui::{Action, FocusTarget};
use iced::Task;

impl WorkspaceState {
    /// Opens the definitions dialog when modal and import guards permit it.
    pub(in crate::app) fn add_attribute(&mut self) -> Task<Message> {
        if self.shell.about_open || self.shell.attributes_open {
            return Task::none();
        }
        if self.import.status == ImportStatus::Reading {
            self.attribute_error = Some("Wait for the workbook import to finish.".to_owned());
            return Task::none();
        }
        self.shell.menu.open_menu = None;
        self.shell.attributes_open = true;
        self.shell.menu.focused_target = Some(FocusTarget::AttributesClose);
        self.definition_opener = Some(DefinitionOpener::AddAttribute);
        (self.sync_focus)(self.shell);
        self.open_definitions_draft()
    }

    /// Creates a definitions draft and prepares the workspace for modal editing.
    pub(in crate::app) fn open_definitions_draft(&mut self) -> Task<Message> {
        self.dialog_feedback = None;
        self.definitions_draft = Some(definitions_editor::State::with_wbs(
            &self.project.definitions,
            self.project.wbs.as_ref(),
        ));
        self.table.stop_resize();
        self.table.close_row_menu();
        crate::startup::sync_attribute_editor(true);
        match self
            .definitions_draft
            .as_ref()
            .and_then(definitions_editor::State::initial_focus_index)
        {
            Some(index) => {
                iced::widget::operation::focus(definitions_editor::definition_input_id(index))
            }
            None => iced::widget::operation::focus(
                crate::ui::components::stdwidget_dialog::help_trigger_id(
                    definitions_editor::State::SCOPE,
                ),
            )
            .chain(crate::ui::components::stdwidget_dialog::move_focus(
                definitions_editor::State::SCOPE,
                false,
            ))
            .map(Message::Definition),
        }
    }

    /// Delegates an editor event and coordinates its save, cancel, or focus outcome.
    pub(in crate::app) fn update_definitions(
        &mut self,
        event: definitions_editor::Event,
    ) -> Task<Message> {
        let Some(draft) = self.definitions_draft.as_mut() else {
            return Task::none();
        };
        match draft.update(event) {
            definitions_editor::Outcome::None => Task::none(),
            definitions_editor::Outcome::FocusName(index) => {
                iced::widget::operation::focus(definitions_editor::definition_input_id(index))
                    .chain(crate::ui::components::stdwidget_dialog::collect_blurs(
                        definitions_editor::State::SCOPE,
                    ))
                    .map(Message::Definition)
            }
            definitions_editor::Outcome::FocusControl(id) => iced::widget::operation::focus(id)
                .chain(crate::ui::components::stdwidget_dialog::collect_blurs(
                    definitions_editor::State::SCOPE,
                ))
                .map(Message::Definition),
            definitions_editor::Outcome::MoveSettingsFocus(reverse) => {
                draft.move_settings_focus(reverse).map(Message::Definition)
            }
            definitions_editor::Outcome::MoveDefinitionsFocus(reverse) => {
                crate::ui::components::stdwidget_dialog::move_focus(
                    definitions_editor::State::SCOPE,
                    reverse,
                )
                .map(Message::Definition)
            }
            definitions_editor::Outcome::MoveConfirmationFocus(reverse) => {
                crate::ui::components::stdwidget_dialog::move_focus(
                    definitions_editor::State::CONFIRM_SCOPE,
                    reverse,
                )
            }
            definitions_editor::Outcome::OpenConfirmation => iced::widget::operation::focus(
                crate::ui::components::stdwidget_dialog::NO_ACTIVE_INPUT_ID,
            )
            .chain(crate::ui::components::stdwidget_dialog::move_focus(
                definitions_editor::State::CONFIRM_SCOPE,
                false,
            )),
            definitions_editor::Outcome::Cancel => {
                self.set_dialog_feedback("Attribute changes cancelled.");
                self.handle_modal_action(Action::CloseAttributes)
            }
            definitions_editor::Outcome::Save(definitions, removed) => {
                if let Err(error) = self.apply_definitions(definitions, &removed) {
                    if let Some(draft) = &mut self.definitions_draft {
                        draft.report_save_error(error);
                    }
                    return Task::none();
                }
                self.attribute_error = None;
                self.set_dialog_feedback("Attributes saved.");
                self.handle_modal_action(Action::CloseAttributes)
            }
        }
    }

    /// Handles shell actions while the definitions dialog is open.
    pub(in crate::app) fn handle_modal_action(&mut self, action: Action) -> Task<Message> {
        self.shell.apply_menu_action(action);
        if !self.shell.attributes_open {
            self.definitions_draft = None;
            crate::startup::sync_attribute_editor(false);
        }
        let task = if self.shell.attributes_open {
            Task::none()
        } else {
            match self.definition_opener.take() {
                Some(DefinitionOpener::EditMenu) => {
                    self.shell.menu.focused_target =
                        Some(FocusTarget::Menu(crate::ui::MenuId::Edit));
                    iced::widget::operation::focus(
                        crate::ui::components::stdwidget_menu_bar::EDIT_MENU_ID,
                    )
                }
                Some(DefinitionOpener::AddAttribute) => {
                    self.shell.menu.focused_target = Some(FocusTarget::AddAttribute);
                    iced::widget::operation::focus(crate::view::ADD_ATTRIBUTE_BUTTON_ID)
                }
                None => Task::none(),
            }
        };
        (self.sync_focus)(self.shell);
        task
    }
}
