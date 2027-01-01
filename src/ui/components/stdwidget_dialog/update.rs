//! Maps keyboard input to dialog and help actions.

use super::{DialogAction, HelpEvent, SettingsKeyAction};
use iced::keyboard;

pub(crate) fn settings_key_action(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
    help_open: bool,
    has_help: impl FnOnce() -> bool,
) -> Option<SettingsKeyAction> {
    use keyboard::{Key, key::Named};

    if matches!(key.as_ref(), Key::Named(Named::F1)) && has_help() {
        return Some(SettingsKeyAction::Help(HelpEvent::Open));
    }
    if matches!(key.as_ref(), Key::Named(Named::Escape)) && help_open {
        return Some(SettingsKeyAction::Help(HelpEvent::Dismiss));
    }
    dialog_key_action(key, modifiers).map(SettingsKeyAction::Dialog)
}

pub(crate) fn settings_key_event<Message>(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
    help_open: bool,
    has_help: impl FnOnce() -> bool,
    on_help: impl FnOnce(HelpEvent) -> Message,
    on_dialog: impl FnOnce(DialogAction) -> Message,
) -> Option<Message> {
    match settings_key_action(key, modifiers, help_open, has_help)? {
        SettingsKeyAction::Help(event) => Some(on_help(event)),
        SettingsKeyAction::Dialog(action) => Some(on_dialog(action)),
    }
}

pub(crate) fn dialog_key_action(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
) -> Option<DialogAction> {
    use keyboard::{Key, key::Named};

    match key.as_ref() {
        Key::Named(Named::Escape) => Some(DialogAction::Cancel),
        Key::Named(Named::Enter) if modifiers.control() => Some(DialogAction::Save),
        _ => navigation_direction(key, modifiers).map(DialogAction::MoveFocus),
    }
}

pub(crate) fn navigation_direction(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
) -> Option<bool> {
    use keyboard::{Key, key::Named};
    if modifiers.control() || modifiers.alt() || modifiers.logo() {
        return None;
    }
    match key.as_ref() {
        Key::Named(Named::Tab) => Some(modifiers.shift()),
        Key::Named(Named::ArrowUp) => Some(true),
        Key::Named(Named::Enter | Named::ArrowDown) => Some(false),
        _ => None,
    }
}
