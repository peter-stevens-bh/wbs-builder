use crate::import::parse_xls;
use crate::model::WorkPackageData;
use crate::ui::{Action, CommandId, FocusTarget, ImportStatus, MenuId, ShellState};
use iced::{Event, Subscription, Task, keyboard, window};
use std::time::Duration;

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Event(Event),
    Action(Action),
    FirstFrame,
    OpenImport,
    PollImport,
}

pub(crate) struct App {
    pub(crate) shell: ShellState,
    frame_seen: bool,
    on_ready: fn(),
    sync_focus: fn(ShellState),
    pub(crate) work_packages: Vec<WorkPackageData>,
    pub(crate) import_status: ImportStatus,
    pub(crate) import_error: Option<String>,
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
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        let action = match message {
            Message::Action(action) => Some(action),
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
                }
                None
            }
            Message::Event(Event::Window(window::Event::Focused)) => {
                Some(Action::FocusEntered(crate::startup::entry_reverse()))
            }
            Message::Event(Event::Window(window::Event::Unfocused)) => Some(Action::FocusLeft),
            Message::Event(Event::Keyboard(keyboard::Event::KeyPressed {
                key, modifiers, ..
            })) if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
                use keyboard::{Key, key::Named};
                match key.as_ref() {
                    Key::Named(Named::Tab) => Some(Action::Tab(modifiers.shift())),
                    Key::Named(Named::ArrowLeft) => Some(Action::MoveMenu(true)),
                    Key::Named(Named::ArrowRight) => Some(Action::MoveMenu(false)),
                    Key::Named(Named::ArrowUp) => Some(Action::MoveCommand(true)),
                    Key::Named(Named::ArrowDown) => Some(Action::MoveCommand(false)),
                    Key::Named(Named::Enter | Named::Space) | Key::Character(" ") => {
                        Some(Action::Activate)
                    }
                    Key::Named(Named::Escape) => Some(Action::Escape),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(action) = action {
            if action == Action::Execute(CommandId::Import) {
                return Task::done(Message::OpenImport);
            }
            reduce(&mut self.shell, action);
            (self.sync_focus)(self.shell);
        }
        Task::none()
    }

    pub(crate) fn subscription(&self) -> Subscription<Message> {
        let events = iced::event::listen().map(Message::Event);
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
                state.focused_target = Some(FocusTarget::Command(menu.commands()[0]));
            }
        }
        Action::MoveMenu(reverse) => {
            let current = active_menu(state).unwrap_or(MenuId::File);
            let next = MenuId::ALL[step(current.index(), 4, reverse)];
            if state.open_menu.is_some() {
                state.open_menu = Some(next);
                state.focused_target = Some(FocusTarget::Command(next.commands()[0]));
            } else {
                state.focused_target = Some(FocusTarget::Menu(next));
            }
        }
        Action::MoveCommand(reverse) => {
            if let Some(menu) = state.open_menu {
                let commands = menu.commands();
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

    #[test]
    fn failed_import_preserves_existing_work_packages() {
        let mut app = App::new(|| {}, |_| {});
        app.work_packages.push(crate::model::WorkPackageData {
            id: crate::model::WorkPackageId(uuid::Uuid::new_v4()),
            hierarchy_code: crate::model::HierarchyCode::parse("1").unwrap(),
            abstract_text: "Existing".to_owned(),
            description: String::new(),
            parent_id: None,
            children: Vec::new(),
        });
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
