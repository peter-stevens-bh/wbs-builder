use crate::import::parse_xls;
use crate::model::{
    AttributeDefinitions, CellEdit, EditHistory, HierarchyCode, WorkBreakdownStructure,
};
#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::components::stdwidget_attribute_editor as definitions_editor;
use crate::ui::{Action, CommandId, FocusTarget, ImportStatus, MenuId, ShellState, ViewMode};
use crate::view::wbs_table;
use iced::{Event, Subscription, Task, keyboard, mouse, window};
use std::time::Duration;

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Event(Event, window::Id),
    Action(Action),
    FirstFrame,
    OpenImport,
    #[cfg(not(target_arch = "wasm32"))]
    ImportSelected(Result<Vec<u8>, String>),
    PollImport,
    OpenAddAttribute,
    Definition(definitions_editor::Event),
    EditAttribute {
        code: HierarchyCode,
        name: String,
    },
    CellInput {
        code: HierarchyCode,
        name: String,
        value: String,
    },
    ToggleAttribute {
        code: HierarchyCode,
        name: String,
        value: bool,
    },
    AttributeInput(String),
    EditPackage(HierarchyCode),
    PackageInput {
        index: usize,
        value: String,
    },
    SaveAttribute,
    CancelAttribute,
    Undo,
    StartColumnResize(usize),
    OpenRowMenu(HierarchyCode),
    DismissRowMenu,
    InsertParent,
    InsertChild,
    #[cfg(target_os = "windows")]
    WindowControl(WindowControl),
    #[cfg(target_os = "windows")]
    DragWindow,
    #[cfg(target_os = "windows")]
    ResizeWindow(window::Direction),
    #[cfg(target_os = "windows")]
    MaximizedChanged(bool),
    #[cfg(target_os = "windows")]
    WindowIdentified(Option<window::Id>),
}

impl From<wbs_table::RowMenuAction> for Message {
    fn from(action: wbs_table::RowMenuAction) -> Self {
        match action {
            wbs_table::RowMenuAction::NewParent => Self::InsertParent,
            wbs_table::RowMenuAction::AddChild => Self::InsertChild,
        }
    }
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

pub(crate) struct App {
    pub(crate) shell: ShellState,
    frame_seen: bool,
    on_ready: fn(),
    sync_focus: fn(ShellState),
    pub(crate) wbs: Option<WorkBreakdownStructure>,
    pub(crate) definitions: AttributeDefinitions,
    pub(crate) definitions_draft: Option<definitions_editor::State>,
    pub(crate) import_status: ImportStatus,
    pub(crate) import_error: Option<String>,
    pub(crate) attribute_editor: Option<AttributeEditor>,
    pub(crate) attribute_error: Option<String>,
    pub(crate) table: wbs_table::State,
    draft_undo: Vec<String>,
    undo_history: EditHistory,
    #[cfg(target_os = "windows")]
    window_id: Option<window::Id>,
    #[cfg(target_os = "windows")]
    pub(crate) maximized: bool,
}

impl App {
    pub(crate) fn new(on_ready: fn(), sync_focus: fn(ShellState)) -> Self {
        Self {
            shell: ShellState::default(),
            frame_seen: false,
            on_ready,
            sync_focus,
            wbs: None,
            definitions: AttributeDefinitions::default(),
            definitions_draft: None,
            import_status: ImportStatus::Idle,
            import_error: None,
            attribute_editor: None,
            attribute_error: None,
            table: wbs_table::State::default(),
            draft_undo: Vec::new(),
            undo_history: EditHistory::default(),
            #[cfg(target_os = "windows")]
            window_id: None,
            #[cfg(target_os = "windows")]
            maximized: false,
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        if self.shell.attributes_open
            && !matches!(
                &message,
                Message::Definition(_)
                    | Message::Event(..)
                    | Message::Action(_)
                    | Message::Undo
                    | Message::PollImport
                    | Message::FirstFrame
            )
        {
            return Task::none();
        }
        match message {
            Message::Event(event, id) => self.handle_event(event, id),
            Message::StartColumnResize(index) => self.start_column_resize(index),
            Message::OpenRowMenu(code) => self.open_row_menu(code),
            Message::DismissRowMenu => {
                self.table.context_menu = None;
                Task::none()
            }
            Message::InsertParent => self.insert_row(true),
            Message::InsertChild => self.insert_row(false),
            Message::EditPackage(code) => self.edit_package(code),
            Message::PackageInput { index, value } => self.update_package_input(index, value),
            Message::OpenAddAttribute if self.attribute_editor.is_none() => self.add_attribute(),
            Message::OpenAddAttribute => Task::none(),
            Message::Definition(event) => self.update_definitions(event),
            Message::EditAttribute { code, name } => self.select_attribute(code, name),
            Message::CellInput { code, name, value } => {
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    self.update_attribute_input(value)
                } else {
                    focus
                }
            }
            Message::ToggleAttribute { code, name, value } => {
                let focus = self.select_attribute(code.clone(), name.clone());
                if self.editing_attribute(&code, &name) {
                    let _ = self.update_attribute_input(if value { "Yes" } else { "No" }.into());
                    self.save_attribute()
                } else {
                    focus
                }
            }
            Message::AttributeInput(value) => self.update_attribute_input(value),
            Message::SaveAttribute => self.save_attribute(),
            Message::Undo if self.shell.attributes_open => Task::none(),
            Message::Undo => self.undo(),
            Message::CancelAttribute => {
                self.close_attribute_editor();
                Task::none()
            }
            Message::Action(_) if self.modal_editor_open() => Task::none(),
            Message::Action(action) => self.handle_action(action),
            #[cfg(target_os = "windows")]
            Message::WindowControl(control) => self.control_window(control),
            #[cfg(target_os = "windows")]
            Message::DragWindow => self.window_action(window::drag),
            #[cfg(target_os = "windows")]
            Message::ResizeWindow(direction) => {
                self.window_action(|id| window::drag_resize(id, direction))
            }
            #[cfg(target_os = "windows")]
            Message::MaximizedChanged(maximized) => {
                self.maximized = maximized;
                Task::none()
            }
            #[cfg(target_os = "windows")]
            Message::WindowIdentified(id) => {
                if id.is_none() {
                    eprintln!("Cannot identify the application window.");
                }
                self.window_id = id;
                Task::none()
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
            Message::FirstFrame => self.first_frame(),
        }
    }

    fn handle_event(&mut self, event: Event, id: window::Id) -> Task<Message> {
        #[cfg(target_os = "windows")]
        {
            self.window_id = Some(id);
        }
        #[cfg(not(target_os = "windows"))]
        let _ = id;
        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                self.table.move_cursor(wbs_table::Position {
                    x: position.x,
                    y: position.y,
                });
                Task::none()
            }
            Event::Mouse(
                mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft,
            ) => {
                self.table.stop_resize();
                if self.shell.attributes_open {
                    Task::done(Message::Definition(definitions_editor::Event::CancelDrag))
                } else {
                    Task::none()
                }
            }
            #[cfg(target_os = "windows")]
            Event::Window(window::Event::Opened { .. } | window::Event::Resized(_)) => {
                window::is_maximized(id).map(Message::MaximizedChanged)
            }
            Event::Window(window::Event::Focused) => {
                self.handle_action(Action::FocusEntered(crate::startup::entry_reverse()))
            }
            Event::Window(window::Event::Unfocused) => {
                self.table.stop_resize();
                self.handle_action(Action::FocusLeft)
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                self.handle_key(key, modifiers)
            }
            _ => Task::none(),
        }
    }

