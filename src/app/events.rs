//! Filters Iced events and forwards the keyboard and pointer events the app needs.

use super::Message;
use iced::{Event, keyboard, mouse, window};

/// Recognizes the unmodified Ctrl+Z undo shortcut.
pub(super) fn is_undo_shortcut(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> bool {
    modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo()
        && !modifiers.shift()
        && matches!(key.as_ref(), keyboard::Key::Character(value) if value.eq_ignore_ascii_case("z"))
}

/// Forwards ignored events and selected captured events as app messages.
pub(super) fn forward_event(
    event: Event,
    status: iced::event::Status,
    id: window::Id,
) -> Option<Message> {
    if status == iced::event::Status::Ignored
        || matches!(&event, Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) if is_undo_shortcut(key, *modifiers))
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

/// Forwards a captured Escape key when an editor needs it.
pub(super) fn forward_editor_escape(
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

/// Forwards captured keys used by the definitions editor.
pub(super) fn forward_definitions_key(
    event: Event,
    status: iced::event::Status,
    id: window::Id,
) -> Option<Message> {
    if status == iced::event::Status::Captured
        && matches!(
            &event,
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if crate::ui::components::stdwidget_attribute_editor::forwards_captured_key(key, *modifiers)
        )
    {
        Some(Message::Event(event, id))
    } else {
        None
    }
}
