//! Owns workspace state and coordinates component messages and project operations.

mod chart;
mod definitions_editor;
pub(crate) mod export;
pub(super) mod import;
mod movement;
pub(crate) mod native_file;
mod table;
mod value_editor;

use super::project::{Edit, Project, ProjectState, RowInsertion};
use crate::model::{AttributeDefinitions, AttributeId, WorkBreakdownStructure};
use crate::ui::components::stdwidget_attribute_editor::DefinitionsEditor;
use crate::ui::components::stdwidget_menu_bar::{KeyAction, MenuBar};
use crate::ui::components::stdwidget_value_editor::{
    AttributeEditor, AttributeTarget, ValueEditor,
};
use crate::ui::components::stdwidget_wbs_table::{self as wbs_table, WbsTable};
use crate::ui::components::{
    stdwidget_attribute_editor, stdwidget_menu_bar, stdwidget_value_editor,
};
use crate::ui::{Action, CommandId, FocusTarget, MenuId, ShellState, ViewMode};
use crate::view::org_chart;
use iced::{Task, keyboard};
use import::{ImportState, ImportStatus};

#[derive(Debug, Clone)]
pub(crate) enum Message {
    OpenAddAttribute,
    Definition(stdwidget_attribute_editor::Event),
    Table(crate::ui::components::stdwidget_wbs_table::Event),
    Tree(org_chart::Event),
    ValueEditor(stdwidget_value_editor::Event),
    Undo,
    PointerMoved(iced::Point),
    PointerReleased,
    CursorLeft,
    PollOrgChartHold,
    OpenImport,
    Import(import::Event),
    PollImport,
    NativeFile(native_file::Event),
    PollNativeFile,
    #[cfg(not(target_arch = "wasm32"))]
    Export(export::Event),
}

pub(super) enum ActionOutcome {
    Handled(Task<Message>),
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    ToggleExpanded,
    #[cfg(target_os = "windows")]
    Window(crate::ui::WindowControl),
    #[cfg(target_os = "windows")]
    DragWindow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DefinitionOpener {
    EditMenu,
    AddAttribute,
}

pub(crate) struct WorkspaceState {
    pub(crate) shell: ShellState,
    pub(super) sync_focus: fn(ShellState),
    pub(crate) project: ProjectState,
    pub(crate) definitions_draft: Option<stdwidget_attribute_editor::State>,
    pub(super) definition_opener: Option<DefinitionOpener>,
    pub(crate) import: ImportState,
    pub(crate) native_file: native_file::State,
    pub(crate) export: export::State,
    pub(crate) value_editor: stdwidget_value_editor::State,
    pub(crate) attribute_error: Option<String>,
    pub(crate) dialog_feedback: Option<&'static str>,
    pub(crate) table: wbs_table::State,
    pub(crate) chart: chart::ChartState,
}

/// Defines workspace routing, project coordination, and undo behavior.
pub(super) trait Workspace {
    /// Routes a workspace message through the active modal guard and child handler.
    fn update(&mut self, message: Message) -> Task<Message>;
    /// Handles a menu message and returns any app-level outcome.
    fn handle_menu_view(&mut self, message: stdwidget_menu_bar::Message) -> ActionOutcome;
    /// Reports whether captured Escape events should be forwarded to an editor.
    fn listens_for_editor_escape(&self) -> bool;
    /// Reports whether captured definitions-editor keys should be forwarded.
    fn listens_for_definition_keys(&self) -> bool;
    #[cfg(target_os = "windows")]
    /// Reports whether native window messages are permitted by the modal guard.
    fn permits_window_message(&self) -> bool;
    /// Applies definitions and synchronizes the table's column state.
    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String>;
    /// Imports a work breakdown and resets dependent workspace state.
    fn import(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String>;
    /// Inserts a row at the selection, committing any inline draft atomically.
    fn insert_row(&mut self, insertion: RowInsertion) -> Result<(), String>;
    /// Parses and commits the active attribute or package draft.
    fn save_attribute(&mut self) -> Result<(), String>;
    /// Reports whether the active draft or project has an undoable edit.
    fn can_undo(&self) -> bool;
    /// Undoes an active draft edit or, when no draft is open, a committed edit.
    fn undo(&mut self) -> Result<bool, String>;
}

impl WorkspaceState {
    /// Creates a workspace for the project and its platform focus callback.
    pub(super) fn new(project: ProjectState, sync_focus: fn(ShellState)) -> Self {
        Self {
            shell: ShellState::default(),
            sync_focus,
            project,
            definitions_draft: None,
            definition_opener: None,
            import: ImportState::default(),
            native_file: native_file::State::default(),
            export: export::State::default(),
            value_editor: stdwidget_value_editor::State::default(),
            attribute_error: None,
            dialog_feedback: None,
            table: wbs_table::State::default(),
            chart: chart::ChartState::default(),
        }
    }

