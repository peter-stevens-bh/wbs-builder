use crate::import::parse_xls;
use crate::model::WorkPackageRef;
#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::{Action, CommandId, FocusTarget, ImportStatus, MenuId, ShellState};
use iced::{Event, Subscription, Task, keyboard, window};
use std::time::Duration;

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Event(Event, window::Id),
    Action(Action),
    FirstFrame,
    OpenImport,
    PollImport,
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

pub(crate) struct App {
    pub(crate) shell: ShellState,
    frame_seen: bool,
    on_ready: fn(),
    sync_focus: fn(ShellState),
    pub(crate) work_packages: Vec<WorkPackageRef>,
    pub(crate) import_status: ImportStatus,
    pub(crate) import_error: Option<String>,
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
            work_packages: Vec::new(),
            import_status: ImportStatus::Idle,
            import_error: None,
            #[cfg(target_os = "windows")]
            window_id: None,
            #[cfg(target_os = "windows")]
            maximized: false,
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        if let Message::Event(_, id) = &message {
            #[cfg(target_os = "windows")]
            {
                self.window_id = Some(*id);
            }
            #[cfg(not(target_os = "windows"))]
            let _ = id;
        }
        let action = match message {
            Message::Action(action) => Some(action),
            #[cfg(target_os = "windows")]
            Message::WindowControl(control) => {
                self.shell.open_menu = None;
                self.shell.focused_target = Some(FocusTarget::Window(control));
                return self.window_action(|id| match control {
                    WindowControl::Minimize => window::minimize(id, true),
                    WindowControl::Maximize => window::toggle_maximize(id),
                    WindowControl::Close => window::close(id),
                });
            }
            #[cfg(target_os = "windows")]
            Message::DragWindow => return self.window_action(window::drag),
            #[cfg(target_os = "windows")]
            Message::ResizeWindow(direction) => {
                return self.window_action(|id| window::drag_resize(id, direction));
            }
            #[cfg(target_os = "windows")]
            Message::MaximizedChanged(maximized) => {
                self.maximized = maximized;
                None
            }
            #[cfg(target_os = "windows")]
            Message::WindowIdentified(id) => {
                if id.is_none() {
                    eprintln!("Cannot identify the application window.");
                }
                self.window_id = id;
                None
            }
            Message::OpenImport => {
                #[cfg(target_arch = "wasm32")]
                crate::startup::open_file_picker();
                self.shell.open_menu = None;
                self.import_status = ImportStatus::Reading;
                None
            }
            Message::PollImport => {
                if let Some(result) = crate::startup::take_import_result() {
                    self.apply_import_result(result);
                }
                None
            }
            Message::FirstFrame => {
                if !self.frame_seen {
                    self.frame_seen = true;
                    (self.on_ready)();
                    #[cfg(target_os = "windows")]
                    return window::oldest().map(Message::WindowIdentified);
                }
                None
            }
            #[cfg(target_os = "windows")]
            Message::Event(
                Event::Window(window::Event::Opened { .. } | window::Event::Resized(_)),
                id,
            ) => {
                return window::is_maximized(id).map(Message::MaximizedChanged);
            }
            Message::Event(Event::Window(window::Event::Focused), _) => {
                Some(Action::FocusEntered(crate::startup::entry_reverse()))
            }
            Message::Event(Event::Window(window::Event::Unfocused), _) => Some(Action::FocusLeft),
            Message::Event(
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }),
                _,
            ) if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
                use keyboard::{Key, key::Named};
                match key.as_ref() {
                    Key::Named(Named::Tab) => Some(Action::Tab(modifiers.shift())),
                    Key::Named(Named::ArrowLeft) => Some(Action::MoveMenu(true)),
                    Key::Named(Named::ArrowRight) => Some(Action::MoveMenu(false)),
                    Key::Named(Named::ArrowUp) => Some(Action::MoveCommand(true)),
                    Key::Named(Named::ArrowDown) => Some(Action::MoveCommand(false)),
                    Key::Named(Named::Enter | Named::Space) | Key::Character(" ") => {
                        #[cfg(target_os = "windows")]
                        if let Some(FocusTarget::Window(control)) = self.shell.focused_target {
                            return self.update(Message::WindowControl(control));
                        }
                        Some(Action::Activate)
                    }
                    Key::Named(Named::Escape) => Some(Action::Escape),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(action) = action {
            #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
            let action = if action == Action::Activate
                && self.shell.focused_target
                    == Some(FocusTarget::Command(CommandId::ToggleExpanded))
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
                    return window::toggle_decorations(id)
                        .chain(window::set_min_size(id, min_size));
                }
                #[cfg(target_arch = "wasm32")]
                return Task::none();
            }
            reduce(&mut self.shell, action);
            (self.sync_focus)(self.shell);
        }
        Task::none()
    }

    pub(crate) fn subscription(&self) -> Subscription<Message> {
        let events = iced::event::listen_with(|event, status, id| {
            if status == iced::event::Status::Ignored
                || matches!(
                    event,
                    Event::Window(window::Event::Opened { .. } | window::Event::Resized(_))
                )
            {
                Some(Message::Event(event, id))
            } else {
                None
            }
        });
        let import_poll =
            iced::time::every(Duration::from_millis(100)).map(|_| Message::PollImport);
        if self.frame_seen {
            Subscription::batch([events, import_poll])
        } else {
            Subscription::batch([
                events,
                import_poll,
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
        match result {
            Ok(bytes) => match parse_xls(&bytes) {
                Ok(imported) => {
                    self.work_packages = imported.rows;
                    self.import_status = ImportStatus::Imported;
                    self.import_error = None;
                }
                Err(error) => {
                    self.import_status = ImportStatus::Error;
                    self.import_error = Some(error.to_string());
                }
            },
            Err(error) => {
                self.import_status = ImportStatus::Error;
                self.import_error = Some(error);
            }
        }
    }
}

pub(crate) fn reduce(state: &mut ShellState, action: Action) {
    if state.about_open {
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
        return;
    }

    match action {
        Action::Toggle(menu) => {
            if state.open_menu == Some(menu) {
                close_menu(state);
            } else {
                state.open_menu = Some(menu);
                state.focused_target = Some(
                    menu.commands()
                        .first()
                        .copied()
                        .map(FocusTarget::Command)
                        .unwrap_or(FocusTarget::Menu(menu)),
                );
            }
        }
        Action::MoveMenu(reverse) => {
            let current = active_menu(state).unwrap_or(MenuId::File);
            let next = MenuId::ALL[step(current.index(), 4, reverse)];
            if state.open_menu.is_some() {
                state.open_menu = Some(next);
                state.focused_target = Some(
                    next.commands()
                        .first()
                        .copied()
                        .map(FocusTarget::Command)
                        .unwrap_or(FocusTarget::Menu(next)),
                );
            } else {
                state.focused_target = Some(FocusTarget::Menu(next));
            }
        }
        Action::MoveCommand(reverse) => {
            if let Some(menu) = state.open_menu {
                let commands = menu.commands();
                if commands.is_empty() {
                    return;
                }
                let current = commands
                    .iter()
                    .position(|&command| {
                        state.focused_target == Some(FocusTarget::Command(command))
                    })
                    .unwrap_or(0);
                state.focused_target = Some(FocusTarget::Command(
                    commands[step(current, commands.len(), reverse)],
                ));
            } else {
                let menu = active_menu(state).unwrap_or(MenuId::File);
                reduce(state, Action::Toggle(menu));
            }
        }
        Action::Activate => match state.focused_target {
            Some(FocusTarget::Menu(menu)) => reduce(state, Action::Toggle(menu)),
            Some(FocusTarget::Command(command)) => reduce(state, Action::Execute(command)),
            _ => {}
        },
        Action::Execute(command) => {
            if command.enabled()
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
        Action::Escape | Action::Outside => close_menu(state),
        Action::Tab(reverse) => {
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
        let _ = app.update(Message::Action(Action::MoveCommand(false)));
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
        app.work_packages
            .push(std::rc::Rc::new(std::cell::RefCell::new(
                crate::model::WorkPackageNode {
                    content: crate::model::WorkPackageData {
                        id: crate::model::WorkPackageId(uuid::Uuid::new_v4()),
                        hierarchy_code: crate::model::HierarchyCode::parse("1").unwrap(),
                        abstract_text: "Existing".to_owned(),
                        description: String::new(),
                    },
                    parent_id: None,
                    child_ids: Vec::new(),
                    parent: None,
                    children: Vec::new(),
                },
            )));
        let before = app.work_packages.clone();
        app.apply_import_result(Err("Selected file could not be read.".to_owned()));
        assert_eq!(app.work_packages, before);
        assert_eq!(app.import_status, ImportStatus::Error);
        assert!(app.import_error.is_some());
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
    fn empty_view_menu_supports_keyboard_navigation() {
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(MenuId::Edit));
        reduce(&mut state, Action::MoveMenu(false));
        assert_eq!(state.open_menu, Some(MenuId::View));
        assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::View)));
        reduce(&mut state, Action::MoveCommand(false));
        reduce(&mut state, Action::MoveMenu(false));
        assert_eq!(state.open_menu, Some(MenuId::Help));
        reduce(&mut state, Action::Toggle(MenuId::View));
        reduce(&mut state, Action::MoveCommand(true));
        assert_eq!(state.focused_target, Some(FocusTarget::Menu(MenuId::View)));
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
