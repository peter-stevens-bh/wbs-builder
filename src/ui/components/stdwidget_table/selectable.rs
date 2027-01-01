//! Wraps table cells with selection and focus behavior.

use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Theme};

/// Wraps a cell input with selection behavior and optional focusability.
pub(crate) fn selectable_input<'a, Message: Clone + 'a>(
    content: Element<'a, Message>,
    focusable: bool,
    on_press: Message,
) -> Element<'a, Message> {
    Element::new(SelectableInput {
        content,
        focusable,
        on_press,
    })
}

struct SelectableInput<'a, Message> {
    content: Element<'a, Message>,
    focusable: bool,
    on_press: Message,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for SelectableInput<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.focusable {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) && cursor
            .position()
            .is_some_and(|point| viewport.contains(point) && layout.bounds().contains(point))
        {
            shell.publish(self.on_press.clone());
        }
        let translated = translated_mouse_move(event, cursor);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            translated.as_ref().unwrap_or(event),
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }
}

fn translated_mouse_move(event: &Event, cursor: mouse::Cursor) -> Option<Event> {
    // Scrollable translates the cursor but not CursorMoved's position.
    match (event, cursor.position()) {
        (Event::Mouse(mouse::Event::CursorMoved { .. }), Some(position)) => {
            Some(Event::Mouse(mouse::Event::CursorMoved { position }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Point;

    #[test]
    fn mouse_motion_uses_scrolled_content_coordinates() {
        let event = Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(410.0, 192.0),
        });
        let cursor = mouse::Cursor::Available(Point::new(630.0, 192.0));
        assert!(matches!(
            translated_mouse_move(&event, cursor),
            Some(Event::Mouse(mouse::Event::CursorMoved { position }))
                if position == Point::new(630.0, 192.0)
        ));
        assert!(translated_mouse_move(&event, mouse::Cursor::Unavailable).is_none());
    }
}
