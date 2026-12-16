use super::project::{Project, ProjectState};
use crate::model::{
    AttributeDefinitions, AttributeId, CellEdit, HierarchyCode, WorkBreakdownStructure,
};
use crate::ui::components::{stdwidget_attribute_editor, stdwidget_menu_bar};
use crate::ui::menu::MenuBar;
use crate::ui::{Action, CommandId, FocusTarget, ImportStatus, MenuId, ShellState, ViewMode};
use crate::view::wbs_table::{self, WbsTable};
use crate::view::{org_chart, value_editor};
use iced::{Task, keyboard};

#[derive(Debug, Clone)]
pub(crate) enum Message {
    OpenAddAttribute,
    Definition(stdwidget_attribute_editor::Event),
    Table(crate::ui::components::stdwidget_wbs_table::Event),
    Tree(org_chart::Event),
    ValueEditor(value_editor::Event),
    Undo,
    PointerMoved(iced::Point),
    PointerReleased,
    OpenImport,
    #[cfg(not(target_arch = "wasm32"))]
    ImportSelected(Result<Vec<u8>, String>),
    PollImport,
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

#[derive(Debug, Clone)]
pub(crate) enum AttributeTarget {
    Existing {
        code: HierarchyCode,
        name: String,
    },
    Package {
        code: HierarchyCode,
        values: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct AttributeEditor {
    pub(crate) target: AttributeTarget,
    pub(crate) value: String,
}

pub(crate) struct WorkspaceState {
    pub(crate) shell: ShellState,
    pub(super) sync_focus: fn(ShellState),
    pub(crate) project: ProjectState,
    pub(crate) definitions_draft: Option<stdwidget_attribute_editor::State>,
    pub(crate) import_status: ImportStatus,
    pub(crate) import_error: Option<String>,
    pub(crate) attribute_editor: Option<AttributeEditor>,
    pub(crate) attribute_error: Option<String>,
    pub(crate) table: wbs_table::State,
    pub(super) draft_undo: Vec<String>,
}

pub(super) trait Workspace {
    fn update(&mut self, message: Message) -> Task<Message>;
    fn handle_menu_view(&mut self, message: stdwidget_menu_bar::Message) -> ActionOutcome;
    fn listens_for_editor_escape(&self) -> bool;
    fn listens_for_definition_keys(&self) -> bool;
    #[cfg(target_os = "windows")]
    fn permits_window_message(&self) -> bool;
    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String>;
    fn import(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String>;
    fn insert_row(&mut self, parent: bool) -> Result<(), String>;
    fn save_attribute(&mut self) -> Result<(), String>;
    fn can_undo(&self) -> bool;
    fn undo(&mut self) -> Result<bool, String>;
}

impl WorkspaceState {
    pub(super) fn new(project: ProjectState, sync_focus: fn(ShellState)) -> Self {
        Self {
            shell: ShellState::default(),
            sync_focus,
            project,
            definitions_draft: None,
            import_status: ImportStatus::Idle,
            import_error: None,
            attribute_editor: None,
            attribute_error: None,
            table: wbs_table::State::default(),
            draft_undo: Vec::new(),
        }
    }

    pub(super) fn handle_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> ActionOutcome {
        use keyboard::{Key, key::Named};
        if self.shell.attributes_open {
            let confirming = self
                .definitions_draft
                .as_ref()
                .is_some_and(stdwidget_attribute_editor::State::confirming_removal);
            let event = if confirming {
                match key.as_ref() {
                    Key::Named(Named::Escape) => {
                        Some(stdwidget_attribute_editor::Event::CancelRemove)
                    }
                    Key::Named(Named::Enter) => {
                        Some(stdwidget_attribute_editor::Event::ConfirmRemove)
                    }
                    _ => None,
                }
            } else {
                match key.as_ref() {
                    Key::Named(Named::Escape) => Some(stdwidget_attribute_editor::Event::Cancel),
                    Key::Named(Named::ArrowUp) if modifiers.control() && modifiers.shift() => {
                        Some(stdwidget_attribute_editor::Event::Reorder(true))
                    }
                    Key::Named(Named::ArrowDown) if modifiers.control() && modifiers.shift() => {
                        Some(stdwidget_attribute_editor::Event::Reorder(false))
                    }
                    Key::Named(Named::ArrowUp) if modifiers.control() => {
                        Some(stdwidget_attribute_editor::Event::Move(true))
                    }
                    Key::Named(Named::ArrowDown) if modifiers.control() => {
                        Some(stdwidget_attribute_editor::Event::Move(false))
                    }
                    Key::Character("i" | "I") if modifiers.control() => {
                        Some(stdwidget_attribute_editor::Event::Insert)
                    }
                    Key::Character("d" | "D") if modifiers.control() => {
                        Some(stdwidget_attribute_editor::Event::Remove)
                    }
                    Key::Named(Named::F4) => Some(stdwidget_attribute_editor::Event::Remove),
                    Key::Named(Named::F2) => Some(stdwidget_attribute_editor::Event::Insert),
                    Key::Named(Named::Enter) if modifiers.control() => {
                        Some(stdwidget_attribute_editor::Event::Save)
                    }
                    Key::Named(Named::F9) => Some(stdwidget_attribute_editor::Event::Save),
                    Key::Named(Named::Tab) => {
                        Some(stdwidget_attribute_editor::Event::Move(modifiers.shift()))
                    }
                    _ => None,
                }
            };
            return ActionOutcome::Handled(match event {
                Some(event) => self.update(Message::Definition(event)),
                None => Task::none(),
            });
        }
        if self.table.context_menu.is_some() && key == Key::Named(Named::Escape) {
            self.table.context_menu = None;
            return ActionOutcome::Handled(Task::none());
        }
        if super::events::is_undo_shortcut(&key, modifiers) {
            return ActionOutcome::Handled(self.update(Message::Undo));
        }
        if self.shell.menu.open_menu.is_some() && self.inline_editor_open() {
            return self.menu_key(key, modifiers);
        }
        if self.attribute_editor.is_some() {
            return ActionOutcome::Handled(self.editor_key(key, modifiers));
        }
        self.menu_key(key, modifiers)
    }

    pub(super) fn handle_view_action(&mut self, action: Action) -> ActionOutcome {
        if self.modal_editor_open() {
            ActionOutcome::Handled(Task::none())
        } else {
            self.handle_action(action)
        }
    }

    pub(super) fn handle_action(&mut self, action: Action) -> ActionOutcome {
        if action == Action::FocusLeft {
            self.table.stop_resize();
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
        let mut pending = Task::none();
        if action == Action::Execute(CommandId::Attributes)
            && self.shell.menu.open_menu == Some(MenuId::Edit)
            && self.import_status == ImportStatus::Reading
        {
            self.attribute_error = Some("Wait for the workbook import to finish.".to_owned());
            return ActionOutcome::Handled(Task::none());
        }
        if action == Action::Execute(CommandId::Attributes)
            && self.shell.menu.open_menu == Some(MenuId::Edit)
            && self.inline_editor_open()
        {
            pending = self.save_attribute();
            if self.attribute_editor.is_some() {
                return ActionOutcome::Handled(iced::widget::operation::focus("attribute-editor"));
            }
        }
        if action == Action::Execute(CommandId::Undo)
            && self.shell.menu.open_menu == Some(MenuId::Edit)
        {
            self.shell.menu.close_menu();
            let editing = self.inline_editor_open();
            let undo = self.update(Message::Undo);
            return ActionOutcome::Handled(if editing {
                undo.chain(iced::widget::operation::focus("attribute-editor"))
            } else {
                undo
            });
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
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        if action == Action::Execute(CommandId::ToggleExpanded)
            && self.shell.menu.open_menu == Some(MenuId::View)
            && !self.shell.about_open
        {
            return ActionOutcome::ToggleExpanded;
        }
        self.shell.apply_menu_action(action);
        if self.shell.attributes_open {
            self.definitions_draft = Some(stdwidget_attribute_editor::State::new(
                &self.project.definitions,
            ));
            crate::startup::sync_attribute_editor(true);
            self.table.stop_resize();
            self.table.context_menu = None;
        }
        if self.shell.view_mode != ViewMode::Grid {
            self.table.stop_resize();
        }
        (self.sync_focus)(self.shell);
        ActionOutcome::Handled(pending)
    }

    pub(super) fn menu_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> ActionOutcome {
        if modifiers.control() || modifiers.alt() || modifiers.logo() {
            return ActionOutcome::Handled(Task::none());
        }
        use keyboard::{Key, key::Named};
        let action = match key.as_ref() {
            Key::Named(Named::Tab) => Action::Tab(modifiers.shift()),
            Key::Named(Named::ArrowLeft) => Action::MoveMenu(true),
            Key::Named(Named::ArrowRight) => Action::MoveMenu(false),
            Key::Named(Named::ArrowUp) => Action::MoveCommand(true),
            Key::Named(Named::ArrowDown) => Action::MoveCommand(false),
            Key::Named(Named::Enter | Named::Space) | Key::Character(" ") => {
                #[cfg(target_os = "windows")]
                if let Some(FocusTarget::Window(control)) = self.shell.menu.focused_target {
                    return ActionOutcome::Window(control);
                }
                Action::Activate
            }
            Key::Named(Named::Escape) => Action::Escape,
            _ => return ActionOutcome::Handled(Task::none()),
        };
        self.handle_action(action)
    }

    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    pub(super) fn toggle_expanded(&mut self) -> bool {
        self.shell.expanded = !self.shell.expanded;
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::View));
        (self.sync_focus)(self.shell);
        self.shell.expanded
    }

    #[cfg(target_os = "windows")]
    pub(super) fn select_window_control(&mut self, control: crate::ui::WindowControl) {
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Window(control));
    }

    fn apply_pending_edit(
        &self,
        candidate: &mut WorkBreakdownStructure,
    ) -> Result<Vec<CellEdit>, String> {
        let Some(editor) = &self.attribute_editor else {
            return Ok(Vec::new());
        };
        let editor = canonical_editor(editor, &self.project.definitions)?;
        let AttributeTarget::Existing { code, name } = &editor.target else {
            return Err("Finish the current editor before inserting a row.".to_owned());
        };
        let mut changes = editor_changes(&editor, candidate);
        candidate
            .set_attribute(code, name, editor.value.clone())
            .map_err(|error| error.to_string())?;
        normalize_history_changes(&mut changes, candidate);
        Ok(changes)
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
        if self.shell.attributes_open
            && !matches!(
                &message,
                Message::Definition(_)
                    | Message::PollImport
                    | Message::PointerMoved(_)
                    | Message::PointerReleased
            )
        {
            return Task::none();
        }
        match message {
            Message::OpenAddAttribute if self.attribute_editor.is_none() => self.add_attribute(),
            Message::OpenAddAttribute => Task::none(),
            Message::Definition(event) => self.update_definitions(event),
            Message::Table(event) => self.update_table_view(event),
            Message::Tree(org_chart::Event::EditPackage(id)) => self.edit_package_by_id(id),
            Message::ValueEditor(event) => match event {
                value_editor::Event::AttributeInput(value) => {
                    self.update_attribute_input(value);
                    Task::none()
                }
                value_editor::Event::PackageInput {
                    attribute_id,
                    value,
                } => self.update_package_input(attribute_id, value),
                value_editor::Event::Save => self.save_attribute(),
                value_editor::Event::Cancel => {
                    self.close_attribute_editor();
                    Task::none()
                }
            },
            Message::Undo => self.undo(),
            Message::PointerMoved(position) => {
                self.table.move_cursor(wbs_table::Position {
                    x: position.x,
                    y: position.y,
                });
                Task::none()
            }
            Message::PointerReleased => {
                self.table.stop_resize();
                if self.shell.attributes_open {
                    Task::done(Message::Definition(
                        stdwidget_attribute_editor::Event::CancelDrag,
                    ))
                } else {
                    Task::none()
                }
            }
            Message::OpenImport => self.open_import(),
            #[cfg(not(target_arch = "wasm32"))]
            Message::ImportSelected(result) => {
                self.apply_import_result(result);
                Task::none()
            }
            Message::PollImport => {
                if let Some(result) = crate::startup::take_import_result() {
                    self.apply_import_result(result);
                }
                Task::none()
            }
        }
    }

    fn listens_for_editor_escape(&self) -> bool {
        self.attribute_editor.is_some() || self.shell.attributes_open
    }

    fn listens_for_definition_keys(&self) -> bool {
        self.shell.attributes_open
    }

    #[cfg(target_os = "windows")]
    fn permits_window_message(&self) -> bool {
        !self.shell.attributes_open
    }

    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String> {
        let old = self.project.definitions.clone();
        self.project.apply_definitions(definitions, removed)?;
        if self.project.wbs.is_some() {
            self.table
                .apply_definitions(&old, &self.project.definitions);
        }
        Ok(())
    }

    fn import(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String> {
        self.project.import(wbs)?;
        self.draft_undo.clear();
        self.table
            .reset(self.project.wbs.as_ref().expect("imported WBS exists"));
        self.attribute_error = None;
        self.import_status = ImportStatus::Imported;
        self.import_error = None;
        Ok(())
    }

    fn insert_row(&mut self, parent: bool) -> Result<(), String> {
        self.table.context_menu = None;
        let code = self
            .table
            .selected
            .as_ref()
            .ok_or("No work package is selected.")?;
        let mut candidate = self
            .project
            .wbs
            .clone()
            .ok_or("The work breakdown is no longer available.")?;
        let changes = self.apply_pending_edit(&mut candidate)?;
        let insertion = if parent {
            candidate.insert_parent(code)
        } else {
            candidate.insert_first_child(code)
        }
        .map_err(|error| error.to_string())?;
        self.project.wbs = Some(candidate);
        self.project.undo_history.record(changes);
        self.project
            .undo_history
            .remap_codes(&insertion.changed_codes);
        self.table.selected = Some(insertion.inserted_code);
        Ok(())
    }

    fn save_attribute(&mut self) -> Result<(), String> {
        let editor = self
            .attribute_editor
            .as_ref()
            .ok_or("No attribute editor is open.")?;
        let editor = canonical_editor(editor, &self.project.definitions)?;
        let wbs = self
            .project
            .wbs
            .as_mut()
            .ok_or("The work breakdown is no longer available.")?;
        let mut changes = editor_changes(&editor, wbs);
        match &editor.target {
            AttributeTarget::Existing { code, name } => {
                wbs.set_attribute(code, name, editor.value.clone())
            }
            AttributeTarget::Package { code, values } => wbs.set_attributes(code, values.clone()),
        }
        .map_err(|error| error.to_string())?;
        normalize_history_changes(&mut changes, wbs);
        self.project.undo_history.record(changes);
        Ok(())
    }

    fn can_undo(&self) -> bool {
        match &self.attribute_editor {
            Some(editor) => {
                matches!(editor.target, AttributeTarget::Existing { .. })
                    && !self.draft_undo.is_empty()
            }
            None => self.project.undo_history.can_undo(),
        }
    }

    fn undo(&mut self) -> Result<bool, String> {
        if let Some(editor) = &mut self.attribute_editor {
            if let Some(previous) = self.draft_undo.pop() {
                editor.value = previous;
                return Ok(true);
            }
            return Ok(false);
        }
        if !self.project.undo_history.can_undo() {
            return Ok(false);
        }
        let wbs = self
            .project
            .wbs
            .as_mut()
            .ok_or("The work breakdown is no longer available.")?;
        self.project
            .undo_history
            .undo(wbs)
            .map_err(|error| error.to_string())?;
        Ok(true)
    }
}

fn canonical_editor(
    editor: &AttributeEditor,
    definitions: &AttributeDefinitions,
) -> Result<AttributeEditor, String> {
    let mut editor = editor.clone();
    match &mut editor.target {
        AttributeTarget::Existing { name, .. } => {
            let definition = definitions
                .as_slice()
                .iter()
                .find(|definition| definition.name == *name)
                .ok_or_else(|| format!("Attribute '{name}' is no longer available."))?;
            editor.value = crate::ui::number_locale::parse(&definition.kind, &editor.value)
                .map_err(|error| format!("'{name}': {error}"))?;
        }
        AttributeTarget::Package { values, .. } => {
            if values.len() != definitions.as_slice().len() {
                return Err("The package attribute fields are no longer available.".to_owned());
            }
            for (definition, value) in definitions.as_slice().iter().zip(values.iter_mut()) {
                *value = crate::ui::number_locale::parse(&definition.kind, value)
                    .map_err(|error| format!("'{}': {error}", definition.name))?;
            }
        }
    }
    Ok(editor)
}

fn editor_changes(editor: &AttributeEditor, wbs: &WorkBreakdownStructure) -> Vec<CellEdit> {
    let (code, values) = match &editor.target {
        AttributeTarget::Existing { code, name } => {
            return wbs
                .definitions()
                .as_slice()
                .iter()
                .find(|definition| definition.name == *name)
                .and_then(|definition| {
                    wbs.attribute_by_id(code, definition.id)
                        .filter(|old| *old != editor.value)
                        .map(|old| {
                            vec![CellEdit {
                                code: code.clone(),
                                attribute_id: definition.id,
                                before: old.to_owned(),
                                after: editor.value.clone(),
                            }]
                        })
                })
                .unwrap_or_default();
        }

        AttributeTarget::Package { code, values } => (code, values),
    };
    wbs.definitions()
        .as_slice()
        .iter()
        .zip(values)
        .filter_map(|(definition, after)| {
            wbs.attribute_by_id(code, definition.id)
                .filter(|before| *before != after)
                .map(|before| CellEdit {
                    code: code.clone(),
                    attribute_id: definition.id,
                    before: before.to_owned(),
                    after: after.clone(),
                })
        })
        .collect()
}

fn normalize_history_changes(changes: &mut Vec<CellEdit>, wbs: &WorkBreakdownStructure) {
    for edit in changes.iter_mut() {
        edit.after = wbs
            .attribute_by_id(&edit.code, edit.attribute_id)
            .expect("successfully saved attribute exists")
            .to_owned();
    }
    changes.retain(|edit| edit.before != edit.after);
}

#[cfg(test)]
mod tests {
    use super::*;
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
        changed
            .set_text_settings(0, None, Some(2), "".into())
            .unwrap();

        assert!(workspace.apply_definitions(changed, &[]).is_err());
        assert_eq!(workspace.project.wbs, original_wbs);
        assert_eq!(workspace.project.definitions, original_definitions);
        assert_eq!(workspace.table.column_widths, original_widths);
    }
}