    fn set_dialog_feedback(&mut self, feedback: &'static str) {
        self.export.clear_feedback();
        self.dialog_feedback = Some(feedback);
    }

    fn open_selected_context_menu(&mut self) -> Task<Message> {
        match self.shell.view_mode {
            ViewMode::Grid => self.open_selected_row_menu(),
            ViewMode::Tree => self.open_selected_chart_menu(),
        }
    }

    /// Routes a key according to active modal, table, editor, and menu state.
    pub(super) fn handle_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> ActionOutcome {
        if self.export.is_running() {
            return ActionOutcome::Handled(Task::none());
        }
        if let Some(prompt) = self.native_file.new_prompt() {
            use keyboard::key::Named;
            let task = match key.as_ref() {
                keyboard::Key::Named(Named::Escape) => {
                    self.update(Message::NativeFile(match prompt {
                        native_file::NewPrompt::SaveBeforeNew => native_file::Event::CancelNew,
                        native_file::NewPrompt::ConfirmDiscard => {
                            native_file::Event::CancelDiscardNew
                        }
                    }))
                }
                _ => native_prompt_navigation(
                    match prompt {
                        native_file::NewPrompt::SaveBeforeNew => crate::view::dirty_new::SCOPE,
                        native_file::NewPrompt::ConfirmDiscard => {
                            crate::view::confirm_discard_new::SCOPE
                        }
                    },
                    &key,
                    modifiers,
                ),
            };
            return ActionOutcome::Handled(task);
        }
        if let Some(prompt) = self.native_file.close_prompt() {
            use keyboard::key::Named;
            let task = match key.as_ref() {
                keyboard::Key::Named(Named::Escape) => {
                    self.update(Message::NativeFile(match prompt {
                        native_file::ClosePrompt::SaveBeforeClose => {
                            native_file::Event::CancelClose
                        }
                        native_file::ClosePrompt::ConfirmDiscard => {
                            native_file::Event::CancelDiscardClose
                        }
                    }))
                }
                _ => native_prompt_navigation(
                    match prompt {
                        native_file::ClosePrompt::SaveBeforeClose => {
                            crate::view::dirty_close::SCOPE
                        }
                        native_file::ClosePrompt::ConfirmDiscard => {
                            crate::view::confirm_discard_close::SCOPE
                        }
                    },
                    &key,
                    modifiers,
                ),
            };
            return ActionOutcome::Handled(task);
        }
        if let Some(prompt) = self.native_file.open_prompt() {
            use keyboard::key::Named;
            let task = match key.as_ref() {
                keyboard::Key::Named(Named::Escape) => {
                    self.update(Message::NativeFile(match prompt {
                        native_file::OpenPrompt::SaveBeforeOpen => native_file::Event::CancelOpen,
                        native_file::OpenPrompt::ContinueAfterSave => {
                            native_file::Event::StopAfterSaving
                        }
                    }))
                }
                _ => native_prompt_navigation(
                    match prompt {
                        native_file::OpenPrompt::SaveBeforeOpen => crate::view::dirty_open::SCOPE,
                        native_file::OpenPrompt::ContinueAfterSave => {
                            crate::view::continue_open::SCOPE
                        }
                    },
                    &key,
                    modifiers,
                ),
            };
            return ActionOutcome::Handled(task);
        }
        if self.native_file.browser_save_as().is_some() {
            use keyboard::key::Named;
            let task = match key.as_ref() {
                keyboard::Key::Named(Named::Escape) => {
                    self.update(Message::NativeFile(native_file::Event::CancelBrowserSaveAs))
                }
                _ => native_prompt_navigation(crate::view::browser_save_as::SCOPE, &key, modifiers),
            };
            return ActionOutcome::Handled(task);
        }
        if self.native_file.is_active() {
            return ActionOutcome::Handled(Task::none());
        }
        if self.native_file.error().is_some() {
            use keyboard::key::Named;
            let task = match key.as_ref() {
                keyboard::Key::Named(Named::Escape | Named::Enter) => {
                    self.update(Message::NativeFile(native_file::Event::CloseError))
                }
                keyboard::Key::Named(Named::Tab) => {
                    crate::ui::components::stdwidget_dialog::move_focus(
                        crate::view::file_error::SCOPE,
                        modifiers.shift(),
                    )
                }
                _ => Task::none(),
            };
            return ActionOutcome::Handled(task);
        }
        if self.shell.attributes_open {
            let event = self
                .definitions_draft
                .as_ref()
                .and_then(|draft| draft.key_event(&key, modifiers));
            return ActionOutcome::Handled(match event {
                Some(event) => self.update(Message::Definition(event)),
                None => Task::none(),
            });
        }
        if self.shell.about_open {
            if let Some(reverse) =
                crate::ui::components::stdwidget_dialog::navigation_direction(&key, modifiers)
            {
                return ActionOutcome::Handled(
                    crate::ui::components::stdwidget_dialog::move_focus(
                        crate::view::about::SCOPE,
                        reverse,
                    ),
                );
            }
            return self.menu_key(key, modifiers);
        }
        if self.modal_editor_open() {
            return ActionOutcome::Handled(self.editor_key(key, modifiers));
        }
        if self.chart.menu_is_open() {
            if let Some(event) = self.chart.menu_key_event(&key, modifiers) {
                return ActionOutcome::Handled(
                    self.update(Message::Tree(org_chart::Event::ContextMenu(event))),
                );
            }
            return ActionOutcome::Handled(Task::none());
        }
        if self.table.context_menu.is_some() {
            if let Some(event) = self.table.key_event(&key, modifiers) {
                return ActionOutcome::Handled(self.update(Message::Table(event)));
            }
            return ActionOutcome::Handled(Task::none());
        }
        if self.shell.view_mode == ViewMode::Tree && self.table.drag_presentation().is_none() {
            use keyboard::key::Named;
            let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo();
            if plain
                && (matches!(key.as_ref(), keyboard::Key::Named(Named::ContextMenu))
                    || (matches!(key.as_ref(), keyboard::Key::Named(Named::F10))
                        && modifiers.shift()))
            {
                return ActionOutcome::Handled(
                    self.update(Message::Tree(org_chart::Event::OpenSelectedContextMenu)),
                );
            }
            if plain && matches!(key.as_ref(), keyboard::Key::Named(Named::ArrowLeft)) {
                return ActionOutcome::Handled(self.move_selected_left());
            }
            if plain && matches!(key.as_ref(), keyboard::Key::Named(Named::ArrowRight)) {
                return ActionOutcome::Handled(self.move_selected_right());
            }
            if plain && matches!(key.as_ref(), keyboard::Key::Named(Named::ArrowUp)) {
                return ActionOutcome::Handled(self.promote_selected());
            }
            if plain && matches!(key.as_ref(), keyboard::Key::Named(Named::ArrowDown)) {
                return ActionOutcome::Handled(self.demote_selected());
            }
            if plain && matches!(key.as_ref(), keyboard::Key::Named(Named::Enter | Named::F2)) {
                if let Some(code) = self.table.selected.clone() {
                    if let Some(id) = self
                        .project
                        .wbs
                        .as_ref()
                        .and_then(|wbs| wbs.node(&code))
                        .map(|node| node.content.id())
                    {
                        return ActionOutcome::Handled(self.edit_package_by_id(id));
                    }
                }
            }
            if plain && matches!(key.as_ref(), keyboard::Key::Named(Named::Space)) {
                if let Some(code) = self.table.selected.clone() {
                    if let Some(id) = self
                        .project
                        .wbs
                        .as_ref()
                        .and_then(|wbs| wbs.node(&code))
                        .map(|node| node.content.id())
                    {
                        return ActionOutcome::Handled(self.begin_workpackage_drag(
                            id,
                            crate::ui::components::stdwidget_wbs_table::DragMode::Keyboard,
                        ));
                    }
                }
            }
        }
        if let Some(event) = self.table.key_event(&key, modifiers) {
            return ActionOutcome::Handled(self.update(Message::Table(event)));
        }
        if super::events::is_undo_shortcut(&key, modifiers) {
            return ActionOutcome::Handled(self.update(Message::Undo));
        }
        if self.shell.menu.open_menu.is_some() && self.inline_editor_open() {
            return self.menu_key(key, modifiers);
        }
        if self.value_editor.draft.is_some() {
            return ActionOutcome::Handled(self.editor_key(key, modifiers));
        }
        self.menu_key(key, modifiers)
    }

