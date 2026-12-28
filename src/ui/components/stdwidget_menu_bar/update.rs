//! Updates menu state and interprets menu keyboard actions.

use super::{Message, Outcome, State};
#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::{Action, CommandId, ExportLevel, FocusTarget, MenuId, ShellState, ViewMode};
use iced::keyboard;

/// Defines menu state updates and keyboard interpretation.
pub(crate) trait MenuBar {
    /// Updates menu state with the supplied shell context.
    fn update(&mut self, message: Message, context: &mut Context<'_>) -> Outcome;
    /// Closes the open menu and restores focus to its menu label.
    fn close_menu(&mut self);
    /// Maps a supported key press to a menu or window action.
    fn key_action(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<KeyAction>;
}

pub(crate) enum KeyAction {
    Action(Action),
    #[cfg(target_os = "windows")]
    Window(WindowControl),
}

pub(crate) struct Context<'a> {
    pub(crate) about_open: &'a mut bool,
    pub(crate) attributes_open: &'a mut bool,
    pub(crate) view_mode: &'a mut ViewMode,
    #[cfg(target_os = "windows")]
    pub(crate) expanded: bool,
}

impl ShellState {
    /// Applies a menu action to shell state.
    pub(crate) fn apply_menu_action(&mut self, action: Action) {
        match self.update_menu(Message::Action(action)) {
            Outcome::None => {}
            #[cfg(target_os = "windows")]
            Outcome::WindowControl(_) | Outcome::DragWindow => {
                unreachable!("an action cannot produce a window outcome")
            }
        }
    }

    /// Updates the menu with the current shell context and returns its outcome.
    pub(crate) fn update_menu(&mut self, message: Message) -> Outcome {
        let mut context = Context {
            about_open: &mut self.about_open,
            attributes_open: &mut self.attributes_open,
            view_mode: &mut self.view_mode,
            #[cfg(target_os = "windows")]
            expanded: self.expanded,
        };
        self.menu.update(message, &mut context)
    }
}

impl MenuBar for State {
    fn update(&mut self, message: Message, context: &mut Context<'_>) -> Outcome {
        match message {
            Message::Action(action) => {
                reduce_state(self, context, action);
                Outcome::None
            }
            #[cfg(target_os = "windows")]
            Message::WindowControl(control) => Outcome::WindowControl(control),
            #[cfg(target_os = "windows")]
            Message::DragWindow => Outcome::DragWindow,
        }
    }

    fn close_menu(&mut self) {
        close_menu(self);
    }

