//! Builds focusable dialog controls and action buttons.

use super::focus::is_focused;
use crate::ui::style::{DialogStyleExt, Style, control_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, renderer,
    widget::{self, Operation, Tree, operation, tree},
};
use iced::widget::{button, text};
use iced::{Border, Color, Element, Event, Length, Rectangle, Size, Theme, keyboard};

pub(crate) fn action<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    label: &'static str,
    message: Message,
    primary: bool,
) -> Element<'static, Message, Theme, Renderer> {
    let content = button(text(label))
        .padding_dialog_action()
        .style(move |_, status| control_style(status, false, primary))
        .on_press(message.clone())
        .into();
    focusable_control(content, message)
}

pub(crate) fn focusable_control<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    content: Element<'static, Message, Theme, Renderer>,
    message: Message,
) -> Element<'static, Message, Theme, Renderer> {
    focusable_control_with_id(content, message, None)
}

pub(crate) fn focusable_control_with_id<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    content: Element<'a, Message, Theme, Renderer>,
    message: Message,
    id: Option<widget::Id>,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(FocusableAction {
        content,
        on_press: message,
        id,
        expose_content: false,
    })
}

pub(crate) fn help_trigger_id(scope: &'static str) -> widget::Id {
    format!("{scope}-help-trigger").into()
}

pub(crate) fn focusable_control_with_children<
    Message: Clone + 'static,
    Renderer: TextRenderer + 'static,
>(
    content: Element<'static, Message, Theme, Renderer>,
    message: Message,
    id: widget::Id,
) -> Element<'static, Message, Theme, Renderer> {
    Element::new(FocusableAction {
        content,
        on_press: message,
        id: Some(id),
        expose_content: true,
    })
}

#[derive(Default)]
pub(super) struct ActionFocus {
    pub(super) focused: bool,
}

impl operation::Focusable for ActionFocus {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

struct FocusableAction<'a, Message, Renderer: TextRenderer> {
    content: Element<'a, Message, Theme, Renderer>,
    on_press: Message,
    id: Option<widget::Id>,
    expose_content: bool,
}

impl<Message: Clone, Renderer: TextRenderer> Widget<Message, Theme, Renderer>
    for FocusableAction<'_, Message, Renderer>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ActionFocus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ActionFocus::default())
    }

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
        operation.focusable(
            self.id.as_ref(),
            layout.bounds(),
            tree.state.downcast_mut::<ActionFocus>(),
        );
        if self.expose_content {
            operation.traverse(&mut |operation| {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    operation,
                );
            });
        }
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
        if self.expose_content {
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
        let press = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => cursor.position(),
            _ => None,
        };
        if let Some(point) = press {
            let descendant_focused = self.expose_content
                && is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
            let focused =
                viewport.contains(point) && layout.bounds().contains(point) && !descendant_focused;
            let state = tree.state.downcast_mut::<ActionFocus>();
            if state.focused != focused {
                state.focused = focused;
                shell.request_redraw();
            }
        }
        if self.expose_content && shell.is_event_captured() {
            return;
        }
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modifiers,
            repeat: false,
            ..
        }) = event
            && tree.state.downcast_ref::<ActionFocus>().focused
            && !modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo()
            && matches!(
                key.as_ref(),
                keyboard::Key::Named(keyboard::key::Named::Space) | keyboard::Key::Character(" ")
            )
        {
            shell.publish(self.on_press.clone());
            shell.capture_event();
            return;
        }
        if !self.expose_content {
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
        if tree.state.downcast_ref::<ActionFocus>().focused {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: Border {
                        color: Style::ACCENT_FOCUS,
                        width: 1.0,
                        radius: 2.0.into(),
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        }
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
}
