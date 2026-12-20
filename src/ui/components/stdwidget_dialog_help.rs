//! Dialog-owned help state and composable controls.
//!
//! Wrap only the active dialog once with `on_f1`, and map the help events
//! through its owner. A request is not proof that a panel fits: the owner must
//! arrange placement, modality, focus, and dismissal when integrating help.

use super::stdwidget_dialog;
use crate::ui::style::{DIALOG_FIELD_SPACING, INK};
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    widget::{Operation, Tree},
};
use iced::widget::{Space, column, row, text};
use iced::{Element, Event as IcedEvent, Fill, Length, Rectangle, Size, Theme, Vector, keyboard};

mod measured;
pub(crate) use measured::compose;

pub(crate) const HELP_SCOPE: &str = "active-dialog-help";
pub(crate) const ICON_ID: &str = "active-dialog-help-icon";
pub(crate) const READING_ID: &str = "active-dialog-help-reading";
pub(crate) const SCROLL_ID: &str = "active-dialog-help-scroll";
pub(crate) const HELP_WIDTH: f32 = 320.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Event {
    Request,
    Close,
    Dismiss,
    Opened,
    Unavailable,
    Navigate(bool),
    Position(bool, Option<usize>),
    Scroll(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Effect {
    None,
    Reading,
    Icon,
    Navigate(bool),
    Move(bool),
    ParentFocus(bool),
    Scroll(i32),
}

/// Owned by the active dialog; a request is separate from visible placement.
#[derive(Debug, Clone, Default)]
pub(crate) struct State {
    requested: bool,
    visible: bool,
}

impl State {
    pub(crate) fn update(&mut self, event: Event) -> Effect {
        match event {
            Event::Request => self.requested = true,
            Event::Opened if self.requested && !self.visible => {
                self.visible = true;
                return Effect::Reading;
            }
            Event::Close => {
                self.reset();
                return Effect::Icon;
            }
            Event::Dismiss => self.reset(),
            Event::Unavailable => {
                let visible = self.visible;
                self.reset();
                if visible {
                    return Effect::Icon;
                }
            }
            Event::Navigate(reverse) if self.requested => return Effect::Navigate(reverse),
            Event::Position(reverse, index) if self.requested => {
                if matches!((reverse, index), (false, Some(0)) | (true, Some(1))) {
                    return Effect::Move(reverse);
                }
                self.reset();
                return Effect::ParentFocus(reverse);
            }
            Event::Scroll(amount) if self.requested => return Effect::Scroll(amount),
            _ => {}
        }
        Effect::None
    }

    pub(crate) fn is_requested(&self) -> bool {
        self.requested
    }

    pub(crate) fn reset(&mut self) {
        self.requested = false;
        self.visible = false;
    }
}

pub(crate) fn effect(effect: Effect) -> iced::Task<Event> {
    use iced::advanced::widget::{self, operation};
    match effect {
        Effect::Reading => iced::widget::operation::focus(READING_ID),
        Effect::Icon => iced::widget::operation::focus(ICON_ID),
        Effect::Navigate(reverse) => widget::operate(operation::scope(
            widget::Id::new(HELP_SCOPE),
            operation::focusable::count(),
        ))
        .map(move |count| Event::Position(reverse, count.focused)),
        Effect::Move(reverse) => stdwidget_dialog::move_focus(HELP_SCOPE, reverse),
        Effect::Scroll(amount) => widget::operate(operation::scrollable::scroll_by(
            widget::Id::new(SCROLL_ID),
            operation::scrollable::AbsoluteOffset { x: 0.0, y: amount as f32 },
        )),
        Effect::None | Effect::ParentFocus(_) => iced::Task::none(),
    }
}

pub(crate) fn control<Renderer: TextRenderer + 'static>() -> Element<'static, Event, Theme, Renderer>
{
    use crate::ui::style::{DIALOG_ACTION_PADDING, control_style};
    let button = iced::widget::button(text("?"))
        .padding(DIALOG_ACTION_PADDING)
        .style(|_, status| control_style(status, false, false))
        .on_press(Event::Request);
    stdwidget_dialog::focusable_control_with_id(
        button.into(), Event::Request, Some(iced::widget::Id::new(ICON_ID)),
    )
}

/// Builds the content-sized, scrollable panel; geometry is supplied by its owner.
pub(crate) fn panel<Renderer: TextRenderer + 'static>(
    scope: &'static str,
    width: f32,
    max_height: f32,
    title: &str,
    content: &str,
) -> Element<'static, Event, Theme, Renderer> {
    let reading = iced::widget::scrollable(
        column![
            text(title.to_owned()).size(22).color(INK),
            text(content.to_owned()).size(13).color(INK)
        ].spacing(DIALOG_FIELD_SPACING),
    ).id(SCROLL_ID).width(Fill).height(Length::Shrink);
    stdwidget_dialog::reading_panel(
        scope,
        width,
        max_height,
        stdwidget_dialog::focusable_reading(reading.into(), Event::Scroll(48), READING_ID),
        row![
            Space::new().width(Fill),
            stdwidget_dialog::action("Close", Event::Close, true)
        ],
    )
}

/// Intercepts a single unmodified, non-repeating F1 before the dialog content.
///
/// The caller supplies its mapped request message. Do not mount this boundary
/// around an inactive dialog or install a second global F1 handler.
pub(crate) fn on_f1<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    request: Message,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(F1Boundary {
        content: content.into(),
        request,
    })
}

