#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::{Action, CommandId, FocusTarget, MenuId, ShellState, ViewMode};

pub(crate) trait MenuBar {
    fn apply_action(&mut self, action: Action);
    fn close_menu(&mut self);
}

impl MenuBar for ShellState {
    fn apply_action(&mut self, action: Action) {
        reduce(self, action);
    }

    fn close_menu(&mut self) {
        close_menu(self);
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
