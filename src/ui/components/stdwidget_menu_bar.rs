//! Defines menu state, messages, and the menu-bar view interface.

#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::{Action, ExportLevel, FocusTarget, MenuId, ShellState, ViewMode};

mod update;
mod view;
#[cfg(test)]
pub(crate) use update::reduce;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use update::tab_exits;
pub(crate) use update::{KeyAction, MenuBar};
#[cfg(test)]
pub(crate) use view::{CHECKMARK, command_status};
pub(crate) use view::{EDIT_MENU_ID, FILE_MENU_ID};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct State {
    pub(crate) open_menu: Option<MenuId>,
    pub(crate) focused_target: Option<FocusTarget>,
    pub(crate) export_level: ExportLevel,
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Action(Action),
    #[cfg(target_os = "windows")]
    WindowControl(WindowControl),
    #[cfg(target_os = "windows")]
    DragWindow,
}

pub(crate) enum Outcome {
    None,
    #[cfg(target_os = "windows")]
    WindowControl(WindowControl),
    #[cfg(target_os = "windows")]
    DragWindow,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ViewState {
    pub(crate) menu: State,
    pub(crate) view_mode: ViewMode,
    pub(crate) has_wbs: bool,
    pub(crate) expanded: bool,
}

impl From<ShellState> for ViewState {
    fn from(shell: ShellState) -> Self {
        Self {
            menu: shell.menu,
            view_mode: shell.view_mode,
            has_wbs: false,
            #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
            expanded: shell.expanded,
            #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
            expanded: false,
        }
    }
}

pub(crate) struct MenuBarView {
    pub(crate) state: ViewState,
    pub(crate) menu_width: f32,
    pub(crate) bar_height: f32,
    pub(crate) overlay_offset: f32,
    pub(crate) width: f32,
    pub(crate) can_undo: bool,
    #[cfg(target_os = "windows")]
    pub(crate) maximized: bool,
}

impl MenuBarView {
    /// Builds the menu bar with the current shell and layout state.
    pub(crate) fn view(&self) -> iced::Element<'static, Message> {
        view::menu_bar(
            self.state,
            self.state.expanded,
            self.menu_width,
            self.bar_height,
            self.width,
            #[cfg(target_os = "windows")]
            self.maximized,
        )
    }

    /// Builds the overlay for the requested open menu.
    pub(crate) fn overlay(&self, menu: MenuId) -> iced::Element<'static, Message> {
        view::menu_overlay(
            self.state,
            menu,
            self.state.expanded,
            self.menu_width,
            view::overlay_top(self.bar_height, self.overlay_offset),
            self.width,
            self.can_undo,
        )
    }
}