struct F1Boundary<'a, Message, Renderer: TextRenderer> {
    content: Element<'a, Message, Theme, Renderer>,
    request: Message,
}

impl<Message: Clone, Renderer: TextRenderer> Widget<Message, Theme, Renderer>
    for F1Boundary<'_, Message, Renderer>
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
        event: &IcedEvent,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if !shell.is_event_captured()
            && matches!(
                event,
                IcedEvent::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::F1),
                    modifiers,
                    repeat: false,
                    ..
                }) if modifiers.is_empty()
            )
        {
            shell.publish(self.request.clone());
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

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::{clipboard, layout};
    use iced::keyboard::{
        Key, Modifiers,
        key::{Code, Named, Physical},
    };
    use iced::{Point, event};

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum HostEvent {
        Help(Event),
    }

    fn key(modifiers: Modifiers, repeat: bool) -> IcedEvent {
        let key = Key::Named(Named::F1);
        IcedEvent::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Code(Code::F1),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat,
        })
    }

    fn deliver<Message>(
        widget: &mut Element<'_, Message, Theme, ()>,
        tree: &mut Tree,
        node: &layout::Node,
        event: &IcedEvent,
        cursor: mouse::Cursor,
        messages: &mut Vec<Message>,
    ) -> event::Status {
        let mut shell = Shell::new(messages);
        widget.as_widget_mut().update(
            tree,
            event,
            Layout::new(node),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        shell.event_status()
    }

    fn click<Message>(
        widget: &mut Element<'_, Message, Theme, ()>,
        tree: &mut Tree,
        node: &layout::Node,
        bounds: Rectangle,
        messages: &mut Vec<Message>,
    ) {
        let cursor = mouse::Cursor::Available(Point::new(bounds.center_x(), bounds.center_y()));
        for event in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            deliver(
                widget,
                tree,
                node,
                &IcedEvent::Mouse(event),
                cursor,
                messages,
            );
        }
    }

    fn layout<Message>(
        widget: &mut Element<'_, Message, Theme, ()>,
        tree: &mut Tree,
    ) -> layout::Node {
        widget.as_widget_mut().layout(
            tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(480.0, 300.0)),
        )
    }

    #[test]
    fn icon_and_f1_deliver_one_identical_mapped_request() {
        let icon = control::<()>().map(HostEvent::Help);
        // Even nested boundaries do not publish twice for the same key event.
        let mut widget = on_f1(
            on_f1(icon, HostEvent::Help(Event::Request)),
            HostEvent::Help(Event::Request),
        );
        let mut tree = Tree::new(&widget);
        let node = layout(&mut widget, &mut tree);
        let mut messages = Vec::new();
        click(&mut widget, &mut tree, &node, node.bounds(), &mut messages);
        assert_eq!(messages, [HostEvent::Help(Event::Request)]);
        messages.clear();
        assert_eq!(
            deliver(
                &mut widget,
                &mut tree,
                &node,
                &key(Modifiers::empty(), false),
                mouse::Cursor::Unavailable,
                &mut messages,
            ),
            event::Status::Captured
        );
        assert_eq!(messages, [HostEvent::Help(Event::Request)]);
    }

    #[test]
    fn modified_and_repeating_f1_are_not_requests() {
        let mut widget = on_f1(control::<()>(), Event::Request);
        let mut tree = Tree::new(&widget);
        let node = layout(&mut widget, &mut tree);
        let mut messages = Vec::new();
        for (modifiers, repeat) in [
            (Modifiers::SHIFT, false),
            (Modifiers::CTRL, false),
            (Modifiers::ALT, false),
            (Modifiers::LOGO, false),
            (Modifiers::empty(), true),
        ] {
            assert_eq!(
                deliver(
                    &mut widget,
                    &mut tree,
                    &node,
                    &key(modifiers, repeat),
                    mouse::Cursor::Unavailable,
                    &mut messages,
                ),
                event::Status::Ignored
            );
        }
        assert!(messages.is_empty());
    }

    #[test]
    fn panel_close_and_reset_leave_host_draft_and_errors_untouched() {
        struct Host {
            help: State,
            draft: String,
            error: Option<String>,
        }
        let mut host = Host {
            help: State::default(),
            draft: "draft".into(),
            error: Some("invalid".into()),
        };
        assert!(!host.help.is_requested());
        host.help.update(Event::Request);
        assert!(host.help.is_requested());

        let mut widget: Element<'_, Event, Theme, ()> =
            panel("test-help", 300.0, 200.0, "Help", "Information");
        let mut tree = Tree::new(&widget);
        let node = layout(&mut widget, &mut tree);
        let close = Layout::new(&node)
            .children()
            .next()
            .unwrap()
            .children()
            .nth(1)
            .unwrap()
            .children()
            .nth(1)
            .unwrap()
            .bounds();
        let mut messages = Vec::new();
        click(&mut widget, &mut tree, &node, close, &mut messages);
        assert_eq!(messages, [Event::Close]);
        host.help.update(messages[0]);
        assert!(!host.help.is_requested());
        host.help.update(Event::Request);
        host.help.reset();
        assert!(!host.help.is_requested());
        host.help.update(Event::Request);
        assert!(host.help.is_requested());
        assert_eq!(host.draft, "draft");
        assert_eq!(host.error.as_deref(), Some("invalid"));
    }
}
