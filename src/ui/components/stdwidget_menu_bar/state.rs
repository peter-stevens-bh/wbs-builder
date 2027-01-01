//! Defines menu state, messages, and view inputs.

#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::{Action, ExportLevel, FocusTarget, MenuId, ShellState, ViewMode};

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