    /// Handles a view action unless a modal value editor blocks it.
    pub(super) fn handle_view_action(&mut self, action: Action) -> ActionOutcome {
        if self.native_file.is_active()
            || self.native_file.error().is_some()
            || self.export.is_running()
            || self.modal_editor_open()
        {
            ActionOutcome::Handled(Task::none())
        } else {
            self.handle_action(action)
        }
    }

    /// Coordinates shell actions with editors, import, focus, and window outcomes.
    pub(super) fn handle_action(&mut self, action: Action) -> ActionOutcome {
        if matches!(
            action,
            Action::Execute(_) | Action::CloseAbout | Action::CloseAttributes
        ) {
            self.chart.close_menu();
        }
        if action == Action::FocusLeft && self.table.is_dragging() {
            let task = self.cancel_workpackage_drag();
            self.table.stop_resize();
            return ActionOutcome::Handled(task);
        }
        if self.table.is_dragging() {
            return ActionOutcome::Handled(Task::none());
        }
        if self.native_file.is_active() {
            return ActionOutcome::Handled(Task::none());
        }
        if self.export.is_running() {
            return ActionOutcome::Handled(Task::none());
        }
        if action == Action::FocusLeft {
            self.table.stop_resize();
        }
        if self.native_file.error().is_some() {
            return ActionOutcome::Handled(Task::none());
        }
        if self.shell.attributes_open {
            return ActionOutcome::Handled(self.handle_modal_action(action));
        }
        let action = if action == Action::Activate
            && let Some(FocusTarget::Command(command)) = self.shell.menu.focused_target
            && self.shell.menu.open_menu.is_some()
        {
            Action::Execute(command)
        } else {
            action
        };
        if action == Action::Execute(CommandId::ExportMermaid)
            && self.shell.menu.open_menu == Some(MenuId::File)
            && self.shell.menu.export_level == crate::ui::ExportLevel::Tree
        {
            return ActionOutcome::Handled(self.start_mermaid_export());
        }
        if action == Action::Execute(CommandId::Export) && self.project.wbs.is_none() {
            return ActionOutcome::Handled(Task::none());
        }
        let mut pending = Task::none();
        if action == Action::Execute(CommandId::Attributes)
            && self.shell.menu.open_menu == Some(MenuId::Edit)
            && self.import.status == ImportStatus::Reading
        {
            self.attribute_error = Some("Wait for the workbook import to finish.".to_owned());
            return ActionOutcome::Handled(Task::none());
        }
        if action == Action::Execute(CommandId::Attributes)
            && self.shell.menu.open_menu == Some(MenuId::Edit)
            && self.inline_editor_open()
        {
            pending = self.save_attribute();
            if self.value_editor.draft.is_some() {
                return ActionOutcome::Handled(pending.chain(iced::widget::operation::focus(
                    crate::ui::ATTRIBUTE_EDITOR_INPUT_ID,
                )));
            }
        }
        if action == Action::Execute(CommandId::Undo)
            && self.shell.menu.open_menu == Some(MenuId::Edit)
        {
            self.shell.menu.close_menu();
            let editing = self.inline_editor_open();
            let undo = self.update(Message::Undo);
            return ActionOutcome::Handled(if editing {
                undo.chain(iced::widget::operation::focus(
                    crate::ui::ATTRIBUTE_EDITOR_INPUT_ID,
                ))
            } else {
                undo
            });
        }
        if action == Action::Execute(CommandId::New) {
            return ActionOutcome::Handled(Task::done(Message::NativeFile(
                native_file::Event::New,
            )));
        }
        if action == Action::Execute(CommandId::ToggleTree)
            && self.shell.menu.open_menu == Some(MenuId::View)
            && self.inline_editor_open()
            && !self.commit_attribute()
        {
            return ActionOutcome::Handled(Task::none());
        }
        if action == Action::Execute(CommandId::Import) {
            return ActionOutcome::Handled(Task::done(Message::OpenImport));
        }
        if action == Action::Execute(CommandId::Open) {
            if self.value_editor.draft.is_some() && !self.commit_attribute() {
                return ActionOutcome::Handled(Task::none());
            }
            return ActionOutcome::Handled(Task::done(Message::NativeFile(
                native_file::Event::Open,
            )));
        }
        if action == Action::Execute(CommandId::Save) {
            if self.value_editor.draft.is_some() && !self.commit_attribute() {
                return ActionOutcome::Handled(Task::none());
            }
            return ActionOutcome::Handled(Task::done(Message::NativeFile(
                native_file::Event::Save,
            )));
        }
        if action == Action::Execute(CommandId::SaveAs) {
            if self.value_editor.draft.is_some() && !self.commit_attribute() {
                return ActionOutcome::Handled(Task::none());
            }
            return ActionOutcome::Handled(Task::done(Message::NativeFile(
                native_file::Event::SaveAs,
            )));
        }
        if action == Action::Execute(CommandId::Close) {
            if !self.can_start_new_or_close() {
                return ActionOutcome::Handled(Task::none());
            }
            if self.value_editor.draft.is_some() && !self.commit_attribute() {
                return ActionOutcome::Handled(Task::none());
            }
            return ActionOutcome::Handled(Task::done(Message::NativeFile(
                native_file::Event::Close,
            )));
        }
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        if action == Action::Execute(CommandId::ToggleExpanded)
            && self.shell.menu.open_menu == Some(MenuId::View)
            && !self.shell.about_open
        {
            return ActionOutcome::ToggleExpanded;
        }
        let was_about_open = self.shell.about_open;
        let opening_from_add_attribute = action == Action::Activate
            && self.shell.menu.focused_target == Some(FocusTarget::AddAttribute);
        self.shell.apply_menu_action(action);
        if self.shell.about_open && !was_about_open {
            self.table.stop_resize();
            self.table.close_row_menu();
        }
        if self.shell.attributes_open {
            self.definition_opener = Some(if opening_from_add_attribute {
                DefinitionOpener::AddAttribute
            } else {
                DefinitionOpener::EditMenu
            });
            pending = pending.chain(self.open_definitions_draft());
        }
        if self.shell.view_mode != ViewMode::Grid {
            self.table.stop_resize();
        }
        (self.sync_focus)(self.shell);
        if self.shell.about_open && !was_about_open {
            pending = pending.chain(crate::ui::components::stdwidget_dialog::focus_first(
                crate::view::about::SCOPE,
            ));
        }
        ActionOutcome::Handled(pending)
    }

