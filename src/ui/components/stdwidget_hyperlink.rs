//! Shared open-link control for hyperlink displays.

use crate::model::{AttributeDefinitions, AttributeId, AttributeType, WorkPackageId};
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::{Style, control_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Widget, layout, mouse, renderer};
use iced::widget::{button, text, tooltip};
use iced::{Element, Length, Rectangle, Size, Theme};

const ICON_SIZE: f32 = 16.0;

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

struct OpenIcon;

impl<Message, Renderer: iced::advanced::Renderer> Widget<Message, Theme, Renderer> for OpenIcon {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(ICON_SIZE), Length::Fixed(ICON_SIZE))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, ICON_SIZE, ICON_SIZE)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let origin = layout.bounds().position();
        let mut line = |x, y, width, height| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(
                        iced::Point::new(origin.x + x, origin.y + y),
                        Size::new(width, height),
                    ),
                    ..renderer::Quad::default()
                },
                Style::INK,
            );
        };
        line(2.0, 5.0, 1.5, 9.0);
        line(2.0, 12.5, 9.0, 1.5);
        line(9.5, 9.0, 1.5, 5.0);
        line(2.0, 5.0, 5.0, 1.5);
        line(8.0, 2.0, 6.0, 1.5);
        line(12.5, 2.0, 1.5, 6.0);
        for offset in 0..6 {
            let offset = offset as f32;
            line(7.0 + offset, 8.0 - offset, 2.0, 2.0);
        }
    }
}

/// Builds a keyboard-focusable open button with a descriptive tooltip.
pub(crate) fn open_button<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    event: Message,
    package_id: WorkPackageId,
    attribute_id: AttributeId,
) -> Element<'static, Message, Theme, Renderer> {
    open_button_with_id(event, open_control_id(package_id, attribute_id))
}

pub(crate) fn open_button_with_id<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    event: Message,
    id: impl Into<iced::widget::Id>,
) -> Element<'static, Message, Theme, Renderer> {
    let button = button(Element::new(OpenIcon))
        .padding([4, 8])
        .style(|_, status| control_style(status, false, false))
        .on_press(event.clone());
    tooltip(
        stdwidget_dialog::focusable_control_with_id(button.into(), event, Some(id.into())),
        text("Open link"),
        tooltip::Position::Top,
    )
    .into()
}

pub(crate) fn open_control_id(package_id: WorkPackageId, attribute_id: AttributeId) -> String {
    format!("hyperlink-open-{package_id}-{attribute_id}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::{Layout, Shell, clipboard, layout, mouse, widget::Tree};
    use iced::{Event, Point, Rectangle, Size, keyboard};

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
