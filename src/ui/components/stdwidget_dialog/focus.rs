//! Manages scoped focus movement and blur observation.

use super::NO_ACTIVE_INPUT_ID;
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    widget::{self, Operation, Tree, operation, tree},
};
use iced::{Element, Event, Length, Rectangle, Size, Task, Theme, Vector, keyboard};
use std::any::Any;

pub(crate) fn collect_blurs<Message: Clone + Send + 'static>(scope: &'static str) -> Task<Message> {
    widget::operate(operation::scope(
        widget::Id::new(scope),
        CollectBlur::<Message> {
            messages: Vec::new(),
        },
    ))
    .then(|messages| Task::batch(messages.into_iter().map(Task::done)))
}

pub(crate) fn move_focus<Message: Clone + Send + 'static>(
    scope: &'static str,
    reverse: bool,
) -> Task<Message> {
    widget::operate(focus_operation(widget::Id::new(scope), reverse)).chain(collect_blurs(scope))
}

pub(crate) fn focus_first<Message: Clone + Send + 'static>(scope: &'static str) -> Task<Message> {
    iced::widget::operation::focus(NO_ACTIVE_INPUT_ID).chain(move_focus(scope, false))
}

pub(crate) fn focus_first_owned<Message: Clone + Send + 'static>(scope: String) -> Task<Message> {
    iced::widget::operation::focus(NO_ACTIVE_INPUT_ID)
        .chain(widget::operate(focus_operation(scope.into(), false)))
}

pub(crate) fn observe_blur<'a, Message: Clone + 'static, Renderer: TextRenderer + 'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    message: Message,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(ObserveBlur {
        content: content.into(),
        message,
    })
}

struct FocusAt {
    target: Option<usize>,
    index: usize,
}

impl<T> Operation<T> for FocusAt {
    fn focusable(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        if Some(self.index) == self.target {
            state.focus();
        } else {
            state.unfocus();
        }
        self.index += 1;
    }

    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }
}

fn focus_at(count: operation::focusable::Count, reverse: bool) -> FocusAt {
    let target = if count.total == 0 {
        None
    } else {
        Some(match count.focused {
            Some(index) if reverse => (index + count.total - 1) % count.total,
            Some(index) => (index + 1) % count.total,
            None if reverse => count.total - 1,
            None => 0,
        })
    };
    FocusAt { target, index: 0 }
}

fn focus_forward(count: operation::focusable::Count) -> FocusAt {
    focus_at(count, false)
}

fn focus_backward(count: operation::focusable::Count) -> FocusAt {
    focus_at(count, true)
}

pub(super) fn focus_operation<T: Send + 'static>(
    scope: widget::Id,
    reverse: bool,
) -> impl Operation<T> {
    let next = if reverse {
        focus_backward
    } else {
        focus_forward
    };
    operation::scope(scope, operation::then(operation::focusable::count(), next))
}

struct BlurState<Message> {
    pending: bool,
    message: Message,
}

pub(super) struct CollectBlur<Message> {
    pub(super) messages: Vec<Message>,
}

impl<Message: Clone + Send + 'static> Operation<Vec<Message>> for CollectBlur<Message> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Vec<Message>>)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&widget::Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(state) = state.downcast_mut::<BlurState<Message>>()
            && state.pending
        {
            state.pending = false;
            self.messages.push(state.message.clone());
        }
    }

    fn finish(&self) -> operation::Outcome<Vec<Message>> {
        operation::Outcome::Some(self.messages.clone())
    }
}

struct ObserveBlur<'a, Message, Renderer: TextRenderer> {
    content: Element<'a, Message, Theme, Renderer>,
    message: Message,
}

impl<Message: Clone + 'static, Renderer: TextRenderer> Widget<Message, Theme, Renderer>
    for ObserveBlur<'_, Message, Renderer>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<BlurState<Message>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(BlurState {
            pending: false,
            message: self.message.clone(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<BlurState<Message>>().message = self.message.clone();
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
        op: &mut dyn Operation,
    ) {
        let before = is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, op);
        let after = is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
        let state = tree.state.downcast_mut::<BlurState<Message>>();
        state.pending |= before && !after;
        op.custom(None, layout.bounds(), state);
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
        let can_change_focus = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                })
        );
        if !can_change_focus {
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
            return;
        }
        let before = is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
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
        let after = is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
        if before && !after {
            shell.publish(self.message.clone());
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

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

pub(super) fn is_focused<Message, Renderer: TextRenderer>(
    content: &mut Element<'_, Message, Theme, Renderer>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> bool {
    let mut count = operation::focusable::count();
    content.as_widget_mut().operate(
        tree,
        layout,
        renderer,
        &mut operation::black_box(&mut count),
    );
    matches!(count.finish(), operation::Outcome::Some(count) if count.focused.is_some())
}