    /// Interprets a menu key and delegates the resulting action or window outcome.
    pub(super) fn menu_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> ActionOutcome {
        match self.shell.menu.key_action(&key, modifiers) {
            Some(KeyAction::Action(action)) => self.handle_action(action),
            #[cfg(target_os = "windows")]
            Some(KeyAction::Window(control)) => ActionOutcome::Window(control),
            None => ActionOutcome::Handled(Task::none()),
        }
    }

    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    /// Toggles expanded shell mode and restores menu focus.
    pub(super) fn toggle_expanded(&mut self) -> bool {
        self.shell.expanded = !self.shell.expanded;
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::View));
        (self.sync_focus)(self.shell);
        self.shell.expanded
    }

    #[cfg(target_os = "windows")]
    /// Closes the menu and selects a native window control.
    pub(super) fn select_window_control(&mut self, control: crate::ui::WindowControl) {
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Window(control));
    }

    fn complete_import(&mut self, request: u64, result: Result<Vec<u8>, String>) {
        let Some(result) = self.import.complete(request, result) else {
            return;
        };
        let result = result.and_then(|wbs| {
            self.import(wbs)?;
            if self.value_editor.draft.is_some() {
                self.close_attribute_editor();
            }
            Ok(())
        });
        if let Err(error) = result {
            self.import.failed(error);
        }
    }

    #[cfg(test)]
    pub(crate) fn apply_import_result(&mut self, result: Result<Vec<u8>, String>) {
        if self.import.status != ImportStatus::Reading {
            let _ = self.import.start();
        }
        self.complete_import(self.import.active_request(), result);
    }

    #[cfg(test)]
    pub(in crate::app) fn apply_imported_wbs(
        &mut self,
        wbs: WorkBreakdownStructure,
    ) -> Result<(), String> {
        self.import(wbs)?;
        if self.value_editor.draft.is_some() {
            self.close_attribute_editor();
        }
        Ok(())
    }
}

