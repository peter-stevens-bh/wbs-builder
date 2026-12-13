use crate::import::parse_xls;
use crate::model::{HierarchyCode, WorkBreakdownStructure};
#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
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
    EditAttribute {
        code: HierarchyCode,
        name: String,
    },
    AttributeInput(String),
    EditPackage(HierarchyCode),
    PackageInput {
        index: usize,
        value: String,
    },
    SaveAttribute,
    CancelAttribute,
    StartColumnResize(usize),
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

#[derive(Debug, Clone)]
pub(crate) enum AttributeTarget {
    New,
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
    pub(crate) import_status: ImportStatus,
    pub(crate) import_error: Option<String>,
    pub(crate) attribute_editor: Option<AttributeEditor>,
    pub(crate) attribute_error: Option<String>,
    pub(crate) table: wbs_table::State,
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
            import_status: ImportStatus::Idle,
            import_error: None,
            attribute_editor: None,
            attribute_error: None,
            table: wbs_table::State::default(),
            #[cfg(target_os = "windows")]
            window_id: None,
            #[cfg(target_os = "windows")]
            maximized: false,
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Event(event, id) => self.handle_event(event, id),
            Message::StartColumnResize(index) => self.start_column_resize(index),
            Message::EditPackage(code) => self.edit_package(code),
            Message::PackageInput { index, value } => self.update_package_input(index, value),
            Message::OpenAddAttribute if self.attribute_editor.is_none() => self.add_attribute(),
            Message::OpenAddAttribute => Task::none(),
            Message::EditAttribute { code, name } if self.attribute_editor.is_none() => {
                self.edit_attribute(code, name)
            }
            Message::EditAttribute { .. } => Task::none(),
            Message::AttributeInput(value) => self.update_attribute_input(value),
            Message::SaveAttribute => self.save_attribute(),
            Message::CancelAttribute => {
                self.close_attribute_editor();
                Task::none()
            }
            Message::Action(_) if self.attribute_editor.is_some() => Task::none(),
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
                self.table.move_cursor(position);
                Task::none()
            }
            Event::Mouse(
                mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft,
            ) => {
                self.table.stop_resize();
                Task::none()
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
        if self.attribute_editor.is_some() {
            return self.editor_key(key, modifiers);
        }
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
        if self.shell.view_mode != ViewMode::Grid {
            self.table.stop_resize();
        }
        (self.sync_focus)(self.shell);
        Task::none()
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
        let editor_escape = if self.attribute_editor.is_some() {
            iced::event::listen_with(forward_editor_escape)
        } else {
            Subscription::none()
        };
        let import_poll =
            iced::time::every(Duration::from_millis(100)).map(|_| Message::PollImport);
        if self.frame_seen {
            Subscription::batch([events, import_poll, editor_escape])
        } else {
            Subscription::batch([
                events,
                import_poll,
                editor_escape,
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
        match result.and_then(|bytes| parse_xls(&bytes).map_err(|error| error.to_string())) {
            Ok(imported) => self.apply_imported_wbs(imported.wbs),
            Err(error) => {
                self.import_status = ImportStatus::Error;
                self.import_error = Some(error);
            }
        }
    }

    fn apply_imported_wbs(&mut self, wbs: WorkBreakdownStructure) {
        if self.attribute_editor.is_some() {
            self.close_attribute_editor();
        }
        self.attribute_error = None;
        self.table.reset(&wbs);
        self.wbs = Some(wbs);
        self.import_status = ImportStatus::Imported;
        self.import_error = None;
    }

    fn start_column_resize(&mut self, index: usize) -> Task<Message> {
        if self.shell.view_mode == ViewMode::Grid
            && self.shell.open_menu.is_none()
            && !self.shell.about_open
            && self.attribute_editor.is_none()
            && let Err(error) = self.table.start_resize(index)
        {
            self.attribute_error = Some(error.to_owned());
        }
        Task::none()
    }

    fn edit_package(&mut self, code: HierarchyCode) -> Task<Message> {
        let Some(node) = self.wbs.as_ref().and_then(|wbs| wbs.node(&code)) else {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        };
        self.open_attribute_editor(AttributeEditor {
            target: AttributeTarget::Package {
                code,
                values: node.content.attributes().to_vec(),
            },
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
        if self.wbs.is_none() {
            self.attribute_error =
                Some("Import a work breakdown before adding attributes.".to_owned());
            return Task::none();
        }
        self.open_attribute_editor(AttributeEditor {
            target: AttributeTarget::New,
            value: String::new(),
        })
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
        self.open_attribute_editor(AttributeEditor {
            target: AttributeTarget::Existing { code, name },
            value: value.to_owned(),
        })
    }

    fn update_attribute_input(&mut self, value: String) -> Task<Message> {
        if let Some(editor) = &mut self.attribute_editor {
            editor.value = value;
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
        let Some(wbs) = &mut self.wbs else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let result = match &editor.target {
            AttributeTarget::New => wbs.add_attribute(editor.value.clone()),
            AttributeTarget::Existing { code, name } => {
                wbs.set_attribute(code, name, editor.value.clone())
            }
            AttributeTarget::Package { code, values } => wbs.set_attributes(code, values.clone()),
        };
        match result {
            Ok(()) => {
                if matches!(editor.target, AttributeTarget::New) {
                    self.table.add_attribute();
                }
                self.close_attribute_editor();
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
            return if modifiers.shift() {
                iced::widget::operation::focus_previous()
            } else {
                iced::widget::operation::focus_next()
            };
        }
        Task::none()
    }

    fn open_attribute_editor(&mut self, editor: AttributeEditor) -> Task<Message> {
        self.table.stop_resize();
        self.shell.open_menu = None;
        self.shell.focused_target = None;
        self.attribute_error = None;
        self.attribute_editor = Some(editor);
        (self.sync_focus)(self.shell);
        crate::startup::sync_attribute_editor(true);
        iced::widget::operation::focus("attribute-editor")
    }

    fn close_attribute_editor(&mut self) {
        self.attribute_editor = None;
        self.attribute_error = None;
        crate::startup::sync_attribute_editor(false);
        self.shell.focused_target = Some(FocusTarget::Menu(MenuId::File));
        (self.sync_focus)(self.shell);
    }
}

fn forward_event(event: Event, status: iced::event::Status, id: window::Id) -> Option<Message> {
    if status == iced::event::Status::Ignored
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

pub(crate) fn reduce(state: &mut ShellState, action: Action) {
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
        Action::CloseAbout => {}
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
    if command == CommandId::ToggleTree && state.open_menu == Some(MenuId::View) {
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
                tree_struct::NodeBuilder::new(crate::model::WorkPackageData::new(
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
        let _ = app.update(Message::AttributeInput(" Owner ".to_owned()));
        assert_eq!(app.wbs, before);
        let _ = app.update(Message::SaveAttribute);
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
    fn inline_edit_retains_draft_until_saved_or_cancelled() {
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
        assert_eq!(app.attribute_editor.as_ref().unwrap().value, "Draft");
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some(original.as_str())
        );
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Escape),
            keyboard::Modifiers::default(),
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some(original.as_str())
        );
        assert!(app.attribute_editor.is_none());

        let _ = app.update(edit());
        let _ = app.update(Message::AttributeInput("Saved".to_owned()));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Enter),
            keyboard::Modifiers::default(),
        );
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute(&code, "Abstract"),
            Some("Saved")
        );
        assert!(app.attribute_editor.is_none());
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
    fn column_widths_survive_view_switches_additions_and_failed_imports() {
        let mut app = attribute_app();
        let defaults = app.table.column_widths.clone();
        app.table.column_widths[0] = 500.0;
        let _ = app.update(Message::Action(Action::Toggle(MenuId::View)));
        let _ = app.update(Message::Action(Action::Execute(CommandId::ToggleTree)));
        assert_eq!(app.table.column_widths[0], 500.0);
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::AttributeInput("Owner".to_owned()));
        let _ = app.update(Message::SaveAttribute);
        assert_eq!(app.table.column_widths, [500.0, 240.0, 240.0, 240.0]);
        app.apply_import_result(Err("Cancelled".to_owned()));
        assert_eq!(app.table.column_widths, [500.0, 240.0, 240.0, 240.0]);
        app.apply_import_result(Ok(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/import_valid.xlsx"
        ))
        .to_vec()));
        assert_eq!(app.table.column_widths, defaults);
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
    }

    #[test]
    fn hierarchy_only_package_can_open_and_save_without_changing_its_code() {
        let mut app = App::new(|| {}, |_| {});
        let code = HierarchyCode::parse("1.2").unwrap();
        app.wbs = Some(
            WorkBreakdownStructure::new(
                tree_struct::NodeBuilder::new(crate::model::WorkPackageData::new(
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
                .node(&code)
                .unwrap()
                .content
                .attributes(),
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
        for name in [" ", "Abstract"] {
            let _ = app.update(Message::AttributeInput(name.to_owned()));
            let _ = app.update(Message::SaveAttribute);
            assert!(app.attribute_error.is_some());
            assert!(app.attribute_editor.is_some());
            assert_eq!(app.wbs, before);
        }
        let _ = app.update(Message::AttributeInput("Cost".to_owned()));
        assert!(app.attribute_error.is_none());
        let _ = app.update(Message::SaveAttribute);
        assert!(app.attribute_editor.is_none());
        assert_eq!(
            app.wbs.as_ref().unwrap().attribute_names(),
            ["Abstract", "Description", "Cost"]
        );
    }

    #[test]
    fn cancelling_attribute_edits_does_not_change_data_or_activate_menus() {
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
        assert!(app.shell.open_menu.is_none());
        let _ = app.update(Message::CancelAttribute);
        assert_eq!(app.wbs, before);
        assert!(app.attribute_editor.is_none());
        assert!(app.attribute_error.is_none());
        let _ = app.update(Message::OpenAddAttribute);
        let _ = app.update(Message::AttributeInput("Discard this too".to_owned()));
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
    }

    #[test]
    fn attribute_actions_without_a_workbook_report_an_error() {
        let mut app = App::new(|| {}, |_| {});
        let _ = app.update(Message::OpenAddAttribute);
        assert!(app.attribute_error.is_some());
        assert!(app.attribute_editor.is_none());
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
        let mut state = ShellState::default();
        state.expanded = true;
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
