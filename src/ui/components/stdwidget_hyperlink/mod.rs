//! Shared open-link control for hyperlink displays.

mod view;

pub(crate) use view::{open_button, open_button_with_id};

use crate::model::{AttributeDefinitions, AttributeId, AttributeType, WorkPackageId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LinkChoice {
    pub(crate) id: AttributeId,
    pub(crate) name: String,
}

pub(crate) fn link_choices(definitions: &AttributeDefinitions) -> Vec<LinkChoice> {
    definitions
        .as_slice()
        .iter()
        .filter(|definition| matches!(definition.kind, AttributeType::Hyperlink))
        .map(|definition| LinkChoice {
            id: definition.id,
            name: definition.name.clone(),
        })
        .collect()
}

pub(crate) fn open_control_id(package_id: WorkPackageId, attribute_id: AttributeId) -> String {
    format!("hyperlink-open-{package_id}-{attribute_id}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::{Layout, Shell, clipboard, layout, mouse, widget::Tree};
    use iced::{Element, Event, Point, Rectangle, Size, Theme, keyboard};

    #[test]
    fn open_button_emits_once_for_pointer_and_space() {
        let mut button: Element<'static, &str, Theme, ()> =
            open_button("open", WorkPackageId::new(), AttributeId::new());
        let mut tree = Tree::new(&button);
        let node = button.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(100.0, 100.0)),
        );
        let cursor = mouse::Cursor::Available(Point::new(5.0, 5.0));
        let viewport = Rectangle::with_size(node.size());
        let mut messages = Vec::new();
        for event in [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ] {
            button.as_widget_mut().update(
                &mut tree,
                &event,
                Layout::new(&node),
                cursor,
                &(),
                &mut clipboard::Null,
                &mut Shell::new(&mut messages),
                &viewport,
            );
        }
        assert_eq!(messages, ["open"]);

        messages.clear();
        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        button.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&node),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut Shell::new(&mut messages),
            &viewport,
        );
        assert_eq!(messages, ["open"]);
    }
}
