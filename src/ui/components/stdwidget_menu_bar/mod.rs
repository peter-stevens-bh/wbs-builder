//! Defines menu state, messages, and the menu-bar view interface.

mod state;
mod update;
mod view;
pub(crate) use state::{Message, Outcome, State, ViewState};
#[cfg(test)]
pub(crate) use update::reduce;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use update::tab_exits;
pub(crate) use update::{KeyAction, MenuBar};
#[cfg(test)]
pub(crate) use view::{CHECKMARK, command_status};
pub(crate) use view::{EDIT_MENU_ID, FILE_MENU_ID, MenuBarView};
