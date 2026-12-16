use super::Message;
use iced::{Event, keyboard, mouse, window};

pub(super) fn is_undo_shortcut(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> bool {
    modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo()
        && !modifiers.shift()
        && matches!(key.as_ref(), keyboard::Key::Character(value) if value.eq_ignore_ascii_case("z"))
}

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

pub(super) fn forward_definitions_key(
    event: Event,
    status: iced::event::Status,
    id: window::Id,
) -> Option<Message> {
    if status == iced::event::Status::Captured
        && matches!(
            &event,
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if (modifiers.control() && matches!(key.as_ref(),
                    keyboard::Key::Named(keyboard::key::Named::ArrowUp | keyboard::key::Named::ArrowDown | keyboard::key::Named::Enter)
                    | keyboard::Key::Character("i" | "I" | "d" | "D")))
                    || matches!(key, keyboard::Key::Named(keyboard::key::Named::Tab))
                    || matches!(key, keyboard::Key::Named(keyboard::key::Named::F2 | keyboard::key::Named::F4 | keyboard::key::Named::F9))
        )
    {
        Some(Message::Event(event, id))
    } else {
        None
    }
}
