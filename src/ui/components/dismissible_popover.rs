//! Observes pointer input around a dismissible popover.
//!
//! The widget preserves the caller's content tree while help is open.

use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    widget::{Operation, Tree, tree},
};
use iced::widget::{Id, Space, container, row};
use iced::{Element, Event, Fill, Length, Rectangle, Size, Theme, Vector, keyboard, touch};
use std::sync::Arc;

/// Marks a popover inside a stable content tree.
///
/// The caller owns visibility and places the marked region inside `observe`.
/// The popover is clipped for hit testing to the observed bounds and viewport.
pub(crate) struct DismissiblePopover {
    popover_id: Id,
    open: bool,
    capture_escape: bool,
}

impl DismissiblePopover {
    pub(crate) fn new(open: bool, capture_escape: bool) -> Self {
        Self {
            popover_id: Id::unique(),
            open,
            capture_escape,
        }
    }

    pub(crate) fn popover<'a, Message: 'a, Renderer: TextRenderer + 'a>(
        &self,
        content: Element<'a, Message, Theme, Renderer>,
    ) -> Element<'a, Message, Theme, Renderer> {
        container(content).id(self.popover_id.clone()).into()
    }

    /// Places the marked popover at the top right of its available layer.
    pub(crate) fn top_right<'a, Message: 'a, Renderer: TextRenderer + 'a>(
        &self,
        content: Element<'a, Message, Theme, Renderer>,
        padding: [f32; 2],
    ) -> Element<'a, Message, Theme, Renderer> {
        container(
            row![Space::new().width(Fill), self.popover(content)]
                .width(Fill)
                .height(Length::Shrink),
        )
        .width(Fill)
        .height(Fill)
        .padding(padding)
        .clip(true)
        .into()
    }

    /// Observes the marked region without owning the visibility state.
    ///
    /// Outside presses dismiss without activating the underlying target.
    /// Escape capture requires the owner to handle Escape separately.
    pub(crate) fn observe<'a, Message: 'a, Renderer: TextRenderer + 'a>(
        self,
        content: Element<'a, Message, Theme, Renderer>,
        on_dismiss: impl Fn() -> Message + 'a,
    ) -> Element<'a, Message, Theme, Renderer> {
        Element::new(PopoverObserver {
            content,
            popover: self,
            on_dismiss: Arc::new(on_dismiss),
        })
    }
}

// Forward widget operations directly so opening help does not replace child state.
struct PopoverObserver<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    popover: DismissiblePopover,
    on_dismiss: Arc<dyn Fn() -> Message + 'a>,
}

impl<Message, Renderer: TextRenderer> Widget<Message, Theme, Renderer>
    for PopoverObserver<'_, Message, Renderer>
{
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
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
            .operate(tree, layout, renderer, operation);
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
        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        self.content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        if !self.popover.open {
            return self.content.as_widget_mut().overlay(
                tree,
                layout,
                renderer,
                viewport,
                translation,
            );
        }

        // Find the marked region without depending on layout nesting.
        let mut bounds = PopoverBounds {
            popover_id: &self.popover.popover_id,
            popover: None,
        };
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, &mut bounds);
        let popover = bounds
            .popover
            .and_then(|bounds| bounds.intersection(&layout.bounds()));
        // Overlay events use translated coordinates and the visible viewport.
        let translate = |bounds: Rectangle| Rectangle {
            x: bounds.x + translation.x,
            y: bounds.y + translation.y,
            ..bounds
        };
        let popover = popover
            .map(translate)
            .and_then(|bounds| bounds.intersection(viewport));
        // A hidden choice list must not react to its navigation keys.
        let descendant_active = self
            .content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
            .is_some();
        Some(overlay::Element::new(Box::new(OutsideOverlay {
            capture_escape: self.popover.capture_escape,
            descendant_active,
            popover,
            on_dismiss: Arc::clone(&self.on_dismiss),
        })))
    }
}

struct PopoverBounds<'a> {
    popover_id: &'a Id,
    popover: Option<Rectangle>,
}

impl Operation for PopoverBounds<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(self.popover_id) {
            self.popover = Some(bounds);
        }
    }
}

