//! Intercepts keyboard events before they reach a widget's content.

use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector, keyboard};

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

pub(crate) fn intercept<Message: 'static, Renderer: iced::advanced::Renderer + 'static>(
    content: Element<'static, Message, Theme, Renderer>,
    key_event: impl Fn(&keyboard::Event, &dyn Clipboard) -> Option<Option<Message>> + 'static,
) -> Element<'static, Message, Theme, Renderer> {
    Element::new(KeyboardInterceptor {
        content,
        key_event: Box::new(key_event),
    })
}

type KeyHandler<Message> = dyn Fn(&keyboard::Event, &dyn Clipboard) -> Option<Option<Message>>;

struct KeyboardInterceptor<Message, Renderer: iced::advanced::Renderer> {
    content: Element<'static, Message, Theme, Renderer>,
    key_event: Box<KeyHandler<Message>>,
}

impl<Message, Renderer: iced::advanced::Renderer> Widget<Message, Theme, Renderer>
    for KeyboardInterceptor<Message, Renderer>
{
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
        renderer: &Renderer,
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
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Keyboard(event) = event
            && let Some(message) = (self.key_event)(event, clipboard)
        {
            if let Some(message) = message {
                shell.publish(message);
            }
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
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

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout<'a>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