    fn key_action(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<KeyAction> {
        if modifiers.control() || modifiers.alt() || modifiers.logo() {
            return None;
        }
        use keyboard::{Key, key::Named};
        let action = match key.as_ref() {
            Key::Named(Named::Tab) => Action::Tab(modifiers.shift()),
            Key::Named(Named::ArrowLeft) if self.export_level != ExportLevel::Root => {
                Action::ExportBack
            }
            Key::Named(Named::ArrowLeft) => Action::MoveMenu(true),
            Key::Named(Named::ArrowRight)
                if matches!(
                    self.focused_target,
                    Some(FocusTarget::Command(
                        CommandId::Export | CommandId::ExportMarkdown | CommandId::ExportTree
                    ))
                ) =>
            {
                Action::Activate
            }
            Key::Named(Named::ArrowRight) => Action::MoveMenu(false),
            Key::Named(Named::ArrowUp) => Action::MoveCommand(true),
            Key::Named(Named::ArrowDown) => Action::MoveCommand(false),
            Key::Named(Named::Enter | Named::Space) | Key::Character(" ") => {
                #[cfg(target_os = "windows")]
                if let Some(FocusTarget::Window(control)) = self.focused_target {
                    return Some(KeyAction::Window(control));
                }
                Action::Activate
            }
            Key::Named(Named::Escape) => Action::Escape,
            _ => return None,
        };
        Some(KeyAction::Action(action))
    }
}

#[cfg(test)]
/// Applies a menu action to shell state for tests.
pub(crate) fn reduce(state: &mut ShellState, action: Action) {
    state.apply_menu_action(action);
}

fn reduce_state(state: &mut State, context: &mut Context<'_>, action: Action) {
    if *context.attributes_open {
        reduce_attributes(state, context, action);
        return;
    }
    if *context.about_open {
        reduce_about(state, context, action);
        return;
    }
    match action {
        Action::Toggle(menu) => toggle_menu(state, menu),
        Action::MoveMenu(reverse) => move_menu(state, reverse),
        Action::MoveCommand(reverse) => move_command(state, reverse),
        Action::ExportBack => export_back(state),
        Action::Activate => match state.focused_target {
            Some(FocusTarget::Menu(menu)) => reduce_state(state, context, Action::Toggle(menu)),
            Some(FocusTarget::Command(command)) => {
                reduce_state(state, context, Action::Execute(command))
            }
            Some(FocusTarget::AddAttribute) => {
                *context.attributes_open = true;
                state.focused_target = Some(FocusTarget::AttributesClose);
            }
            _ => {}
        },
        Action::Execute(command) => execute_command(state, context, command),
        Action::Escape | Action::Outside => close_menu(state),
        Action::Tab(reverse) => tab(state, context, reverse),
        Action::FocusEntered(reverse) => {
            state.open_menu = None;
            state.export_level = ExportLevel::Root;
            state.focused_target = Some(FocusTarget::Menu(if reverse {
                MenuId::Help
            } else {
                MenuId::File
            }));
        }
        Action::FocusLeft => {
            state.open_menu = None;
            state.export_level = ExportLevel::Root;
            state.focused_target = None;
        }
        Action::CloseAbout | Action::CloseAttributes => {}
    }
}

fn reduce_attributes(state: &mut State, context: &mut Context<'_>, action: Action) {
    match action {
        Action::Escape | Action::CloseAttributes | Action::Activate => {
            *context.attributes_open = false;
            state.focused_target = Some(FocusTarget::Menu(MenuId::Edit));
        }
        Action::FocusLeft => state.focused_target = None,
        Action::FocusEntered(_) | Action::Tab(_) => {
            state.focused_target = Some(FocusTarget::AttributesClose)
        }
        _ => {}
    }
}

fn reduce_about(state: &mut State, context: &mut Context<'_>, action: Action) {
    match action {
        Action::Escape | Action::CloseAbout | Action::Activate => {
            *context.about_open = false;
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

fn toggle_menu(state: &mut State, menu: MenuId) {
    if state.open_menu == Some(menu) {
        close_menu(state);
    } else {
        state.export_level = ExportLevel::Root;
        state.open_menu = Some(menu);
        state.focused_target = Some(first_menu_target(menu));
    }
}

fn move_menu(state: &mut State, reverse: bool) {
    let current = active_menu(state).unwrap_or(MenuId::File);
    let next = MenuId::ALL[step(current.index(), 4, reverse)];
    if state.open_menu.is_some() {
        state.export_level = ExportLevel::Root;
        state.open_menu = Some(next);
        state.focused_target = Some(first_menu_target(next));
    } else {
        state.focused_target = Some(FocusTarget::Menu(next));
    }
}

fn move_command(state: &mut State, reverse: bool) {
    if let Some(menu) = state.open_menu {
        let submenu;
        let commands = if menu == MenuId::File {
            submenu = match state.export_level {
                ExportLevel::Root => menu.commands().to_vec(),
                ExportLevel::Export => vec![CommandId::ExportMarkdown],
                ExportLevel::Markdown => vec![CommandId::ExportTree],
                ExportLevel::Tree => vec![CommandId::ExportMermaid],
            };
            submenu.as_slice()
        } else {
            menu.commands()
        };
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
        toggle_menu(state, menu);
    }
}

fn execute_command(state: &mut State, context: &mut Context<'_>, command: CommandId) {
    if command == CommandId::Export && state.open_menu == Some(MenuId::File) {
        state.export_level = ExportLevel::Export;
        state.focused_target = Some(FocusTarget::Command(CommandId::ExportMarkdown));
    } else if command == CommandId::ExportMarkdown
        && state.open_menu == Some(MenuId::File)
        && state.export_level == ExportLevel::Export
    {
        state.export_level = ExportLevel::Markdown;
        state.focused_target = Some(FocusTarget::Command(CommandId::ExportTree));
    } else if command == CommandId::ExportTree
        && state.open_menu == Some(MenuId::File)
        && state.export_level == ExportLevel::Markdown
    {
        state.export_level = ExportLevel::Tree;
        state.focused_target = Some(FocusTarget::Command(CommandId::ExportMermaid));
    } else if command == CommandId::ExportMermaid
        && state.open_menu == Some(MenuId::File)
        && state.export_level == ExportLevel::Tree
    {
        close_menu(state);
    } else if command == CommandId::Attributes && state.open_menu == Some(MenuId::Edit) {
        state.open_menu = None;
        *context.attributes_open = true;
        state.focused_target = Some(FocusTarget::AttributesClose);
    } else if command == CommandId::ToggleTree && state.open_menu == Some(MenuId::View) {
        *context.view_mode = match *context.view_mode {
            ViewMode::Grid => ViewMode::Tree,
            ViewMode::Tree => ViewMode::Grid,
        };
        close_menu(state);
    } else if command.enabled()
        && state.open_menu == Some(MenuId::Help)
        && command == CommandId::About
    {
        state.open_menu = None;
        *context.about_open = true;
        state.focused_target = Some(FocusTarget::AboutClose);
    } else if matches!(
        command,
        CommandId::New
            | CommandId::Open
            | CommandId::Import
            | CommandId::Save
            | CommandId::SaveAs
            | CommandId::Close
    ) {
        state.open_menu = None;
        state.focused_target = Some(FocusTarget::Menu(MenuId::File));
    }
}

fn tab(state: &mut State, _context: &mut Context<'_>, reverse: bool) {
    #[cfg(target_os = "windows")]
    if let Some(target) = native_tab_target(state, _context.expanded, reverse) {
        state.open_menu = None;
        state.focused_target = Some(target);
        return;
    }
    let menu = active_menu(state);
    state.open_menu = None;
    state.export_level = ExportLevel::Root;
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
fn native_tab_target(state: &State, expanded: bool, reverse: bool) -> Option<FocusTarget> {
    if !expanded {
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

fn active_menu(state: &State) -> Option<MenuId> {
    state.open_menu.or(match state.focused_target {
        Some(FocusTarget::Menu(menu)) => Some(menu),
        _ => None,
    })
}

#[cfg(any(target_arch = "wasm32", test))]
/// Reports whether tabbing in the given direction leaves the shell.
pub(crate) fn tab_exits(state: ShellState, reverse: bool) -> bool {
    !state.about_open
        && !state.attributes_open
        && active_menu(&state.menu)
            .is_none_or(|menu| menu == if reverse { MenuId::File } else { MenuId::Help })
}

fn close_menu(state: &mut State) {
    if let Some(menu) = state.open_menu.take() {
        state.export_level = ExportLevel::Root;
        state.focused_target = Some(FocusTarget::Menu(menu));
    }
}

fn export_back(state: &mut State) {
    match state.export_level {
        ExportLevel::Root => {}
        ExportLevel::Export => {
            state.export_level = ExportLevel::Root;
            state.focused_target = Some(FocusTarget::Command(CommandId::Export));
        }
        ExportLevel::Markdown => {
            state.export_level = ExportLevel::Export;
            state.focused_target = Some(FocusTarget::Command(CommandId::ExportMarkdown));
        }
        ExportLevel::Tree => {
            state.export_level = ExportLevel::Markdown;
            state.focused_target = Some(FocusTarget::Command(CommandId::ExportTree));
        }
    }
}

fn step(index: usize, length: usize, reverse: bool) -> usize {
    (index + if reverse { length - 1 } else { 1 }) % length
}

#[cfg(test)]
mod tests {
    use super::*;
    use keyboard::{Key, Modifiers, key::Named};

    #[test]
    fn menu_interprets_navigation_keys_without_claiming_modified_shortcuts() {
        let state = State::default();
        assert!(matches!(
            state.key_action(&Key::Named(Named::Tab), Modifiers::SHIFT),
            Some(KeyAction::Action(Action::Tab(true)))
        ));
        assert!(matches!(
            state.key_action(&Key::Named(Named::ArrowDown), Modifiers::empty()),
            Some(KeyAction::Action(Action::MoveCommand(false)))
        ));
        assert!(
            state
                .key_action(&Key::Named(Named::ArrowDown), Modifiers::CTRL)
                .is_none()
        );
    }

    #[test]
    fn export_submenu_supports_forward_activation_and_back_navigation() {
        let mut shell = ShellState::default();
        reduce(&mut shell, Action::Toggle(MenuId::File));
        reduce(&mut shell, Action::Execute(CommandId::Export));
        assert_eq!(shell.menu.export_level, ExportLevel::Export);
        assert_eq!(
            shell.menu.focused_target,
            Some(FocusTarget::Command(CommandId::ExportMarkdown))
        );
        reduce(&mut shell, Action::Execute(CommandId::ExportMarkdown));
        assert_eq!(shell.menu.export_level, ExportLevel::Markdown);
        assert_eq!(
            shell.menu.focused_target,
            Some(FocusTarget::Command(CommandId::ExportTree))
        );
        reduce(&mut shell, Action::Execute(CommandId::ExportTree));
        assert_eq!(shell.menu.export_level, ExportLevel::Tree);
        assert_eq!(
            shell.menu.focused_target,
            Some(FocusTarget::Command(CommandId::ExportMermaid))
        );
        reduce(&mut shell, Action::ExportBack);
        assert_eq!(shell.menu.export_level, ExportLevel::Markdown);
        reduce(&mut shell, Action::Execute(CommandId::ExportTree));
        reduce(&mut shell, Action::Execute(CommandId::ExportMermaid));
        assert_eq!(shell.menu.open_menu, None);
        assert_eq!(shell.menu.export_level, ExportLevel::Root);
    }

    #[test]
    fn leaving_the_menu_clears_the_export_submenu_path() {
        let mut shell = ShellState::default();
        reduce(&mut shell, Action::Toggle(MenuId::File));
        reduce(&mut shell, Action::Execute(CommandId::Export));
        reduce(&mut shell, Action::Tab(false));
        assert_eq!(shell.menu.open_menu, None);
        assert_eq!(shell.menu.export_level, ExportLevel::Root);
        reduce(&mut shell, Action::Toggle(MenuId::File));
        assert_eq!(shell.menu.export_level, ExportLevel::Root);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn activation_targets_the_focused_window_control() {
        let state = State {
            focused_target: Some(FocusTarget::Window(WindowControl::Maximize)),
            ..State::default()
        };
        assert!(matches!(
            state.key_action(&Key::Named(Named::Enter), Modifiers::empty()),
            Some(KeyAction::Window(WindowControl::Maximize))
        ));
    }
}