impl Workspace for WorkspaceState {
    fn handle_menu_view(&mut self, message: stdwidget_menu_bar::Message) -> ActionOutcome {
        match message {
            stdwidget_menu_bar::Message::Action(action) => self.handle_view_action(action),
            #[cfg(target_os = "windows")]
            message => {
                if !self.permits_window_message() {
                    return ActionOutcome::Handled(Task::none());
                }
                match self.shell.update_menu(message) {
                    stdwidget_menu_bar::Outcome::None => ActionOutcome::Handled(Task::none()),
                    stdwidget_menu_bar::Outcome::WindowControl(control) => {
                        ActionOutcome::Window(control)
                    }
                    stdwidget_menu_bar::Outcome::DragWindow => ActionOutcome::DragWindow,
                }
            }
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.export.is_running() && !matches!(message, Message::Export(_)) {
                return Task::none();
            }
        }
        if self.table.is_dragging()
            && !matches!(
                &message,
                Message::Table(event) if event.is_move_event()
            )
            && !matches!(
                &message,
                Message::Tree(event) if event.is_move_event()
            )
            && !matches!(
                &message,
                Message::PointerMoved(_) | Message::PointerReleased | Message::CursorLeft
            )
        {
            return Task::none();
        }
        if self.native_file.is_active()
            && !matches!(
                &message,
                Message::NativeFile(_)
                    | Message::PollNativeFile
                    | Message::PointerMoved(_)
                    | Message::PointerReleased
                    | Message::CursorLeft
            )
        {
            return Task::none();
        }
        if self.native_file.error().is_some()
            && !matches!(
                &message,
                Message::NativeFile(_)
                    | Message::PollImport
                    | Message::PollNativeFile
                    | Message::PointerMoved(_)
                    | Message::PointerReleased
                    | Message::CursorLeft
            )
        {
            return Task::none();
        }
        if self.shell.attributes_open
            && !matches!(
                &message,
                Message::Definition(_)
                    | Message::PollImport
                    | Message::Import(_)
                    | Message::NativeFile(_)
                    | Message::PollNativeFile
                    | Message::PointerMoved(_)
                    | Message::PointerReleased
                    | Message::CursorLeft
            )
        {
            return Task::none();
        }
        if self.shell.about_open
            && !matches!(
                &message,
                Message::PollImport
                    | Message::Import(_)
                    | Message::NativeFile(_)
                    | Message::PollNativeFile
                    | Message::PointerMoved(_)
                    | Message::PointerReleased
                    | Message::CursorLeft
            )
        {
            return Task::none();
        }
        if self.modal_editor_open()
            && !matches!(
                &message,
                Message::ValueEditor(_)
                    | Message::PollImport
                    | Message::Import(_)
                    | Message::NativeFile(_)
                    | Message::PollNativeFile
                    | Message::PointerMoved(_)
                    | Message::PointerReleased
                    | Message::CursorLeft
            )
        {
            return Task::none();
        }
        match message {
            Message::OpenAddAttribute if self.value_editor.draft.is_none() => self.add_attribute(),
            Message::OpenAddAttribute => Task::none(),
            Message::Definition(event) => self.update_definitions(event),
            Message::Table(event) => self.update_table_view(event),
            Message::Tree(event) => self.update_chart(event),
            Message::ValueEditor(event) => self.update_value_editor(event),
            Message::Undo => self.undo(),
            Message::PointerMoved(position) => {
                self.table.move_cursor(wbs_table::Position {
                    x: position.x,
                    y: position.y,
                });
                self.chart.move_cursor(position);
                Task::none()
            }
            Message::PointerReleased => {
                // Releases outside the card (including over a modal) must
                // disarm the hold even when CardReleased cannot reach us.
                self.chart.cancel_press();
                self.table.stop_resize();
                if let Some(drag) = self.table.drag_presentation() {
                    return self.update(Message::Table(
                        crate::ui::components::stdwidget_wbs_table::Event::CommitMove {
                            session: drag.session,
                        },
                    ));
                }
                if self.shell.attributes_open {
                    Task::done(Message::Definition(
                        stdwidget_attribute_editor::Event::CancelDrag,
                    ))
                } else {
                    Task::none()
                }
            }
            Message::PollOrgChartHold => self.poll_chart_hold(),
            Message::CursorLeft => {
                self.chart.cancel_press();
                self.table.stop_resize();
                if self.table.is_dragging() {
                    self.cancel_workpackage_drag()
                } else if self.shell.attributes_open {
                    Task::done(Message::Definition(
                        stdwidget_attribute_editor::Event::CancelDrag,
                    ))
                } else {
                    Task::none()
                }
            }
            Message::OpenImport => {
                if let Some(task) = self.import.start() {
                    self.shell.menu.open_menu = None;
                    task.map(Message::Import)
                } else {
                    Task::none()
                }
            }
            Message::Import(import::Event::Completed(request, result)) => {
                self.complete_import(request, result);
                Task::none()
            }
            Message::PollImport => {
                if let Some((request, result)) = crate::startup::take_import_result() {
                    self.update(Message::Import(import::Event::Completed(request, result)))
                } else {
                    Task::none()
                }
            }
            Message::NativeFile(event) => self.update_native_file(event),
            #[cfg(not(target_arch = "wasm32"))]
            Message::Export(event) => self.export.update(event).map(Message::Export),
            Message::PollNativeFile => self.poll_native_file(),
        }
    }