// While open, this overlay blocks descendant overlays without destroying their state.
struct OutsideOverlay<'a, Message> {
    capture_escape: bool,
    descendant_active: bool,
    popover: Option<Rectangle>,
    on_dismiss: Arc<dyn Fn() -> Message + 'a>,
}

impl<Message, Renderer: iced::advanced::Renderer> overlay::Overlay<Message, Theme, Renderer>
    for OutsideOverlay<'_, Message>
{
    fn layout(&mut self, _renderer: &Renderer, bounds: Size) -> layout::Node {
        layout::Node::new(bounds)
    }

    fn update(
        &mut self,
        event: &Event,
        _layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.capture_escape
            && matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                })
            )
        {
            shell.capture_event();
            return;
        }
        if self.descendant_active
            && matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(
                        keyboard::key::Named::Enter
                            | keyboard::key::Named::ArrowUp
                            | keyboard::key::Named::ArrowDown
                    ),
                    modifiers,
                    ..
                }) if !modifiers.control() && !modifiers.alt() && !modifiers.logo()
            )
        {
            shell.capture_event();
            return;
        }
        let (position, pressed) = match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) => (cursor.position(), true),
            Event::Mouse(mouse::Event::ButtonReleased(_)) => (cursor.position(), false),
            Event::Touch(touch::Event::FingerPressed { position, .. }) => (Some(*position), true),
            Event::Touch(
                touch::Event::FingerLifted { position, .. }
                | touch::Event::FingerLost { position, .. },
            ) => (Some(*position), false),
            _ => return,
        };
        if pressed
            && let Some(position) = position
            && !self.popover.is_some_and(|bounds| bounds.contains(position))
        {
            shell.publish((self.on_dismiss)());
        }
        shell.capture_event();
    }

    fn draw(
        &self,
        _renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
    ) {
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::ui::components::help_tooltip::{DialogHelp, HelpContent, HelpEvent};
    use crate::ui::components::stdwidget_dialog;
    use iced::Point;
    use iced::advanced::clipboard;
    use iced::widget::{column, stack, text};

    #[test]
    fn marked_popover_works_in_a_different_layout() {
        let popover = DismissiblePopover::new(true, false);
        let trigger = container(text("Open")).width(40).height(30);
        let content = popover.popover(container(text("Details")).width(100).height(40).into());
        let mut element: Element<'_, &'static str, Theme, ()> = popover.observe(
            stack![
                column![trigger, Space::new().height(180)]
                    .width(300)
                    .height(200),
                row![
                    Space::new().width(80),
                    column![Space::new().height(60), content]
                ]
            ]
            .into(),
            || "dismiss",
        );
        let mut tree = Tree::new(&element);
        let window = Size::new(300.0, 200.0);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, window),
        );
        let mut overlay = element
            .as_widget_mut()
            .overlay(
                &mut tree,
                Layout::new(&node),
                &(),
                &Rectangle::with_size(window),
                Vector::ZERO,
            )
            .expect("observer overlay");
        let overlay_node = overlay.as_overlay_mut().layout(&(), window);
        let event = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        for (point, captured, expected) in [
            (Point::new(5.0, 5.0), true, Some("dismiss")),
            (Point::new(100.0, 80.0), true, None),
            (Point::new(250.0, 150.0), true, Some("dismiss")),
        ] {
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            overlay.as_overlay_mut().update(
                &event,
                Layout::new(&overlay_node),
                mouse::Cursor::Available(point),
                &(),
                &mut clipboard::Null,
                &mut shell,
            );
            assert_eq!(shell.is_event_captured(), captured);
            assert_eq!(messages, expected.into_iter().collect::<Vec<_>>());
        }

        let key = keyboard::Key::Named(keyboard::key::Named::Escape);
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        overlay.as_overlay_mut().update(
            &event,
            Layout::new(&overlay_node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
        );
        assert!(!shell.is_event_captured());
        assert!(messages.is_empty());
    }

    #[test]
    fn overlay_shields_only_the_translated_visible_popover() {
        // Arrange a real measured help panel, then translate it and clip the
        // popover's lower edge while leaving the trigger visible.
        let help =
            DialogHelp::new(
                HelpContent::new("Help", ["Guidance"; 4]),
                true,
                |event| match event {
                    HelpEvent::Toggle => "toggle",
                    HelpEvent::Open => "open",
                    HelpEvent::Dismiss => "dismiss",
                },
            );
        let mut panel: Element<'_, &'static str, Theme, ()> = stdwidget_dialog::panel_with_help(
            "help-hit-shield-test",
            480.0,
            520.0,
            "Settings",
            Space::new().height(200),
            stdwidget_dialog::save_cancel("save", "cancel"),
            Some(help),
        );
        let mut tree = Tree::new(&panel);
        let window = Size::new(1000.0, 800.0);
        let node =
            panel
                .as_widget_mut()
                .layout(&mut tree, &(), &layout::Limits::new(Size::ZERO, window));
        let translation = Vector::new(29.0, 23.0);

        let mut children = Layout::new(&node).children();
        let base = children.next().expect("panel base layout");
        let trigger = base
            .children()
            .next()
            .expect("panel column")
            .children()
            .next()
            .expect("panel header")
            .children()
            .nth(2)
            .expect("help trigger")
            .bounds();
        let popover_layer = children.next().expect("popover layer");
        let popover = popover_layer
            .children()
            .next()
            .expect("popover container")
            .children()
            .nth(1)
            .expect("measured popover")
            .bounds()
            .intersection(&popover_layer.bounds())
            .expect("popover intersects its layer");
        let translate = |bounds: Rectangle| Rectangle {
            x: bounds.x + translation.x,
            y: bounds.y + translation.y,
            ..bounds
        };
        let translated_trigger = translate(trigger);
        let translated_popover = translate(popover);
        let viewport = Rectangle::new(
            Point::new(translation.x, translation.y),
            Size::new(
                node.size().width,
                translated_popover.y + translated_popover.height - translation.y - 8.0,
            ),
        );
        let visible_popover = translated_popover
            .intersection(&viewport)
            .expect("clipped popover remains visible");
        let inside = visible_popover.center();
        let clipped_away = Point::new(
            translated_popover.center_x(),
            translated_popover.y + translated_popover.height - 4.0,
        );
        let trigger_point = translated_trigger.center();
        let outside = Point::new(
            translated_popover.x + translated_popover.width + 20.0,
            translated_popover.center_y(),
        );
        assert!(viewport.contains(trigger_point));
        assert!(translated_popover.contains(clipped_away));
        assert!(!viewport.contains(clipped_away));
        assert!(!translated_trigger.contains(inside));
        assert!(!translated_popover.contains(outside));
        assert!(!translated_trigger.contains(outside));

        let mut overlay = panel
            .as_widget_mut()
            .overlay(&mut tree, Layout::new(&node), &(), &viewport, translation)
            .expect("help observer supplies its overlay");
        let overlay_node = overlay.as_overlay_mut().layout(&(), window);

        // Act: press and release in the visible measured popover.
        for event in [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ] {
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            overlay.as_overlay_mut().update(
                &event,
                Layout::new(&overlay_node),
                mouse::Cursor::Available(inside),
                &(),
                &mut clipboard::Null,
                &mut shell,
            );
            assert!(shell.is_event_captured());
            assert!(messages.is_empty());
        }

        // A point in the original popover but clipped from view is outside:
        // its press dismisses help and is captured.
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        overlay.as_overlay_mut().update(
            &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Layout::new(&overlay_node),
            mouse::Cursor::Available(clipped_away),
            &(),
            &mut clipboard::Null,
            &mut shell,
        );
        assert!(shell.is_event_captured());
        assert_eq!(messages, ["dismiss"]);

        // A point beyond the measured popover is also outside and dismisses.
        messages.clear();
        let mut shell = Shell::new(&mut messages);
        overlay.as_overlay_mut().update(
            &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Layout::new(&overlay_node),
            mouse::Cursor::Available(outside),
            &(),
            &mut clipboard::Null,
            &mut shell,
        );
        assert!(shell.is_event_captured());
        assert_eq!(messages, ["dismiss"]);

        // A trigger press closes help without reaching the trigger.
        messages.clear();
        let mut shell = Shell::new(&mut messages);
        overlay.as_overlay_mut().update(
            &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Layout::new(&overlay_node),
            mouse::Cursor::Available(trigger_point),
            &(),
            &mut clipboard::Null,
            &mut shell,
        );
        assert!(shell.is_event_captured());
        assert_eq!(messages, ["dismiss"]);
    }
}
