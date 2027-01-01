//! Adapts the active type-settings component to the attribute editor's parent events.

mod adapter;
mod state;
mod update;
mod view;

pub(crate) use adapter::SettingsMessage;
pub(super) use state::SettingsDialog;