    fn listens_for_editor_escape(&self) -> bool {
        self.value_editor.draft.is_some() || self.shell.attributes_open
    }

    fn listens_for_definition_keys(&self) -> bool {
        self.shell.attributes_open
    }

    #[cfg(target_os = "windows")]
    fn permits_window_message(&self) -> bool {
        !self.table.is_dragging()
            && !self.native_file.is_active()
            && self.native_file.error().is_none()
            && !self.shell.attributes_open
            && !self.shell.about_open
            && !self.modal_editor_open()
            && !self.export.is_running()
    }

    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String> {
        let old = self.project.definitions.clone();
        let old_wbs = self.project.wbs.clone();
        self.project.apply_definitions(definitions, removed)?;
        if self.project.wbs.is_some() {
            self.table
                .apply_definitions(&old, &self.project.definitions);
        }
        if old != self.project.definitions || old_wbs != self.project.wbs {
            self.native_file.mark_dirty();
        }
        Ok(())
    }

    fn import(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String> {
        self.project.import(wbs)?;
        self.native_file.workbook_imported();
        self.value_editor.clear_undo();
        self.chart.reset();
        self.table
            .reset(self.project.wbs.as_ref().expect("imported WBS exists"));
        self.attribute_error = None;
        self.import.succeeded();
        Ok(())
    }

    fn insert_row(&mut self, insertion: RowInsertion) -> Result<(), String> {
        self.table.close_row_menu();
        let code = self
            .table
            .selected
            .as_ref()
            .ok_or("No work package is selected.")?;
        if self.project.wbs.is_none() {
            return Err("The work breakdown is no longer available.".to_owned());
        }
        let pending = self
            .value_editor
            .draft
            .as_ref()
            .map(|editor| {
                editor
                    .canonical(&self.project.definitions)
                    .map(project_edit)
            })
            .transpose()?;
        if matches!(pending, Some(Edit::Package { .. })) {
            return Err("Finish the current editor before inserting a row.".to_owned());
        }
        self.table.selected = Some(self.project.insert_row(code, insertion, pending.as_ref())?);
        self.native_file.mark_dirty();
        Ok(())
    }

    fn save_attribute(&mut self) -> Result<(), String> {
        let editor = self
            .value_editor
            .draft
            .as_ref()
            .ok_or("No attribute editor is open.")?;
        let edit = project_edit(editor.canonical(&self.project.definitions)?);
        let before = self.project.wbs.clone();
        self.project.save_edit(&edit)?;
        if before != self.project.wbs {
            self.native_file.mark_dirty();
        }
        Ok(())
    }

    fn can_undo(&self) -> bool {
        if self.value_editor.draft.is_some() {
            self.value_editor.can_undo()
        } else {
            self.project.can_undo()
        }
    }

    fn undo(&mut self) -> Result<bool, String> {
        if self.value_editor.draft.is_some() {
            return Ok(self.value_editor.undo());
        }
        let undone = self.project.undo()?;
        if undone {
            self.native_file.mark_dirty();
        }
        Ok(undone)
    }
}

fn project_edit(editor: AttributeEditor) -> Edit {
    match editor.target {
        AttributeTarget::Existing { code, name } => Edit::Single {
            code,
            name,
            value: editor.value,
        },
        AttributeTarget::Package { code, values } => Edit::Package { code, values },
    }
}

// Native prompts historically accept modified navigation keys as well.
fn native_prompt_navigation(
    scope: &'static str,
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
) -> Task<Message> {
    use keyboard::key::Named;
    match key.as_ref() {
        keyboard::Key::Named(Named::Tab | Named::ArrowUp | Named::ArrowDown | Named::Enter) => {
            crate::ui::components::stdwidget_dialog::move_focus(
                scope,
                modifiers.shift() || matches!(key.as_ref(), keyboard::Key::Named(Named::ArrowUp)),
            )
        }
        _ => Task::none(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::project::RowInsertion;
    use crate::model::{HierarchyCode, WorkPackageSeed};
    use tree_struct::NodeBuilder;

    #[test]
    fn rejected_definition_change_preserves_project_and_table_widths() {
        let code = HierarchyCode::parse("1").unwrap();
        let root = NodeBuilder::new(WorkPackageSeed::new(code, vec!["long".into()])).build();
        let wbs = WorkBreakdownStructure::new(root, vec!["Name".into()]).unwrap();
        let mut workspace = WorkspaceState::new(ProjectState::default(), |_| {});
        workspace.import(wbs).unwrap();
        let original_wbs = workspace.project.wbs.clone();
        let original_definitions = workspace.project.definitions.clone();
        let original_widths = workspace.table.column_widths.clone();
        let mut changed = original_definitions.clone();
        changed.set_text_settings(0, None, Some(2)).unwrap();

        assert!(workspace.apply_definitions(changed, &[]).is_err());
        assert_eq!(workspace.project.wbs, original_wbs);
        assert_eq!(workspace.project.definitions, original_definitions);
        assert_eq!(workspace.table.column_widths, original_widths);
    }

    #[test]
    fn workspace_sibling_insertion_commits_pending_draft_and_selects_inserted_row() {
        let package = |code: &str, value: &str| {
            WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Root"))
                .child(NodeBuilder::new(package("1.1", "First")))
                .child(NodeBuilder::new(package("1.2", "Last")))
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut workspace = WorkspaceState::new(ProjectState::default(), |_| {});
        workspace.import(wbs).unwrap();
        let _ = workspace.select_attribute(HierarchyCode::parse("1.2").unwrap(), "Name".into());
        let _ = workspace.update_value_editor(
            crate::ui::components::stdwidget_value_editor::Event::AttributeInput("Updated".into()),
        );
        workspace.table.selected = Some(HierarchyCode::parse("1.2").unwrap());

        Workspace::insert_row(&mut workspace, RowInsertion::SiblingAfter).unwrap();

        let inserted = HierarchyCode::parse("1.3").unwrap();
        assert_eq!(workspace.table.selected.as_ref(), Some(&inserted));
        assert_eq!(
            workspace
                .project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&HierarchyCode::parse("1.2").unwrap(), "Name"),
            Some("Updated")
        );
        assert!(workspace.native_file.dirty());
        assert!(workspace.project.can_undo());
    }

    #[test]
    fn final_enter_insertion_failure_preserves_draft_and_project() {
        let code = HierarchyCode::parse("1.4294967295").unwrap();
        let package = |code: &str, value: &str| {
            WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Root"))
                .child(NodeBuilder::new(package("1.4294967295", "Last")))
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut workspace = WorkspaceState::new(ProjectState::default(), |_| {});
        workspace.import(wbs).unwrap();
        workspace.table.selected = Some(code.clone());
        let _ = workspace.select_attribute(code, "Name".into());
        let _ = workspace.update_value_editor(
            crate::ui::components::stdwidget_value_editor::Event::AttributeInput("Updated".into()),
        );
        let before = workspace.project.wbs.clone();

        let _ = workspace.save_attribute_on_enter();

        assert_eq!(workspace.project.wbs, before);
        assert_eq!(
            workspace.value_editor.draft.as_ref().unwrap().value,
            "Updated"
        );
        assert!(
            workspace
                .attribute_error
                .as_deref()
                .is_some_and(|error| error.contains("Cannot assign"))
        );
        assert!(!workspace.project.can_undo());
    }
}