    fn handle_key(&mut self, key: keyboard::Key, modifiers: keyboard::Modifiers) -> Task<Message> {
        if self.shell.attributes_open {
            if self
                .definitions_draft
                .as_ref()
                .is_some_and(definitions_editor::State::confirming_removal)
            {
                return match key.as_ref() {
                    keyboard::Key::Named(keyboard::key::Named::Escape) => {
                        self.update_definitions(definitions_editor::Event::CancelRemove)
                    }
                    keyboard::Key::Named(keyboard::key::Named::Enter) => {
                        self.update_definitions(definitions_editor::Event::ConfirmRemove)
                    }
                    _ => Task::none(),
                };
            }
            return match key.as_ref() {
                keyboard::Key::Named(keyboard::key::Named::Escape) => {
                    self.update_definitions(definitions_editor::Event::Cancel)
                }
                keyboard::Key::Named(keyboard::key::Named::ArrowUp)
                    if modifiers.control() && modifiers.shift() =>
                {
                    self.update_definitions(definitions_editor::Event::Reorder(true))
                }
                keyboard::Key::Named(keyboard::key::Named::ArrowDown)
                    if modifiers.control() && modifiers.shift() =>
                {
                    self.update_definitions(definitions_editor::Event::Reorder(false))
                }
                keyboard::Key::Named(keyboard::key::Named::ArrowUp) if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Move(true))
                }
                keyboard::Key::Named(keyboard::key::Named::ArrowDown) if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Move(false))
                }
                keyboard::Key::Character("i" | "I") if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Insert)
                }
                keyboard::Key::Character("d" | "D") if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Remove)
                }
                keyboard::Key::Named(keyboard::key::Named::F4) => {
                    self.update_definitions(definitions_editor::Event::Remove)
                }
                keyboard::Key::Named(keyboard::key::Named::F2) => {
                    self.update_definitions(definitions_editor::Event::Insert)
                }
                keyboard::Key::Named(keyboard::key::Named::Enter) if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Save)
                }
                keyboard::Key::Named(keyboard::key::Named::F9) => {
                    self.update_definitions(definitions_editor::Event::Save)
                }
                keyboard::Key::Named(keyboard::key::Named::Tab) => {
                    self.update_definitions(definitions_editor::Event::Move(modifiers.shift()))
                }
                _ => Task::none(),
            };
        }
        if self.table.context_menu.is_some()
            && key == keyboard::Key::Named(keyboard::key::Named::Escape)
        {
            self.table.context_menu = None;
            return Task::none();
        }
        if is_undo_shortcut(&key, modifiers) {
            return self.update(Message::Undo);
        }
        if self.shell.open_menu.is_some() && self.inline_editor_open() {
            return self.menu_key(key, modifiers);
        }
        if self.attribute_editor.is_some() {
            return self.editor_key(key, modifiers);
        }
        self.menu_key(key, modifiers)
    }

    fn menu_key(&mut self, key: keyboard::Key, modifiers: keyboard::Modifiers) -> Task<Message> {
        if modifiers.control() || modifiers.alt() || modifiers.logo() {
            return Task::none();
        }
        use keyboard::{Key, key::Named};
        let action = match key.as_ref() {
            Key::Named(Named::Tab) => Some(Action::Tab(modifiers.shift())),
            Key::Named(Named::ArrowLeft) => Some(Action::MoveMenu(true)),
            Key::Named(Named::ArrowRight) => Some(Action::MoveMenu(false)),
            Key::Named(Named::ArrowUp) => Some(Action::MoveCommand(true)),
            Key::Named(Named::ArrowDown) => Some(Action::MoveCommand(false)),
            Key::Named(Named::Enter | Named::Space) | Key::Character(" ") => {
                #[cfg(target_os = "windows")]
                if let Some(FocusTarget::Window(control)) = self.shell.focused_target {
                    return self.control_window(control);
                }
                Some(Action::Activate)
            }
            Key::Named(Named::Escape) => Some(Action::Escape),
            _ => None,
        };
        match action {
            Some(action) => self.handle_action(action),
            None => Task::none(),
        }
    }

    fn handle_action(&mut self, action: Action) -> Task<Message> {
        if self.shell.attributes_open {
            reduce(&mut self.shell, action);
            if !self.shell.attributes_open {
                self.definitions_draft = None;
                crate::startup::sync_attribute_editor(false);
            }
            (self.sync_focus)(self.shell);
            return Task::none();
        }
        let action = if action == Action::Activate
            && let Some(FocusTarget::Command(command)) = self.shell.focused_target
            && self.shell.open_menu.is_some()
        {
            Action::Execute(command)
        } else {
            action
        };
        let mut pending = Task::none();
        if action == Action::Execute(CommandId::Attributes)
            && self.shell.open_menu == Some(MenuId::Edit)
            && self.import_status == ImportStatus::Reading
        {
            self.attribute_error = Some("Wait for the workbook import to finish.".to_owned());
            return Task::none();
        }
        if action == Action::Execute(CommandId::Attributes)
            && self.shell.open_menu == Some(MenuId::Edit)
            && self.inline_editor_open()
        {
            pending = self.save_attribute();
            if self.attribute_editor.is_some() {
                return iced::widget::operation::focus("attribute-editor");
            }
        }
        if action == Action::Execute(CommandId::Undo) && self.shell.open_menu == Some(MenuId::Edit)
        {
            close_menu(&mut self.shell);
            let editing = self.inline_editor_open();
            let undo = self.undo();
            return if editing {
                undo.chain(iced::widget::operation::focus("attribute-editor"))
            } else {
                undo
            };
        }
        if action == Action::Execute(CommandId::ToggleTree)
            && self.shell.open_menu == Some(MenuId::View)
            && self.inline_editor_open()
        {
            let _ = self.save_attribute();
            if self.attribute_editor.is_some() {
                return Task::none();
            }
        }
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        let action = if action == Action::Activate
            && self.shell.focused_target == Some(FocusTarget::Command(CommandId::ToggleExpanded))
            && self.shell.open_menu == Some(MenuId::View)
        {
            Action::Execute(CommandId::ToggleExpanded)
        } else {
            action
        };
        if action == Action::Execute(CommandId::Import) {
            return Task::done(Message::OpenImport);
        }
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        if action == Action::Execute(CommandId::ToggleExpanded)
            && self.shell.open_menu == Some(MenuId::View)
            && !self.shell.about_open
        {
            return self.toggle_expanded();
        }
        reduce(&mut self.shell, action);
        if self.shell.attributes_open {
            self.definitions_draft = Some(definitions_editor::State::new(&self.definitions));
            crate::startup::sync_attribute_editor(true);
            self.table.stop_resize();
            self.table.context_menu = None;
        }
        if self.shell.view_mode != ViewMode::Grid {
            self.table.stop_resize();
        }
        (self.sync_focus)(self.shell);
        pending
    }

    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    fn toggle_expanded(&mut self) -> Task<Message> {
        #[cfg(target_os = "windows")]
        let Some(id) = self.window_id else {
            eprintln!("Cannot change title bar: the window is not available.");
            return Task::none();
        };
        self.shell.expanded = !self.shell.expanded;
        self.shell.open_menu = None;
        self.shell.focused_target = Some(FocusTarget::Menu(MenuId::View));
        (self.sync_focus)(self.shell);
        #[cfg(target_os = "windows")]
        {
            let min_size = self.shell.expanded.then_some(iced::Size::new(520.0, 320.0));
            window::toggle_decorations(id).chain(window::set_min_size(id, min_size))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Task::none()
        }
    }

    #[cfg(target_os = "windows")]
    fn control_window(&mut self, control: WindowControl) -> Task<Message> {
        self.shell.open_menu = None;
        self.shell.focused_target = Some(FocusTarget::Window(control));
        self.window_action(|id| match control {
            WindowControl::Minimize => window::minimize(id, true),
            WindowControl::Maximize => window::toggle_maximize(id),
            WindowControl::Close => window::close(id),
        })
    }

    fn open_import(&mut self) -> Task<Message> {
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

    fn first_frame(&mut self) -> Task<Message> {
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
    fn window_action(&self, action: impl FnOnce(window::Id) -> Task<Message>) -> Task<Message> {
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

    fn apply_imported_wbs(&mut self, mut wbs: WorkBreakdownStructure) -> Result<(), String> {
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

    fn start_column_resize(&mut self, index: usize) -> Task<Message> {
        if self.shell.view_mode != ViewMode::Grid
            || self.shell.open_menu.is_some()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.modal_editor_open()
        {
            return Task::none();
        }
        let save = if self.inline_editor_open() {
            let save = self.save_attribute();
            if self.attribute_editor.is_some() {
                return save;
            }
            save
        } else {
            Task::none()
        };
        if let Err(error) = self.table.start_resize(index) {
            self.attribute_error = Some(error.to_owned());
        }
        save
    }

    fn open_row_menu(&mut self, code: HierarchyCode) -> Task<Message> {
        if self.modal_editor_open() || self.shell.about_open || self.shell.attributes_open {
            return Task::none();
        }
        if self.wbs.as_ref().and_then(|wbs| wbs.node(&code)).is_none() {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        }
        let Some(position) = self.table.cursor_position() else {
            self.attribute_error = Some("The pointer position is not available.".to_owned());
            return Task::none();
        };
        self.table.stop_resize();
        self.table.selected = Some(code);
        self.table.context_menu = Some(position);
        self.shell.open_menu = None;
        self.attribute_error = None;
        Task::none()
    }

    fn insert_row(&mut self, parent: bool) -> Task<Message> {
        self.table.context_menu = None;
        let Some(code) = self.table.selected.clone() else {
            self.attribute_error = Some("No work package is selected.".to_owned());
            return Task::none();
        };
        let Some(mut candidate) = self.wbs.clone() else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let changes = match self.apply_pending_edit(&mut candidate) {
            Ok(changes) => changes,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        let insertion = if parent {
            candidate.insert_parent(&code)
        } else {
            candidate.insert_first_child(&code)
        };
        match insertion {
            Ok(result) => {
                self.wbs = Some(candidate);
                self.undo_history.record(changes);
                self.undo_history.remap_codes(&result.changed_codes);
                self.table.selected = Some(result.inserted_code);
                if self.inline_editor_open() {
                    self.close_attribute_editor();
                }
                self.attribute_error = None;
            }
            Err(error) => self.attribute_error = Some(error.to_string()),
        }
        Task::none()
    }

    fn apply_pending_edit(
        &self,
        candidate: &mut WorkBreakdownStructure,
    ) -> Result<Vec<CellEdit>, String> {
        let Some(editor) = &self.attribute_editor else {
            return Ok(Vec::new());
        };
        let editor = canonical_editor(editor, &self.definitions)?;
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

    fn edit_package(&mut self, code: HierarchyCode) -> Task<Message> {
        let Some(wbs) = self.wbs.as_ref() else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let Some(node) = wbs.node(&code) else {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        };
        let values = wbs
            .definitions()
            .as_slice()
            .iter()
            .zip(wbs.ordered_values(&node.content))
            .map(|(definition, value)| {
                crate::ui::number_locale::display(definition.kind, &value)
                    .map_err(|error| format!("'{}': {error}", definition.name))
            })
            .collect::<Result<Vec<_>, _>>();
        let values = match values {
            Ok(values) => values,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        self.open_attribute_editor(AttributeEditor {
            target: AttributeTarget::Package { code, values },
            value: String::new(),
        })
    }

    fn update_package_input(&mut self, index: usize, value: String) -> Task<Message> {
        if let Some(AttributeEditor {
            target: AttributeTarget::Package { values, .. },
            ..
        }) = &mut self.attribute_editor
            && let Some(field) = values.get_mut(index)
        {
            *field = value;
            self.attribute_error = None;
        } else {
            self.attribute_error = Some("The package attribute field is not available.".to_owned());
        }
        Task::none()
    }

    fn add_attribute(&mut self) -> Task<Message> {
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

    fn update_definitions(&mut self, event: definitions_editor::Event) -> Task<Message> {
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

    fn select_attribute(&mut self, code: HierarchyCode, name: String) -> Task<Message> {
        if let Some(editor) = &self.attribute_editor {
            match &editor.target {
                AttributeTarget::Existing {
                    code: current,
                    name: field,
                } if *current == code && *field == name => return Task::none(),
                AttributeTarget::Existing { .. } => {
                    let _ = self.save_attribute();
                    if self.attribute_editor.is_some() {
                        return iced::widget::operation::focus("attribute-editor");
                    }
                }
                _ => return Task::none(),
            }
        }
        self.edit_attribute(code, name)
    }

    fn editing_attribute(&self, code: &HierarchyCode, name: &str) -> bool {
        matches!(&self.attribute_editor, Some(AttributeEditor {
            target: AttributeTarget::Existing { code: current, name: field }, ..
        }) if current == code && field == name)
    }

    fn edit_attribute(&mut self, code: HierarchyCode, name: String) -> Task<Message> {
        let Some(wbs) = &self.wbs else {
            self.attribute_error =
                Some("Import a work breakdown before editing attributes.".to_owned());
            return Task::none();
        };
        let Some(value) = wbs.attribute(&code, &name) else {
            self.attribute_error = Some(format!(
                "Attribute '{name}' for work package '{code}' does not exist."
            ));
            return Task::none();
        };
        let Some(definition) = self
            .definitions
            .as_slice()
            .iter()
            .find(|definition| definition.name == name)
        else {
            self.attribute_error = Some(format!("Attribute '{name}' is no longer available."));
            return Task::none();
        };
        let value = match crate::ui::number_locale::display(definition.kind, value) {
            Ok(value) => value,
            Err(error) => {
                self.attribute_error = Some(format!("'{name}': {error}"));
                return Task::none();
            }
        };
        self.set_attribute_editor(AttributeEditor {
            target: AttributeTarget::Existing { code, name },
            value,
        });
        Task::none()
    }

    fn update_attribute_input(&mut self, value: String) -> Task<Message> {
        if let Some(editor) = &mut self.attribute_editor {
            if editor.value != value {
                self.draft_undo
                    .push(std::mem::replace(&mut editor.value, value));
            }
            self.attribute_error = None;
        } else {
            self.attribute_error = Some("No attribute editor is open.".to_owned());
        }
        Task::none()
    }

    fn save_attribute(&mut self) -> Task<Message> {
        let Some(editor) = &self.attribute_editor else {
            self.attribute_error = Some("No attribute editor is open.".to_owned());
            return Task::none();
        };
        let editor = match canonical_editor(editor, &self.definitions) {
            Ok(editor) => editor,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        let Some(wbs) = &mut self.wbs else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let mut changes = editor_changes(&editor, wbs);
        let result = match &editor.target {
            AttributeTarget::Existing { code, name } => {
                wbs.set_attribute(code, name, editor.value.clone())
            }
            AttributeTarget::Package { code, values } => wbs.set_attributes(code, values.clone()),
        };
        match result {
            Ok(()) => {
                normalize_history_changes(&mut changes, wbs);
                self.undo_history.record(changes);
                self.close_attribute_editor();
                return iced::widget::operation::focus("no-active-input");
            }
            Err(error) => self.attribute_error = Some(error.to_string()),
        }
        Task::none()
    }

    fn editor_key(&mut self, key: keyboard::Key, modifiers: keyboard::Modifiers) -> Task<Message> {
        if key == keyboard::Key::Named(keyboard::key::Named::Escape) {
            self.close_attribute_editor();
        } else if key == keyboard::Key::Named(keyboard::key::Named::Enter)
            && matches!(
                self.attribute_editor.as_ref().map(|editor| &editor.target),
                Some(AttributeTarget::Existing { .. })
            )
        {
            return self.save_attribute();
        } else if key == keyboard::Key::Named(keyboard::key::Named::Tab) {
            if self.inline_editor_open() {
                return self.tab_between_cells(modifiers.shift());
            }
            return if modifiers.shift() {
                iced::widget::operation::focus_previous()
            } else {
                iced::widget::operation::focus_next()
            };
        }
        Task::none()
    }

    fn tab_between_cells(&mut self, reverse: bool) -> Task<Message> {
        let Some(AttributeEditor {
            target: AttributeTarget::Existing { code, name },
            ..
        }) = &self.attribute_editor
        else {
            return Task::none();
        };
        let Some(wbs) = &self.wbs else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let names: Vec<_> = wbs
            .definitions()
            .as_slice()
            .iter()
            .filter(|definition| definition.visible)
            .map(|definition| definition.name.clone())
            .collect();
        let cells = wbs
            .iter()
            .flat_map(|node| {
                names
                    .iter()
                    .map(move |name| (node.content.hierarchy_code.clone(), name.clone()))
            })
            .collect::<Vec<_>>();
        let Some(index) = cells
            .iter()
            .position(|(candidate, field)| candidate == code && field == name)
        else {
            self.attribute_error = Some("The edited cell is no longer available.".to_owned());
            return Task::none();
        };
        let next = if reverse {
            index.checked_sub(1)
        } else {
            index.checked_add(1).filter(|next| *next < cells.len())
        };
        if let Some((code, name)) = next.map(|index| cells[index].clone()) {
            let focus = self.select_attribute(code.clone(), name.clone());
            if self.editing_attribute(&code, &name) {
                return iced::widget::operation::focus("attribute-editor");
            }
            return focus;
        }
        let save = self.save_attribute();
        if self.attribute_editor.is_some() {
            return save;
        }
        if reverse {
            save.chain(iced::widget::operation::focus_previous())
        } else {
            save.chain(iced::widget::operation::focus_next())
        }
    }

    fn open_attribute_editor(&mut self, editor: AttributeEditor) -> Task<Message> {
        self.set_attribute_editor(editor);
        iced::widget::operation::focus("attribute-editor")
    }

    fn set_attribute_editor(&mut self, editor: AttributeEditor) {
        self.table.stop_resize();
        self.table.context_menu = None;
        if let AttributeTarget::Existing { code, .. } = &editor.target {
            self.table.selected = Some(code.clone());
        }
        self.shell.open_menu = None;
        self.shell.focused_target = None;
        self.attribute_error = None;
        self.draft_undo.clear();
        self.attribute_editor = Some(editor);
        (self.sync_focus)(self.shell);
        crate::startup::sync_attribute_editor(true);
    }

    fn close_attribute_editor(&mut self) {
        self.attribute_editor = None;
        self.draft_undo.clear();
        self.attribute_error = None;
        crate::startup::sync_attribute_editor(false);
        self.shell.focused_target = Some(FocusTarget::Menu(MenuId::File));
        (self.sync_focus)(self.shell);
    }

    fn inline_editor_open(&self) -> bool {
        matches!(
            self.attribute_editor.as_ref().map(|editor| &editor.target),
            Some(AttributeTarget::Existing { .. })
        )
    }

    fn modal_editor_open(&self) -> bool {
        self.attribute_editor.is_some() && !self.inline_editor_open()
    }

    pub(crate) fn can_undo(&self) -> bool {
        if self.attribute_editor.is_some() {
            self.inline_editor_open() && !self.draft_undo.is_empty()
        } else {
            self.undo_history.can_undo()
        }
    }

    fn undo(&mut self) -> Task<Message> {
        if let Some(editor) = &mut self.attribute_editor {
            if let Some(previous) = self.draft_undo.pop() {
                editor.value = previous;
                self.attribute_error = None;
            }
            return Task::none();
        }
        if !self.undo_history.can_undo() {
            return Task::none();
        }
        let Some(wbs) = &mut self.wbs else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        match self.undo_history.undo(wbs) {
            Ok(_) => self.attribute_error = None,
            Err(error) => {
                self.attribute_error = Some(error.to_string());
            }
        }
        Task::none()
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
            editor.value = crate::ui::number_locale::parse(definition.kind, &editor.value)
                .map_err(|error| format!("'{name}': {error}"))?;
        }
        AttributeTarget::Package { values, .. } => {
            if values.len() != definitions.as_slice().len() {
                return Err("The package attribute fields are no longer available.".to_owned());
            }
            for (definition, value) in definitions.as_slice().iter().zip(values.iter_mut()) {
                *value = crate::ui::number_locale::parse(definition.kind, value)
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

fn is_undo_shortcut(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> bool {
    modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo()
        && !modifiers.shift()
        && matches!(key.as_ref(), keyboard::Key::Character(value) if value.eq_ignore_ascii_case("z"))
}

fn forward_event(event: Event, status: iced::event::Status, id: window::Id) -> Option<Message> {
    if status == iced::event::Status::Ignored
        || matches!(&event, Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) if is_undo_shortcut(key, *modifiers))
        || matches!(
            event,
            Event::Window(window::Event::Opened { .. } | window::Event::Resized(_))
                | Event::Mouse(
                    mouse::Event::CursorMoved { .. }
                        | mouse::Event::ButtonReleased(mouse::Button::Left)
                        | mouse::Event::CursorLeft
                )
        )
    {
        Some(Message::Event(event, id))
    } else {
        None
    }
}

fn forward_editor_escape(
    event: Event,
    status: iced::event::Status,
    id: window::Id,
) -> Option<Message> {
    if status == iced::event::Status::Captured
        && matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            })
        )
    {
        Some(Message::Event(event, id))
    } else {
        None
    }
}

fn forward_definitions_key(
    event: Event,
    status: iced::event::Status,
    id: window::Id,
) -> Option<Message> {
    if status == iced::event::Status::Captured
        && matches!(
            &event,
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if (modifiers.control() && matches!(key.as_ref(),
                    keyboard::Key::Named(keyboard::key::Named::ArrowUp | keyboard::key::Named::ArrowDown | keyboard::key::Named::Enter)
                    | keyboard::Key::Character("i" | "I" | "d" | "D")))
                    || matches!(key, keyboard::Key::Named(keyboard::key::Named::Tab))
                    || matches!(key, keyboard::Key::Named(keyboard::key::Named::F2 | keyboard::key::Named::F4 | keyboard::key::Named::F9))
        )
    {
        Some(Message::Event(event, id))
    } else {
        None
    }
}

pub(crate) fn reduce(state: &mut ShellState, action: Action) {
    if state.attributes_open {
        reduce_attributes(state, action);
        return;
    }
    if state.about_open {
        reduce_about(state, action);
        return;
    }
    match action {
        Action::Toggle(menu) => toggle_menu(state, menu),
        Action::MoveMenu(reverse) => move_menu(state, reverse),
        Action::MoveCommand(reverse) => move_command(state, reverse),
        Action::Activate => match state.focused_target {
            Some(FocusTarget::Menu(menu)) => reduce(state, Action::Toggle(menu)),
            Some(FocusTarget::Command(command)) => reduce(state, Action::Execute(command)),
            _ => {}
        },
        Action::Execute(command) => execute_command(state, command),
        Action::Escape | Action::Outside => close_menu(state),
        Action::Tab(reverse) => tab(state, reverse),
        Action::FocusEntered(reverse) => {
            state.open_menu = None;
            state.focused_target = Some(FocusTarget::Menu(if reverse {
                MenuId::Help
            } else {
                MenuId::File
            }));
        }
        Action::FocusLeft => {
            state.open_menu = None;
            state.focused_target = None;
        }
        Action::CloseAbout | Action::CloseAttributes => {}
    }
}

fn reduce_attributes(state: &mut ShellState, action: Action) {
    match action {
        Action::Escape | Action::CloseAttributes | Action::Activate => {
            state.attributes_open = false;
            state.focused_target = Some(FocusTarget::Menu(MenuId::Edit));
        }
        Action::FocusLeft => state.focused_target = None,
        Action::FocusEntered(_) | Action::Tab(_) => {
            state.focused_target = Some(FocusTarget::AttributesClose)
        }
        _ => {}
    }
}

fn reduce_about(state: &mut ShellState, action: Action) {
    match action {
        Action::Escape | Action::CloseAbout | Action::Activate => {
            state.about_open = false;
            state.focused_target = Some(FocusTarget::Menu(MenuId::Help));
        }
        Action::FocusLeft => state.focused_target = None,
        Action::FocusEntered(_) | Action::Tab(_) => {
            state.focused_target = Some(FocusTarget::AboutClose)
        }
        _ => {}
    }
}

fn first_menu_target(menu: MenuId) -> FocusTarget {
    menu.commands()
        .first()
        .copied()
        .map(FocusTarget::Command)
        .unwrap_or(FocusTarget::Menu(menu))
}

fn toggle_menu(state: &mut ShellState, menu: MenuId) {
    if state.open_menu == Some(menu) {
        close_menu(state);
    } else {
        state.open_menu = Some(menu);
        state.focused_target = Some(first_menu_target(menu));
    }
}

fn move_menu(state: &mut ShellState, reverse: bool) {
    let current = active_menu(state).unwrap_or(MenuId::File);
    let next = MenuId::ALL[step(current.index(), 4, reverse)];
    if state.open_menu.is_some() {
        state.open_menu = Some(next);
        state.focused_target = Some(first_menu_target(next));
    } else {
        state.focused_target = Some(FocusTarget::Menu(next));
    }
}

fn move_command(state: &mut ShellState, reverse: bool) {
    if let Some(menu) = state.open_menu {
        let commands = menu.commands();
        if commands.is_empty() {
            return;
        }
        let current = commands
            .iter()
            .position(|&command| state.focused_target == Some(FocusTarget::Command(command)))
            .unwrap_or(0);
        state.focused_target = Some(FocusTarget::Command(
            commands[step(current, commands.len(), reverse)],
        ));
    } else {
        let menu = active_menu(state).unwrap_or(MenuId::File);
        reduce(state, Action::Toggle(menu));
    }
}

fn execute_command(state: &mut ShellState, command: CommandId) {
    if command == CommandId::Attributes && state.open_menu == Some(MenuId::Edit) {
        state.open_menu = None;
        state.attributes_open = true;
        state.focused_target = Some(FocusTarget::AttributesClose);
    } else if command == CommandId::ToggleTree && state.open_menu == Some(MenuId::View) {
        state.view_mode = match state.view_mode {
            ViewMode::Grid => ViewMode::Tree,
            ViewMode::Tree => ViewMode::Grid,
        };
        close_menu(state);
    } else if command.enabled()
        && state.open_menu == Some(MenuId::Help)
        && command == CommandId::About
    {
        state.open_menu = None;
        state.about_open = true;
        state.focused_target = Some(FocusTarget::AboutClose);
    } else if command == CommandId::Import {
        state.open_menu = None;
        state.focused_target = Some(FocusTarget::Menu(MenuId::File));
    }
}

fn tab(state: &mut ShellState, reverse: bool) {
    #[cfg(target_os = "windows")]
    if let Some(target) = native_tab_target(state, reverse) {
        state.open_menu = None;
        state.focused_target = Some(target);
        return;
    }
    let menu = active_menu(state);
    state.open_menu = None;
    state.focused_target = menu.and_then(|menu| {
        let next = if reverse {
            menu.index().checked_sub(1)
        } else {
            menu.index().checked_add(1)
        };
        next.and_then(|index| MenuId::ALL.get(index).copied())
            .map(FocusTarget::Menu)
    });
}

#[cfg(target_os = "windows")]
fn native_tab_target(state: &ShellState, reverse: bool) -> Option<FocusTarget> {
    if !state.expanded {
        return None;
    }
    if state.open_menu == Some(MenuId::Help) && !reverse {
        return Some(FocusTarget::Window(WindowControl::Minimize));
    } else if state.open_menu.is_some() {
        return None;
    }
    match (state.focused_target, reverse) {
        (Some(FocusTarget::Menu(MenuId::Help)), false) => {
            Some(FocusTarget::Window(WindowControl::Minimize))
        }
        (Some(FocusTarget::Window(WindowControl::Minimize)), false) => {
            Some(FocusTarget::Window(WindowControl::Maximize))
        }
        (Some(FocusTarget::Window(WindowControl::Maximize)), false) => {
            Some(FocusTarget::Window(WindowControl::Close))
        }
        (Some(FocusTarget::Window(WindowControl::Close)), true) => {
            Some(FocusTarget::Window(WindowControl::Maximize))
        }
        (Some(FocusTarget::Window(WindowControl::Maximize)), true) => {
            Some(FocusTarget::Window(WindowControl::Minimize))
        }
        (Some(FocusTarget::Window(WindowControl::Minimize)), true) => {
            Some(FocusTarget::Menu(MenuId::Help))
        }
        _ => None,
    }
}

fn active_menu(state: &ShellState) -> Option<MenuId> {
    state.open_menu.or(match state.focused_target {
        Some(FocusTarget::Menu(menu)) => Some(menu),
        _ => None,
    })
}

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn tab_exits(state: ShellState, reverse: bool) -> bool {
    !state.about_open
        && !state.attributes_open
        && active_menu(&state)
            .is_none_or(|menu| menu == if reverse { MenuId::File } else { MenuId::Help })
}

fn close_menu(state: &mut ShellState) {
    if let Some(menu) = state.open_menu.take() {
        state.focused_target = Some(FocusTarget::Menu(menu));
    }
}

fn step(index: usize, length: usize, reverse: bool) -> usize {
    (index + if reverse { length - 1 } else { 1 }) % length
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{CommandId, FocusTarget, MenuId};
    use iced::Point;

    #[cfg(target_os = "windows")]
    #[test]
    fn title_bar_switches_both_ways_from_view_menu() {
        let mut app = App::new(|| {}, |_| {});
        app.window_id = Some(window::Id::unique());

        assert!(!app.shell.expanded);
        let _ = app.update(Message::Action(Action::Toggle(MenuId::View)));
        let _ = app.update(Message::Action(Action::Execute(CommandId::ToggleExpanded)));
        assert!(app.shell.expanded);
        assert_eq!(app.shell.open_menu, None);
        assert_eq!(
            app.shell.focused_target,
            Some(FocusTarget::Menu(MenuId::View))
        );

        let _ = app.update(Message::Action(Action::Toggle(MenuId::View)));
        let _ = app.update(Message::Action(Action::MoveCommand(true)));
        let _ = app.update(Message::Action(Action::MoveCommand(true)));
        assert_eq!(
            app.shell.focused_target,
            Some(FocusTarget::Command(CommandId::ToggleExpanded))
        );
        let _ = app.update(Message::Action(Action::Activate));
        assert!(!app.shell.expanded);
        assert_eq!(app.shell.open_menu, None);
        reduce(&mut app.shell, Action::FocusEntered(true));
        reduce(&mut app.shell, Action::Tab(false));
        assert_eq!(app.shell.focused_target, None);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn title_bar_does_not_change_without_window_or_view_menu() {
        let mut app = App::new(|| {}, |_| {});
        let _ = app.update(Message::Action(Action::Toggle(MenuId::View)));
        let _ = app.update(Message::Action(Action::Execute(CommandId::ToggleExpanded)));
        assert!(!app.shell.expanded);

        app.window_id = Some(window::Id::unique());
        app.shell.open_menu = None;
        let _ = app.update(Message::Action(Action::Execute(CommandId::ToggleExpanded)));
        assert!(!app.shell.expanded);
    }

    #[test]
    fn failed_import_preserves_existing_work_packages() {
        let mut app = App::new(|| {}, |_| {});
        app.wbs = Some(
            WorkBreakdownStructure::new(
                tree_struct::NodeBuilder::new(crate::model::WorkPackageSeed::new(
                    crate::model::HierarchyCode::parse("1").unwrap(),
                    vec!["Existing".to_owned(), String::new()],
                ))
                .build(),
                vec!["Abstract".to_owned(), "Description".to_owned()],
            )
            .unwrap(),
        );
        let before = app.wbs.clone();
        app.apply_import_result(Err("Selected file could not be read.".to_owned()));
        assert_eq!(app.wbs, before);
        assert_eq!(app.import_status, ImportStatus::Error);
        assert!(app.import_error.is_some());
        app.apply_import_result(Ok(b"not a workbook".to_vec()));
        assert_eq!(app.wbs, before);
        assert_eq!(app.import_status, ImportStatus::Error);
    }

    fn attribute_app() -> App {
        let mut app = App::new(|| {}, |_| {});
        app.apply_import_result(Ok(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/import_valid.xlsx"
        ))
        .to_vec()));
        assert!(app.wbs.is_some());
        app
    }

    fn move_pointer(app: &mut App, position: Point) {
        let _ = app.update(Message::Event(
            Event::Mouse(mouse::Event::CursorMoved { position }),
            window::Id::unique(),
        ));
    }

    #[test]
    fn inserting_parent_commits_draft_and_undo_tracks_moved_node() {
        let mut app = attribute_app();
        let root = HierarchyCode::parse("1.2").unwrap();
        let child = HierarchyCode::parse("1.2.1").unwrap();
        let moved = HierarchyCode::parse("1.2.1.1").unwrap();
        let widths = app.table.column_widths.clone();
        let _ = app.update(Message::EditAttribute {
            code: child,
            name: "Abstract".to_owned(),
        });
        let _ = app.update(Message::AttributeInput("Updated".to_owned()));
        move_pointer(&mut app, Point::new(220.0, 170.0));
        let _ = app.update(Message::OpenRowMenu(root.clone()));
        assert_eq!(app.table.selected.as_ref(), Some(&root));
        let _ = app.update(Message::InsertParent);
        assert!(app.attribute_editor.is_none());
        assert!(app.table.context_menu.is_none());
        assert_eq!(app.table.selected.as_ref(), Some(&root));
        assert_eq!(app.table.column_widths, widths);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&moved, "Abstract"),
            Some("Updated")
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&moved, "Abstract"),
            Some("Analysis")
        );
    }

    #[test]
    fn adding_first_child_selects_it_and_remaps_previous_undo() {
        let mut app = attribute_app();
        let root = HierarchyCode::parse("1.2").unwrap();
        let old_child = HierarchyCode::parse("1.2.1").unwrap();
        let moved_child = HierarchyCode::parse("1.2.2").unwrap();
        let _ = app.update(Message::EditAttribute {
            code: old_child.clone(),
            name: "Abstract".to_owned(),
        });
        let _ = app.update(Message::AttributeInput("Changed".to_owned()));
        let _ = app.update(Message::SaveAttribute);
        move_pointer(&mut app, Point::new(100.0, 180.0));
        let _ = app.update(Message::OpenRowMenu(root));
        let _ = app.update(Message::InsertChild);
        assert_eq!(app.table.selected.as_ref(), Some(&old_child));
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&old_child, "Abstract"),
            Some("")
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs
                .as_ref()
                .unwrap()
                .attribute(&moved_child, "Abstract"),
            Some("Analysis")
        );
    }

    #[test]
    fn failed_insertion_preserves_pending_draft_tree_and_history() {
        let mut app = attribute_app();
        let root = HierarchyCode::parse("1.2").unwrap();
        let child = HierarchyCode::parse("1.2.1").unwrap();
        let _ = app.update(Message::EditAttribute {
            code: child,
            name: "Abstract".to_owned(),
        });
        let _ = app.update(Message::AttributeInput("Draft".to_owned()));
        move_pointer(&mut app, Point::new(100.0, 180.0));
        let _ = app.update(Message::OpenRowMenu(root));
        app.table.selected = Some(HierarchyCode::parse("9").unwrap());
        let before = app.wbs.clone();
        let _ = app.update(Message::InsertChild);
        assert_eq!(app.wbs, before);
        assert_eq!(app.attribute_editor.as_ref().unwrap().value, "Draft");
        assert!(
            app.attribute_error
                .as_deref()
                .unwrap()
                .contains("does not exist")
        );
        assert!(!app.undo_history.can_undo());
    }

    #[test]
    fn dismissing_row_menu_preserves_draft_and_import_resets_selection() {
        let mut app = attribute_app();
        let root = HierarchyCode::parse("1.2").unwrap();
        let _ = app.update(Message::EditAttribute {
            code: root.clone(),
            name: "Abstract".to_owned(),
        });
        let _ = app.update(Message::AttributeInput("Draft".to_owned()));
        move_pointer(&mut app, Point::new(100.25, 180.75));
        let _ = app.update(Message::OpenRowMenu(root.clone()));
        assert_eq!(
            app.table.context_menu,
            Some(wbs_table::Position {
                x: 100.25,
                y: 180.75
            })
        );
        move_pointer(&mut app, Point::new(300.0, 400.0));
        assert_eq!(
            app.table.context_menu,
            Some(wbs_table::Position {
                x: 100.25,
                y: 180.75
            })
        );
        assert_eq!(app.table.selected.as_ref(), Some(&root));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Escape),
            keyboard::Modifiers::default(),
        );
        assert!(app.table.context_menu.is_none());
        assert_eq!(app.attribute_editor.as_ref().unwrap().value, "Draft");
        let _ = app.update(Message::OpenRowMenu(root));
        let _ = app.update(Message::DismissRowMenu);
        assert!(app.table.context_menu.is_none());
        assert_eq!(app.attribute_editor.as_ref().unwrap().value, "Draft");
        let replacement = app.wbs.clone().unwrap();
        app.apply_import_result(Err("cancelled".to_owned()));
        assert!(app.table.selected.is_some());
        app.apply_imported_wbs(replacement).unwrap();
        assert!(app.table.selected.is_none());
        assert!(app.table.context_menu.is_none());
    }

    #[test]
    fn opening_row_menu_without_pointer_preserves_selection() {
        let mut app = attribute_app();
        let selected = HierarchyCode::parse("1.2.1").unwrap();
        app.table.selected = Some(selected.clone());

        let _ = app.update(Message::OpenRowMenu(HierarchyCode::parse("1.2").unwrap()));

        assert_eq!(app.table.selected, Some(selected));
        assert!(app.table.context_menu.is_none());
        assert_eq!(
            app.attribute_error.as_deref(),
            Some("The pointer position is not available.")
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_file_selection_imports_and_preserves_the_wbs_on_cancel_or_failure() {
        let mut app = App::new(|| {}, |_| {});
        app.import_status = ImportStatus::Reading;
        let _ = app.update(Message::ImportSelected(Ok(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/import_valid.xlsx"
        ))
        .to_vec())));
        assert_eq!(app.import_status, ImportStatus::Imported);
        assert_eq!(app.wbs.as_ref().unwrap().iter().count(), 2);
        let before = app.wbs.clone();
        for error in [
            "No workbook was selected.",
            "The selected workbook could not be read.",
        ] {
            app.import_status = ImportStatus::Reading;
            let _ = app.update(Message::ImportSelected(Err(error.to_owned())));
            assert_eq!(app.wbs, before);
            assert_eq!(app.import_status, ImportStatus::Error);
            assert_eq!(app.import_error.as_deref(), Some(error));
        }
    }

    #[test]
    fn attribute_editor_adds_and_edits_values_only_on_save() {
        let mut app = attribute_app();
        let before = app.wbs.clone();
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            2,
            " Owner ".to_owned(),
        )));
        assert_eq!(app.wbs, before);
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert!(app.attribute_editor.is_none());
        assert!(app.attribute_error.is_none());
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute_names(), ["Abstract", "Description", "Owner"]);
        assert!(
            wbs.iter()
                .all(|node| wbs.attribute(&node.content.hierarchy_code, "Owner") == Some(""))
        );
        let code = wbs.root().children()[0].content.hierarchy_code.clone();
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Owner".to_owned(),
        });
        let _ = app.update(Message::AttributeInput("Team".to_owned()));
        let _ = app.update(Message::SaveAttribute);
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute(&code, "Owner"), Some("Team"));
        assert_eq!(
            wbs.attribute(&wbs.root().content.hierarchy_code, "Owner"),
            Some("")
        );
        assert!(std::ptr::eq(wbs.parent(&code).unwrap(), wbs.root()));
        assert!(app.attribute_editor.is_none());
    }

    #[test]
    fn switching_cells_commits_draft_and_escape_cancels_the_new_draft() {
        let mut app = attribute_app();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let edit = || Message::EditAttribute {
            code: code.clone(),
            name: "Abstract".to_owned(),
        };
        let _ = app.update(edit());
        let original = app
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract")
            .unwrap()
            .to_owned();
        let _ = app.update(Message::AttributeInput("Draft".to_owned()));
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Description".to_owned(),
        });
        assert_eq!(
            app.attribute_editor.as_ref().unwrap().value,
            "Project description"
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Draft")
        );
        let _ = app.update(Message::AttributeInput("Discard".to_owned()));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Escape),
            keyboard::Modifiers::default(),
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Draft")
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Description"),
            Some("Project description")
        );
        assert!(app.attribute_editor.is_none());

        let _ = app.update(edit());
        let _ = app.update(Message::AttributeInput(original.clone()));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Enter),
            keyboard::Modifiers::default(),
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some(original.as_str())
        );
        assert!(app.attribute_editor.is_none());
    }

    #[test]
    fn undo_distinguishes_draft_from_committed_edits() {
        let mut app = attribute_app();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let edit = || Message::EditAttribute {
            code: code.clone(),
            name: "Abstract".into(),
        };
        let undo = |app: &mut App| {
            let _ = app.handle_key(
                keyboard::Key::Character("z".into()),
                keyboard::Modifiers::CTRL,
            );
        };
        let _ = app.update(edit());
        let _ = app.update(Message::AttributeInput("First".into()));
        let _ = app.update(Message::SaveAttribute);
        let _ = app.update(edit());
        let _ = app.update(Message::AttributeInput("Second".into()));
        let _ = app.update(Message::AttributeInput("Third".into()));
        undo(&mut app);
        assert_eq!(app.attribute_editor.as_ref().unwrap().value, "Second");
        undo(&mut app);
        assert_eq!(app.attribute_editor.as_ref().unwrap().value, "First");
        undo(&mut app);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("First")
        );
        let _ = app.update(Message::SaveAttribute);
        undo(&mut app);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Project")
        );
        assert!(!app.can_undo());
    }

    #[test]
    fn tab_commits_current_cell_before_selecting_the_next() {
        let mut app = attribute_app();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Abstract".into(),
        });
        let _ = app.update(Message::AttributeInput("Changed".into()));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Tab),
            keyboard::Modifiers::empty(),
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Changed")
        );
        assert!(app.editing_attribute(&code, "Description"));
        let _ = app.update(Message::AttributeInput("Draft".into()));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Tab),
            keyboard::Modifiers::SHIFT,
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Description"),
            Some("Draft")
        );
        assert!(app.editing_attribute(&code, "Abstract"));
    }

    #[test]
    fn input_from_another_cell_cannot_overwrite_the_active_cell() {
        let mut app = attribute_app();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Abstract".into(),
        });
        let _ = app.update(Message::AttributeInput("Changed".into()));
        let _ = app.update(Message::CellInput {
            code: code.clone(),
            name: "Description".into(),
            value: "New description".into(),
        });
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Changed")
        );
        assert!(app.editing_attribute(&code, "Description"));
        assert_eq!(
            app.attribute_editor.as_ref().unwrap().value,
            "New description"
        );
    }

    #[test]
    fn undo_menu_restores_commits_in_order_and_failed_import_keeps_history() {
        let mut app = attribute_app();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        for value in ["First", "Second"] {
            let _ = app.update(Message::EditAttribute {
                code: code.clone(),
                name: "Abstract".into(),
            });
            let _ = app.update(Message::AttributeInput(value.into()));
            let _ = app.update(Message::SaveAttribute);
        }
        app.apply_import_result(Err("Cancelled".into()));
        for expected in ["First", "Project"] {
            let _ = app.update(Message::Action(Action::Toggle(MenuId::Edit)));
            let _ = app.update(Message::Action(Action::Execute(CommandId::Undo)));
            assert_eq!(
                app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
                Some(expected)
            );
        }
        assert!(!app.can_undo());
        let _ = app.update(Message::EditAttribute {
            code,
            name: "Abstract".into(),
        });
        let _ = app.update(Message::AttributeInput("New".into()));
        let _ = app.update(Message::SaveAttribute);
        app.apply_import_result(Ok(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/import_valid.xlsx"
        ))
        .to_vec()));
        assert!(!app.can_undo());
    }

    #[test]
    fn failed_undo_reports_error_and_keeps_history() {
        let mut app = attribute_app();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Abstract".into(),
        });
        let _ = app.update(Message::AttributeInput("Saved".into()));
        let _ = app.update(Message::SaveAttribute);
        app.wbs
            .as_mut()
            .unwrap()
            .set_attribute(&code, "Abstract", "Other".into())
            .unwrap();
        let _ = app.undo();
        assert!(
            app.attribute_error
                .as_deref()
                .unwrap()
                .contains("Cannot undo")
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Other")
        );
        assert!(app.can_undo());
    }

    #[test]
    fn package_edit_undo_restores_all_changed_fields_together() {
        let mut app = attribute_app();
        let before = app.wbs.clone();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditPackage(code));
        for index in 0..2 {
            let _ = app.update(Message::PackageInput {
                index,
                value: format!("New {index}"),
            });
        }
        let _ = app.update(Message::SaveAttribute);
        let _ = app.undo();
        assert_eq!(app.wbs, before);
    }

    #[test]
    fn resizing_columns_clamps_widths_and_stops_on_release_or_focus_loss() {
        let mut app = attribute_app();
        let event = |event| Message::Event(Event::Mouse(event), window::Id::unique());
        let move_to = |x| {
            event(mouse::Event::CursorMoved {
                position: Point::new(x, 100.0),
            })
        };
        let before = app.table.column_widths.clone();
        let _ = app.update(move_to(100.0));
        let _ = app.update(Message::StartColumnResize(1));
        for (x, width) in [(210.0, 350.0), (-500.0, 80.0), (150.0, 290.0)] {
            let _ = app.update(move_to(x));
            assert_eq!(app.table.column_widths[1], width);
            assert_eq!(app.table.column_widths[0], before[0]);
            assert_eq!(app.table.column_widths[2], before[2]);
        }
        let _ = app.update(event(mouse::Event::ButtonReleased(mouse::Button::Left)));
        let _ = app.update(move_to(300.0));
        assert_eq!(app.table.column_widths[1], 290.0);
        for end in [
            event(mouse::Event::CursorLeft),
            Message::Event(
                Event::Window(window::Event::Unfocused),
                window::Id::unique(),
            ),
        ] {
            let _ = app.update(Message::StartColumnResize(0));
            let _ = app.update(end);
            let _ = app.update(move_to(400.0));
            assert_eq!(app.table.column_widths[0], before[0]);
        }
    }

    #[test]
    fn resizing_saves_valid_inline_edits_and_preserves_invalid_drafts() {
        let mut app = attribute_app();
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            2,
            "Count".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Kind(
            2,
            definitions_editor::DraftKind::Integer,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert!(app.attribute_error.is_none());
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let original = app
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Count")
            .unwrap()
            .to_owned();
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Count".into(),
        });
        let _ = app.update(Message::AttributeInput("not an integer".into()));
        move_pointer(&mut app, Point::new(100.0, 100.0));
        let before = app.table.column_widths[3];
        let _ = app.update(Message::StartColumnResize(3));
        move_pointer(&mut app, Point::new(130.0, 100.0));
        assert_eq!(app.table.column_widths[3], before);
        assert_eq!(
            app.attribute_editor.as_ref().unwrap().value,
            "not an integer"
        );
        assert!(app.attribute_error.is_some());
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Count"),
            Some(original.as_str())
        );

        let _ = app.update(Message::AttributeInput("3".into()));
        let _ = app.update(Message::StartColumnResize(3));
        assert!(app.attribute_editor.is_none());
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Count"),
            Some("3")
        );
        move_pointer(&mut app, Point::new(160.0, 100.0));
        assert_eq!(app.table.column_widths[3], before + 30.0);
        let _ = app.update(Message::Event(
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            window::Id::unique(),
        ));
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Count"),
            Some(original.as_str())
        );
    }

    #[test]
    fn column_widths_survive_view_switches_additions_and_failed_imports() {
        let mut app = attribute_app();
        let defaults = app.table.column_widths.clone();
        app.table.column_widths[0] = 500.0;
        let _ = app.update(Message::Action(Action::Toggle(MenuId::View)));
        let _ = app.update(Message::Action(Action::Execute(CommandId::ToggleTree)));
        assert_eq!(app.table.column_widths[0], 500.0);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            2,
            "Owner".to_owned(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert_eq!(app.table.column_widths, [500.0, 240.0, 240.0, 240.0]);
        app.apply_import_result(Err("Cancelled".to_owned()));
        assert_eq!(app.table.column_widths, [500.0, 240.0, 240.0, 240.0]);
        app.apply_import_result(Ok(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/import_valid.xlsx"
        ))
        .to_vec()));
        assert_eq!(
            app.table.column_widths,
            [defaults[0], defaults[1], defaults[2], 240.0]
        );
        assert_eq!(app.shell.view_mode, ViewMode::Tree);
    }

    #[test]
    fn package_editor_escape_discards_all_drafts() {
        let mut app = attribute_app();
        let before = app.wbs.clone();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditPackage(code));
        for index in 0..2 {
            let _ = app.update(Message::PackageInput {
                index,
                value: "Discard".to_owned(),
            });
        }
        let key = keyboard::Key::Named(keyboard::key::Named::Escape);
        let _ = app.update(Message::Event(
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
                repeat: false,
            }),
            window::Id::unique(),
        ));
        assert_eq!(app.wbs, before);
        assert!(app.attribute_editor.is_none());
        assert!(!app.shell.attributes_open);
        assert_eq!(&app.definitions, before.as_ref().unwrap().definitions());
    }

    #[test]
    fn hierarchy_only_package_can_open_and_save_without_changing_its_code() {
        let mut app = App::new(|| {}, |_| {});
        let code = HierarchyCode::parse("1.2").unwrap();
        app.wbs = Some(
            WorkBreakdownStructure::new(
                tree_struct::NodeBuilder::new(crate::model::WorkPackageSeed::new(
                    code.clone(),
                    vec![],
                ))
                .build(),
                vec![],
            )
            .unwrap(),
        );
        let before = app.wbs.clone();
        let _ = app.update(Message::EditPackage(code));
        assert!(app.attribute_editor.is_some());
        let _ = app.update(Message::SaveAttribute);
        assert_eq!(app.wbs, before);
        assert!(app.attribute_editor.is_none());
        assert!(app.attribute_error.is_none());
    }

    #[test]
    fn package_editor_saves_all_fields_and_cancel_discards_them() {
        let mut app = attribute_app();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let before = app.wbs.clone();
        for cancel in [true, false] {
            let _ = app.update(Message::EditPackage(code.clone()));
            let _ = app.update(Message::PackageInput {
                index: 0,
                value: "Changed".to_owned(),
            });
            let _ = app.update(Message::PackageInput {
                index: 1,
                value: String::new(),
            });
            assert_eq!(app.wbs, before);
            let _ = app.update(if cancel {
                Message::CancelAttribute
            } else {
                Message::SaveAttribute
            });
            assert!(app.attribute_editor.is_none());
            if cancel {
                assert_eq!(app.wbs, before);
            }
        }
        assert_eq!(
            app.wbs
                .as_ref()
                .unwrap()
                .ordered_values(&app.wbs.as_ref().unwrap().node(&code).unwrap().content),
            ["Changed", ""]
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().child_codes(&code),
            before.as_ref().unwrap().child_codes(&code)
        );
        let _ = app.update(Message::EditPackage(code));
        let saved = app.wbs.clone();
        let _ = app.update(Message::PackageInput {
            index: 9,
            value: "Invalid".to_owned(),
        });
        assert!(app.attribute_error.is_some());
        assert_eq!(app.wbs, saved);
    }

    #[test]
    fn invalid_attribute_names_keep_the_editor_open_and_preserve_data() {
        let mut app = attribute_app();
        let before = app.wbs.clone();
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        for name in [" ", "Abstract"] {
            let _ = app.update(Message::Definition(definitions_editor::Event::Name(
                2,
                name.to_owned(),
            )));
            let _ = app.update(Message::Definition(definitions_editor::Event::Save));
            assert!(app.definitions_draft.as_ref().unwrap().error.is_some());
            assert!(app.shell.attributes_open);
            assert_eq!(app.wbs, before);
        }
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            2,
            "Cost".to_owned(),
        )));
        assert!(app.definitions_draft.as_ref().unwrap().error.is_none());
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert!(!app.shell.attributes_open);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute_names(),
            ["Abstract", "Description", "Cost"]
        );
    }

    #[test]
    fn cancelling_attribute_edits_does_not_change_data() {
        let mut app = attribute_app();
        let before = app.wbs.clone();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditAttribute {
            code,
            name: "Abstract".to_owned(),
        });
        assert_eq!(app.attribute_editor.as_ref().unwrap().value, "Project");
        let _ = app.update(Message::AttributeInput("Discard this".to_owned()));
        let _ = app.update(Message::Action(Action::Toggle(MenuId::Help)));
        assert_eq!(app.shell.open_menu, Some(MenuId::Help));
        let _ = app.update(Message::CancelAttribute);
        assert_eq!(app.wbs, before);
        assert!(app.attribute_editor.is_none());
        assert!(app.attribute_error.is_none());
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            2,
            "Discard this too".to_owned(),
        )));
        let key = keyboard::Key::Named(keyboard::key::Named::Escape);
        let _ = app.update(Message::Event(
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
                repeat: false,
            }),
            window::Id::unique(),
        ));
        assert_eq!(app.wbs, before);
        assert!(app.attribute_editor.is_none());
        assert!(!app.shell.attributes_open);
        assert_eq!(&app.definitions, before.as_ref().unwrap().definitions());
    }

    #[test]
    fn attribute_definitions_can_be_saved_without_a_workbook() {
        let mut app = App::new(|| {}, |_| {});
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Owner".to_owned(),
        )));
        assert!(app.definitions.as_slice().is_empty());
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert!(!app.shell.attributes_open);
        assert_eq!(app.definitions.as_slice()[0].name, "Owner");
        assert!(app.wbs.is_none());
        let id = app.definitions.as_slice()[0].id;
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Lead".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert_eq!(app.definitions.as_slice()[0].name, "Lead");
        assert_eq!(app.definitions.as_slice()[0].id, id);
        assert!(app.wbs.is_none());
    }

    #[test]
    fn inserting_in_middle_preserves_values_widths_and_cell_undo() {
        let mut app = attribute_app();
        let original = app.definitions.clone();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Abstract".into(),
        });
        let _ = app.update(Message::AttributeInput("Updated".into()));
        let _ = app.update(Message::SaveAttribute);
        app.table.column_widths = vec![320.0, 180.0, 270.0];
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Select(0)));
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            1,
            "Owner".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute_names(), ["Abstract", "Owner", "Description"]);
        assert_eq!(wbs.attribute(&code, "Abstract"), Some("Updated"));
        assert_eq!(wbs.attribute(&code, "Owner"), Some(""));
        assert_eq!(
            wbs.attribute(&code, "Description"),
            Some("Project description")
        );
        assert_eq!(app.table.column_widths, [320.0, 180.0, 240.0, 270.0]);
        assert_eq!(app.definitions.as_slice()[0].id, original.as_slice()[0].id);
        assert_eq!(app.definitions.as_slice()[2].id, original.as_slice()[1].id);
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Project")
        );
    }

    #[test]
    fn removing_definition_is_staged_and_preserves_other_values_links_and_undo() {
        let mut app = attribute_app();
        let root = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let removed_id = app.definitions.as_slice()[0].id;
        let kept_id = app.definitions.as_slice()[1].id;
        let children: Vec<_> = app
            .wbs
            .as_ref()
            .unwrap()
            .child_codes(&root)
            .unwrap()
            .into_iter()
            .cloned()
            .collect();
        let _ = app.update(Message::EditPackage(root.clone()));
        for (index, value) in [(0, "New title"), (1, "New details")] {
            let _ = app.update(Message::PackageInput {
                index,
                value: value.into(),
            });
        }
        let _ = app.update(Message::SaveAttribute);
        let before = app.wbs.clone();
        app.table.column_widths = vec![320.0, 170.0, 260.0];
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::OpenMenu(0)));
        let _ = app.update(Message::Definition(definitions_editor::Event::Remove));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Escape),
            keyboard::Modifiers::empty(),
        );
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert_eq!(app.wbs, before);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Select(0)));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::F4),
            keyboard::Modifiers::empty(),
        );
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Enter),
            keyboard::Modifiers::empty(),
        );
        assert_eq!(app.wbs, before);
        let _ = app.update(Message::Definition(definitions_editor::Event::Cancel));
        assert_eq!(app.wbs, before);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Select(0)));
        let _ = app.update(Message::Definition(definitions_editor::Event::Remove));
        let _ = app.update(Message::Definition(
            definitions_editor::Event::ConfirmRemove,
        ));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            " ".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert_eq!(app.wbs, before);
        assert!(app.definitions_draft.as_ref().unwrap().error.is_some());
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Description".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute_names(), ["Description"]);
        assert_eq!(wbs.definitions().as_slice()[0].id, kept_id);
        assert_eq!(wbs.attribute(&root, "Description"), Some("New details"));
        assert!(
            wbs.iter()
                .all(|node| !node.content.attributes().contains_key(&removed_id))
        );
        assert_eq!(
            wbs.child_codes(&root).unwrap(),
            children.iter().collect::<Vec<_>>()
        );
        assert_eq!(app.table.column_widths, [320.0, 260.0]);
        let _ = app.update(Message::Undo);
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(
            wbs.attribute(&root, "Description"),
            Some("Project description")
        );
        assert!(
            wbs.iter()
                .all(|node| !node.content.attributes().contains_key(&removed_id))
        );
        assert!(!app.can_undo());
    }

    #[test]
    fn removing_last_definition_discards_its_history_and_works_without_a_workbook() {
        let mut app = attribute_app();
        let root = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditAttribute {
            code: root,
            name: "Abstract".into(),
        });
        let _ = app.update(Message::AttributeInput("Updated".into()));
        let _ = app.update(Message::SaveAttribute);
        let _ = app.update(Message::OpenAddAttribute);
        for _ in 0..2 {
            let _ = app.update(Message::Definition(definitions_editor::Event::Select(0)));
            let _ = app.update(Message::Definition(definitions_editor::Event::Remove));
            let _ = app.update(Message::Definition(
                definitions_editor::Event::ConfirmRemove,
            ));
        }
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert!(app.definitions.as_slice().is_empty());
        assert!(
            app.wbs
                .as_ref()
                .unwrap()
                .iter()
                .all(|node| node.content.attributes().is_empty())
        );
        assert!(!app.can_undo());
        assert_eq!(app.table.column_widths.len(), 1);

        let mut empty_app = App::new(|| {}, |_| {});
        let _ = empty_app.update(Message::OpenAddAttribute);
        let _ = empty_app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = empty_app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Owner".into(),
        )));
        let _ = empty_app.update(Message::Definition(definitions_editor::Event::Save));
        let _ = empty_app.update(Message::OpenAddAttribute);
        let _ = empty_app.update(Message::Definition(definitions_editor::Event::Select(0)));
        let _ = empty_app.update(Message::Definition(definitions_editor::Event::Remove));
        let _ = empty_app.update(Message::Definition(
            definitions_editor::Event::ConfirmRemove,
        ));
        let _ = empty_app.update(Message::Definition(definitions_editor::Event::Save));
        assert!(empty_app.definitions.as_slice().is_empty());
        assert!(empty_app.wbs.is_none());
    }

    #[test]
    fn visibility_stages_and_preserves_values_and_column_widths() {
        let mut app = attribute_app();
        let root = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let before = app.wbs.clone();
        app.table.column_widths = vec![320.0, 170.0, 260.0];
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Visible(
            0, false,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Cancel));
        assert_eq!(app.wbs, before);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Visible(
            0, false,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute(&root, "Abstract"), Some("Project"));
        let model =
            crate::view::wbs_table::TableModel::new(wbs, &app.table.column_widths, None, None);
        assert_eq!(
            model
                .columns
                .iter()
                .map(|column| (&*column.name, column.width, column.width_index))
                .collect::<Vec<_>>(),
            [("Hierarchy Code", 320.0, 0), ("Description", 260.0, 2)]
        );
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Visible(
            1, false,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let model = crate::view::wbs_table::TableModel::new(
            app.wbs.as_ref().unwrap(),
            &app.table.column_widths,
            None,
            None,
        );
        assert_eq!(model.columns.len(), 1);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Visible(
            0, true,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Abstract"),
            Some("Project")
        );
        assert_eq!(app.table.column_widths, [320.0, 170.0, 260.0]);
    }

    #[test]
    fn yes_no_checkbox_edits_and_undo_work_in_both_editors() {
        let mut app = attribute_app();
        let codes: Vec<_> = app
            .wbs
            .as_ref()
            .unwrap()
            .iter()
            .map(|node| node.content.hierarchy_code.clone())
            .collect();
        for code in &codes {
            app.wbs
                .as_mut()
                .unwrap()
                .set_attribute(code, "Abstract", "0".into())
                .unwrap();
        }
        let root = codes[0].clone();
        let _ = app.update(Message::EditAttribute {
            code: root.clone(),
            name: "Abstract".into(),
        });
        let _ = app.update(Message::AttributeInput("1".into()));
        let _ = app.update(Message::SaveAttribute);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Kind(
            0,
            definitions_editor::DraftKind::YesNo,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Abstract"),
            Some("Yes")
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Abstract"),
            Some("No")
        );
        let _ = app.update(Message::ToggleAttribute {
            code: root.clone(),
            name: "Abstract".into(),
            value: true,
        });
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Abstract"),
            Some("Yes")
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Abstract"),
            Some("No")
        );
        let _ = app.update(Message::EditPackage(root.clone()));
        let _ = app.update(Message::PackageInput {
            index: 0,
            value: "Yes".into(),
        });
        let _ = app.update(Message::SaveAttribute);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Abstract"),
            Some("Yes")
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Abstract"),
            Some("No")
        );
    }

    #[test]
    fn number_values_work_in_both_editors_and_undo() {
        let mut app = attribute_app();
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            2,
            "Amount".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Kind(
            2,
            definitions_editor::DraftKind::Number,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert!(app.attribute_error.is_none());
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let kind = app.definitions.as_slice()[2].kind;
        let localized = crate::ui::number_locale::display(kind, "1.235").unwrap();
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Amount".into(),
        });
        let _ = app.update(Message::AttributeInput(localized));
        let _ = app.update(Message::SaveAttribute);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Amount"),
            Some("1.24")
        );
        let _ = app.update(Message::EditPackage(code.clone()));
        let _ = app.update(Message::PackageInput {
            index: 2,
            value: crate::ui::number_locale::display(kind, "-2.345").unwrap(),
        });
        let _ = app.update(Message::SaveAttribute);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Amount"),
            Some("-2.35")
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Amount"),
            Some("1.24")
        );
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::MinLength(
            2,
            crate::ui::number_locale::display(kind, "1.234").unwrap(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        assert!(!app.shell.attributes_open);
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Amount".into(),
        });
        let invalid = crate::ui::number_locale::display(kind, "1.234").unwrap();
        let _ = app.update(Message::AttributeInput(invalid.clone()));
        let _ = app.update(Message::SaveAttribute);
        assert_eq!(app.attribute_editor.as_ref().unwrap().value, invalid);
        assert!(app.attribute_error.as_deref().unwrap().contains("rounded"));
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Amount"),
            Some("1.24")
        );
    }

    #[test]
    fn integer_editor_validates_bounds_and_undo_uses_normalized_value() {
        let mut app = App::new(|| {}, |_| {});
        app.apply_import_result(Ok(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/import_valid.xlsx"
        ))
        .to_vec()));
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            2,
            "Count".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Kind(
            2,
            definitions_editor::DraftKind::Integer,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::MinLength(
            2,
            "-2".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::MaxLength(
            2,
            "5".into(),
        )));
        let _ = app.update(Message::Definition(
            definitions_editor::Event::DefaultValue(2, "0".into()),
        ));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let root = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Count"),
            Some("0")
        );
        let _ = app.update(Message::EditAttribute {
            code: root.clone(),
            name: "Count".into(),
        });
        let _ = app.update(Message::AttributeInput("006".into()));
        let _ = app.update(Message::SaveAttribute);
        assert!(app.attribute_error.is_some());
        let _ = app.update(Message::AttributeInput("003".into()));
        let _ = app.update(Message::SaveAttribute);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Count"),
            Some("3")
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Count"),
            Some("0")
        );
    }

    #[test]
    fn reordering_definitions_moves_widths_without_moving_values() {
        let mut app = attribute_app();
        let before = app.wbs.clone().unwrap();
        let root = before.root().content.hierarchy_code.clone();
        let ids: Vec<_> = app.definitions.as_slice().iter().map(|d| d.id).collect();
        app.table.column_widths = vec![320.0, 170.0, 260.0];
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Select(0)));
        let _ = app.update(Message::Definition(definitions_editor::Event::Reorder(
            false,
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Cancel));
        assert_eq!(app.wbs.as_ref().unwrap(), &before);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::DragStart(0)));
        let _ = app.update(Message::Definition(definitions_editor::Event::Drop(1)));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute_names(), ["Description", "Abstract"]);
        assert_eq!(wbs.definitions().as_slice()[0].id, ids[1]);
        assert_eq!(wbs.attribute(&root, "Abstract"), Some("Project"));
        assert_eq!(
            wbs.attribute(&root, "Description"),
            Some("Project description")
        );
        assert_eq!(app.table.column_widths, [320.0, 260.0, 170.0]);
    }

    #[test]
    fn renaming_swapped_definitions_preserves_values_and_undo_by_id() {
        let mut app = attribute_app();
        let root = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let ids = app
            .definitions
            .as_slice()
            .iter()
            .map(|d| d.id)
            .collect::<Vec<_>>();
        for (name, value) in [
            ("Abstract", "Updated title"),
            ("Description", "Updated details"),
        ] {
            let _ = app.update(Message::EditAttribute {
                code: root.clone(),
                name: name.into(),
            });
            let _ = app.update(Message::AttributeInput(value.into()));
            let _ = app.update(Message::SaveAttribute);
        }
        app.table.column_widths = vec![320.0, 170.0, 260.0];
        let before = app.wbs.clone();
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Description".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            1,
            "Abstract".into(),
        )));
        assert_eq!(app.wbs, before);
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute_names(), ["Description", "Abstract"]);
        assert_eq!(
            wbs.definitions()
                .as_slice()
                .iter()
                .map(|d| d.id)
                .collect::<Vec<_>>(),
            ids
        );
        assert_eq!(wbs.attribute(&root, "Description"), Some("Updated title"));
        assert_eq!(wbs.attribute(&root, "Abstract"), Some("Updated details"));
        assert_eq!(wbs.root().content.attributes()[&ids[0]], "Updated title");
        assert_eq!(app.table.column_widths, [320.0, 170.0, 260.0]);
        let model =
            crate::view::wbs_table::TableModel::new(wbs, &app.table.column_widths, None, None);
        assert_eq!(
            model
                .columns
                .iter()
                .map(|column| column.name.as_str())
                .collect::<Vec<_>>(),
            ["Hierarchy Code", "Description", "Abstract"]
        );

        let saved = app.wbs.clone();
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Discard".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Cancel));
        assert_eq!(app.wbs, saved);
        assert_eq!(app.definitions.as_slice()[0].name, "Description");
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Abstract"),
            Some("Project description")
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Description"),
            Some("Updated title")
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&root, "Description"),
            Some("Project")
        );
    }

    #[test]
    fn workbook_import_matches_current_names_after_rename() {
        let mut app = attribute_app();
        let renamed_id = app.definitions.as_slice()[0].id;
        let unchanged_id = app.definitions.as_slice()[1].id;
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Title".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        app.apply_import_result(Ok(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/import_valid.xlsx"
        ))
        .to_vec()));
        assert_eq!(app.import_status, ImportStatus::Imported);
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute_names(), ["Title", "Description", "Abstract"]);
        assert_eq!(wbs.definitions().as_slice()[0].id, renamed_id);
        assert_eq!(wbs.definitions().as_slice()[1].id, unchanged_id);
        assert_ne!(wbs.definitions().as_slice()[2].id, renamed_id);
        let root = &wbs.root().content.hierarchy_code;
        assert_eq!(wbs.attribute(root, "Title"), Some(""));
        assert_eq!(
            wbs.attribute(root, "Description"),
            Some("Project description")
        );
        assert_eq!(wbs.attribute(root, "Abstract"), Some("Project"));
    }

    #[test]
    fn package_edit_undo_survives_a_definition_rename() {
        let mut app = attribute_app();
        let code = app
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        let _ = app.update(Message::EditPackage(code.clone()));
        for (index, value) in [(0, "New title"), (1, "New details")] {
            let _ = app.update(Message::PackageInput {
                index,
                value: value.into(),
            });
        }
        let _ = app.update(Message::SaveAttribute);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Title".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let _ = app.update(Message::Undo);
        let wbs = app.wbs.as_ref().unwrap();
        assert_eq!(wbs.attribute(&code, "Title"), Some("Project"));
        assert_eq!(
            wbs.attribute(&code, "Description"),
            Some("Project description")
        );
        assert!(!app.can_undo());
    }

    #[test]
    fn definition_keyboard_shortcuts_select_insert_and_save() {
        let mut app = attribute_app();
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::ArrowDown),
            keyboard::Modifiers::CTRL,
        );
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::F2),
            keyboard::Modifiers::empty(),
        );
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            1,
            "Owner".into(),
        )));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::F9),
            keyboard::Modifiers::empty(),
        );
        assert!(!app.shell.attributes_open);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute_names(),
            ["Abstract", "Owner", "Description"]
        );
    }

    #[test]
    fn workbook_import_reconciles_preexisting_definitions_and_reuses_ids() {
        let mut app = App::new(|| {}, |_| {});
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            0,
            "Description".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Insert));
        let _ = app.update(Message::Definition(definitions_editor::Event::Name(
            1,
            "Owner".into(),
        )));
        let _ = app.update(Message::Definition(definitions_editor::Event::Save));
        let retained_id = app.definitions.as_slice()[0].id;
        let missing_id = app.definitions.as_slice()[1].id;
        let bytes = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/import_valid.xlsx"
        ))
        .to_vec();
        app.apply_import_result(Ok(bytes.clone()));
        let ids = app
            .definitions
            .as_slice()
            .iter()
            .map(|definition| definition.id)
            .collect::<Vec<_>>();
        assert_eq!(ids[0], retained_id);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute_names(),
            ["Description", "Owner", "Abstract"]
        );
        let wbs = app.wbs.as_ref().unwrap();
        let root = &wbs.root().content;
        assert_eq!(
            wbs.attribute(&root.hierarchy_code, "Description"),
            Some("Project description")
        );
        assert_eq!(
            wbs.attribute(&root.hierarchy_code, "Abstract"),
            Some("Project")
        );
        assert_eq!(root.attributes()[&retained_id], "Project description");
        assert_eq!(root.attributes()[&missing_id], "");
        assert!(std::ptr::eq(
            wbs.root().children()[0].parent().unwrap(),
            wbs.root()
        ));
        app.apply_import_result(Ok(bytes));
        assert_eq!(
            app.definitions
                .as_slice()
                .iter()
                .map(|definition| definition.id)
                .collect::<Vec<_>>(),
            ids
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute_names(),
            ["Description", "Owner", "Abstract"]
        );
    }

    #[test]
    fn menus_toggle_switch_and_restore_focus() {
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(MenuId::File));
        assert_eq!(state.open_menu, Some(MenuId::File));
        reduce(&mut state, Action::Toggle(MenuId::Help));
        assert_eq!(state.open_menu, Some(MenuId::Help));
        reduce(&mut state, Action::Toggle(MenuId::Help));
        assert_eq!(state.open_menu, None);
        assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::Help)));
    }

    #[test]
    fn arrow_navigation_wraps_labels_and_commands() {
        let mut state = ShellState::default();
        reduce(&mut state, Action::FocusEntered(false));
        reduce(&mut state, Action::MoveMenu(true));
        assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::Help)));
        reduce(&mut state, Action::Toggle(MenuId::File));
        reduce(&mut state, Action::MoveCommand(true));
        assert_eq!(
            state.focused_target,
            Some(FocusTarget::Command(CommandId::Save))
        );
        reduce(&mut state, Action::MoveCommand(false));
        assert_eq!(
            state.focused_target,
            Some(FocusTarget::Command(CommandId::New))
        );
    }

    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    #[test]
    fn view_menu_supports_keyboard_navigation() {
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(MenuId::Edit));
        reduce(&mut state, Action::MoveMenu(false));
        assert_eq!(state.open_menu, Some(MenuId::View));
        assert_eq!(
            state.focused_target,
            Some(FocusTarget::Command(CommandId::ToggleTree))
        );
        reduce(&mut state, Action::MoveCommand(false));
        reduce(&mut state, Action::MoveMenu(false));
        assert_eq!(state.open_menu, Some(MenuId::Help));
        reduce(&mut state, Action::Toggle(MenuId::View));
        reduce(&mut state, Action::MoveCommand(true));
        assert_eq!(
            state.focused_target,
            Some(FocusTarget::Command(CommandId::ToggleTree))
        );
    }

    #[test]
    fn view_switching_preserves_data_and_supports_keyboard_activation() {
        let mut app = attribute_app();
        let before = app.wbs.clone();
        assert_eq!(app.shell.view_mode, ViewMode::Grid);
        let _ = app.update(Message::Action(Action::Execute(CommandId::ToggleTree)));
        assert_eq!(app.shell.view_mode, ViewMode::Grid);
        for expected in [ViewMode::Tree, ViewMode::Grid] {
            let _ = app.update(Message::Action(Action::Toggle(MenuId::View)));
            app.shell.focused_target = Some(FocusTarget::Command(CommandId::ToggleTree));
            let _ = app.update(Message::Action(Action::Activate));
            assert_eq!(app.shell.view_mode, expected);
            assert_eq!(app.shell.open_menu, None);
            assert_eq!(app.wbs, before);
        }
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::Action(Action::Execute(CommandId::ToggleTree)));
        assert_eq!(app.shell.view_mode, ViewMode::Grid);
    }

    #[test]
    fn disabled_and_out_of_context_commands_do_not_change_state() {
        for menu in MenuId::ALL {
            for &command in menu.commands() {
                if command.enabled() {
                    continue;
                }
                let mut state = ShellState::default();
                reduce(&mut state, Action::Toggle(menu));
                let before = state;
                reduce(&mut state, Action::Execute(command));
                assert_eq!(state, before);
            }
        }
        let mut state = ShellState::default();
        reduce(&mut state, Action::Execute(CommandId::About));
        assert!(!state.about_open);
    }

    #[test]
    fn about_is_modal_and_restores_help_focus_on_both_close_paths() {
        for close in [Action::Escape, Action::CloseAbout] {
            let mut state = ShellState::default();
            reduce(&mut state, Action::Toggle(MenuId::Help));
            reduce(&mut state, Action::Activate);
            assert!(state.about_open);
            assert_eq!(state.open_menu, None);
            let before = state;
            for action in [
                Action::Toggle(MenuId::File),
                Action::Outside,
                Action::Tab(false),
            ] {
                reduce(&mut state, action);
                assert_eq!(state, before);
            }
            reduce(&mut state, close);
            assert!(!state.about_open);
            assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::Help)));
        }
    }

    #[test]
    fn attributes_dialog_opens_with_or_without_a_workbook_and_is_modal() {
        for mut app in [App::new(|| {}, |_| {}), attribute_app()] {
            let before = app.wbs.clone();
            let widths = app.table.column_widths.clone();
            let _ = app.update(Message::Action(Action::Execute(CommandId::Attributes)));
            assert!(!app.shell.attributes_open);

            let _ = app.update(Message::Action(Action::Toggle(MenuId::Edit)));
            let _ = app.update(Message::Action(Action::MoveCommand(true)));
            let _ = app.update(Message::Action(Action::Activate));
            assert!(app.shell.attributes_open);
            assert_eq!(app.shell.open_menu, None);
            assert_eq!(app.shell.focused_target, Some(FocusTarget::AttributesClose));
            assert!(!tab_exits(app.shell, false));
            assert!(!tab_exits(app.shell, true));

            let _ = app.update(Message::Action(Action::Toggle(MenuId::View)));
            let _ = app.update(Message::Action(Action::Tab(false)));
            let _ = app.update(Message::Undo);
            assert!(app.shell.attributes_open);
            assert_eq!(app.shell.open_menu, None);
            assert_eq!(app.wbs, before);
            assert_eq!(app.table.column_widths, widths);

            let _ = app.update(Message::Action(Action::CloseAttributes));
            assert!(!app.shell.attributes_open);
            assert_eq!(
                app.shell.focused_target,
                Some(FocusTarget::Menu(MenuId::Edit))
            );
            assert_eq!(app.wbs, before);
        }
    }

    #[test]
    fn attributes_dialog_commits_inline_edit_and_escape_closes_it() {
        let mut app = attribute_app();
        let code = HierarchyCode::parse("1.2").unwrap();
        let _ = app.update(Message::EditAttribute {
            code: code.clone(),
            name: "Abstract".to_owned(),
        });
        let _ = app.update(Message::AttributeInput("Updated".to_owned()));
        let _ = app.update(Message::Action(Action::Toggle(MenuId::Edit)));
        let _ = app.update(Message::Action(Action::Execute(CommandId::Attributes)));
        assert!(app.shell.attributes_open);
        assert!(app.attribute_editor.is_none());
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Updated")
        );
        assert!(app.can_undo());
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Updated")
        );

        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Escape),
            keyboard::Modifiers::default(),
        );
        assert!(!app.shell.attributes_open);
        assert_eq!(
            app.shell.focused_target,
            Some(FocusTarget::Menu(MenuId::Edit))
        );
        let _ = app.update(Message::Undo);
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Project")
        );
    }

    #[test]
    fn escape_and_outside_close_menu_without_leaving_command_focus() {
        for action in [Action::Escape, Action::Outside] {
            let mut state = ShellState::default();
            reduce(&mut state, Action::Toggle(MenuId::Edit));
            reduce(&mut state, action);
            assert_eq!(state.open_menu, None);
            assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::Edit)));
        }
    }

    #[test]
    fn tab_dismisses_dropdown_and_leaves_shell_at_boundaries() {
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(MenuId::File));
        reduce(&mut state, Action::Tab(false));
        assert_eq!(state.open_menu, None);
        assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::Edit)));
        reduce(&mut state, Action::FocusEntered(true));
        assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::Help)));
        reduce(&mut state, Action::Tab(false));
        assert_eq!(state.focused_target, None);
        reduce(&mut state, Action::FocusEntered(false));
        reduce(&mut state, Action::Tab(true));
        assert_eq!(state.focused_target, None);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn window_controls_are_keyboard_accessible_in_both_directions() {
        let mut state = ShellState {
            expanded: true,
            ..ShellState::default()
        };
        reduce(&mut state, Action::Toggle(MenuId::Help));
        reduce(&mut state, Action::Tab(false));
        assert_eq!(state.open_menu, None);
        assert_eq!(
            state.focused_target,
            Some(FocusTarget::Window(WindowControl::Minimize))
        );
        reduce(&mut state, Action::Tab(false));
        assert_eq!(
            state.focused_target,
            Some(FocusTarget::Window(WindowControl::Maximize))
        );
        reduce(&mut state, Action::Tab(false));
        assert_eq!(
            state.focused_target,
            Some(FocusTarget::Window(WindowControl::Close))
        );
        reduce(&mut state, Action::Tab(true));
        assert_eq!(
            state.focused_target,
            Some(FocusTarget::Window(WindowControl::Maximize))
        );
        reduce(&mut state, Action::Tab(true));
        reduce(&mut state, Action::Tab(true));
        assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::Help)));
    }

    #[test]
    fn browser_tab_is_released_only_at_nonmodal_boundaries() {
        for menu in MenuId::ALL {
            let mut state = ShellState::default();
            reduce(&mut state, Action::Toggle(menu));
            assert_eq!(tab_exits(state, true), menu == MenuId::File);
            assert_eq!(tab_exits(state, false), menu == MenuId::Help);
        }
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(MenuId::Help));
        reduce(&mut state, Action::Activate);
        assert!(!tab_exits(state, true));
        assert!(!tab_exits(state, false));
    }

    #[test]
    fn losing_focus_closes_dropdown_and_regaining_focus_uses_entry_direction() {
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(MenuId::File));
        reduce(&mut state, Action::FocusLeft);
        assert_eq!(state, ShellState::default());
        reduce(&mut state, Action::FocusEntered(true));
        assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::Help)));
    }
}
