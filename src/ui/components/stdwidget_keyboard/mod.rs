//! Intercepts keyboard events before they reach a widget's content.

mod widget;

pub(crate) use widget::intercept;

use iced::{Element, Theme, keyboard};

pub(crate) fn capture<Message: 'static, Renderer: iced::advanced::Renderer + 'static>(
    content: Element<'static, Message, Theme, Renderer>,
    key_event: impl Fn(&keyboard::Key, keyboard::Modifiers) -> Option<Message> + 'static,
) -> Element<'static, Message, Theme, Renderer> {
    intercept(content, move |event, _clipboard| match event {
        keyboard::Event::KeyPressed { key, modifiers, .. }
            if !matches!(
                key.as_ref(),
                keyboard::Key::Named(keyboard::key::Named::Escape)
            ) =>
        {
            Some(key_event(key, *modifiers))
        }
        keyboard::Event::KeyReleased { key, .. }
            if !matches!(
                key.as_ref(),
                keyboard::Key::Named(keyboard::key::Named::Escape)
            ) =>
        {
            Some(None)
        }
        _ => None,
    })
}
