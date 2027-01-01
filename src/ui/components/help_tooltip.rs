use crate::ui::components::stdwidget_dialog;
use crate::ui::style::{Style, panel_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    widget::{Operation, Tree, tree},
};
use iced::widget::{Space, button, column, container, row, text};
use iced::{Element, Event, Fill, Length, Point, Rectangle, Size, Theme, Vector, keyboard, touch};
use std::cell::RefCell;
use std::sync::Arc;

pub(crate) const HELP_WIDTH: f32 = 300.0;
pub(crate) const HELP_TOP_SPACING: f32 = 6.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HelpContent {
    pub(crate) accessible_name: String,
    pub(crate) lines: Vec<String>,
}

impl HelpContent {
    pub(crate) fn new(
        accessible_name: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            accessible_name: accessible_name.into(),
            lines: lines.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HelpEvent {
    Toggle,
    Open,
    Dismiss,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct DialogHelpState {
    open: bool,
}

impl DialogHelpState {
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn update(&mut self, event: HelpEvent) {
        match event {
            HelpEvent::Toggle => self.open = !self.open,
            HelpEvent::Open => self.open = true,
            HelpEvent::Dismiss => self.open = false,
        }
    }
}

pub(crate) struct DialogHelp<'a, Message> {
    pub(crate) content: HelpContent,
    pub(crate) open: bool,
    pub(crate) on_event: Arc<dyn Fn(HelpEvent) -> Message + 'a>,
}

impl<'a, Message> Clone for DialogHelp<'a, Message> {
    fn clone(&self) -> Self {
        Self {
            content: self.content.clone(),
            open: self.open,
            on_event: Arc::clone(&self.on_event),
        }
    }
}

impl<'a, Message> DialogHelp<'a, Message> {
    pub(crate) fn new(
        content: HelpContent,
        open: bool,
        on_event: impl Fn(HelpEvent) -> Message + 'a,
    ) -> Self {
        Self {
            content,
            open,
            on_event: Arc::new(on_event),
        }
    }
}

pub(crate) fn fixed_help_bounds(trigger: Rectangle, help_height: f32) -> Rectangle {
    Rectangle::new(
        Point::new(
            trigger.x + trigger.width - HELP_WIDTH,
            trigger.y + trigger.height + HELP_TOP_SPACING,
        ),
        Size::new(HELP_WIDTH, help_height),
    )
}

pub(crate) fn clipped_help_bounds(viewport: Rectangle, fixed: Rectangle) -> Rectangle {
    fixed.intersection(&viewport).unwrap_or_else(|| Rectangle {
        x: fixed.x,
        y: fixed.y,
        width: 0.0,
        height: 0.0,
    })
}

pub(crate) fn header<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    title: &'static str,
    help: &DialogHelp<'a, Message>,
    id: iced::widget::Id,
) -> Element<'a, Message, Theme, Renderer> {
    let toggle = (help.on_event)(HelpEvent::Toggle);
    let trigger = stdwidget_dialog::focusable_control_with_id(
        button(text("?")).on_press(toggle.clone()).into(),
        toggle,
        Some(id),
    );
    row![text(title), Space::new().width(Fill), trigger,]
        .spacing(Style::DIALOG_ACTION_SPACING)
        .align_y(iced::Alignment::Center)
        .into()
}

pub(crate) fn popover<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    content: &HelpContent,
) -> Element<'a, Message, Theme, Renderer> {
    let mut guidance = column![];
    for line in &content.lines {
        guidance = guidance.push(text(line.clone()));
    }
    let popover = container(guidance)
        .width(HELP_WIDTH)
        .padding(12)
        .clip(true)
        .style(panel_style);
    container(
        row![Space::new().width(Fill), popover]
            .width(Fill)
            .height(iced::Length::Shrink),
    )
    .width(Fill)
    .height(Fill)
    .padding([38.0, 24.0])
    .clip(true)
    .into()
}

/// Keep the same content tree open and closed, observing before any descendant overlay.
pub(crate) fn observe_outside<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    content: Element<'a, Message, Theme, Renderer>,
    help: DialogHelp<'a, Message>,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(HelpObserver { content, help })
}

struct HelpObserver<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    help: DialogHelp<'a, Message>,
}

impl<Message, Renderer: TextRenderer> Widget<Message, Theme, Renderer>
    for HelpObserver<'_, Message, Renderer>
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
        let mut layers = layout.children();
        let base = layers.next();
        let trigger = base
            .and_then(|base| base.children().next())
            .and_then(|column| column.children().next())
            .and_then(|header| header.children().nth(2))
            .map(|trigger| trigger.bounds());
        // The popover container clips to its own layer as well as the viewport.
        let popover = layers.next().and_then(|layer| {
            layer
                .children()
                .next()
                .and_then(|row| row.children().nth(1))
                .and_then(|popover| popover.bounds().intersection(&layer.bounds()))
        });
        let translate = |bounds: Rectangle| Rectangle {
            x: bounds.x + translation.x,
            y: bounds.y + translation.y,
            ..bounds
        };
        let trigger = trigger
            .map(translate)
            .and_then(|bounds| bounds.intersection(viewport));
        let popover = popover
            .map(translate)
            .and_then(|bounds| bounds.intersection(viewport));
        let descendant =
            self.content
                .as_widget_mut()
                .overlay(tree, layout, renderer, viewport, translation);
        let index = descendant
            .as_ref()
            .map_or(1.0, |overlay| overlay.as_overlay().index());
        Some(overlay::Element::new(Box::new(OutsideOverlay {
            nested: RefCell::new(descendant.map(overlay::Nested::new)),
            index,
            open: self.help.open,
            trigger,
            popover,
            on_event: Arc::clone(&self.help.on_event),
        })))
    }
}

struct OutsideOverlay<'a, Message, Renderer: iced::advanced::Renderer> {
    // Overlay::draw and mouse_interaction take &self, but Nested requires &mut self.
    nested: RefCell<Option<overlay::Nested<'a, Message, Theme, Renderer>>>,
    index: f32,
    open: bool,
    trigger: Option<Rectangle>,
    popover: Option<Rectangle>,
    on_event: Arc<dyn Fn(HelpEvent) -> Message + 'a>,
}

impl<Message, Renderer: iced::advanced::Renderer> overlay::Overlay<Message, Theme, Renderer>
    for OutsideOverlay<'_, Message, Renderer>
{
    // Deliberately expose no overlay() descendants: Iced must visit this
    // observer first, then Nested performs its normal single traversal.
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let children = self
            .nested
            .get_mut()
            .as_mut()
            .map(|nested| nested.layout(renderer, bounds))
            .into_iter()
            .collect();
        layout::Node::with_children(bounds, children)
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.open
            && matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                })
            )
        {
            // Let the captured-Escape subscription dismiss help without blurring descendants.
            shell.capture_event();
            return;
        }
        let position = match event {
            Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_)) => {
                cursor.position()
            }
            Event::Touch(
                touch::Event::FingerPressed { position, .. }
                | touch::Event::FingerLifted { position, .. }
                | touch::Event::FingerLost { position, .. },
            ) => Some(*position),
            _ => None,
        };
        if self.open
            && let Some(position) = position
            && !self.trigger.is_some_and(|bounds| bounds.contains(position))
        {
            if self.popover.is_some_and(|bounds| bounds.contains(position)) {
                // Descendant overlays are drawn above the popover. Respect their
                // current hit test, including touch events without a mouse cursor.
                let nested_hit = match (self.nested.get_mut().as_mut(), layout.children().next()) {
                    (Some(nested), Some(layout)) => {
                        nested.mouse_interaction(
                            layout,
                            mouse::Cursor::Available(position),
                            renderer,
                        ) != mouse::Interaction::None
                    }
                    _ => false,
                };
                if !nested_hit {
                    shell.capture_event();
                    return;
                }
            } else if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(_))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            ) {
                shell.publish((self.on_event)(HelpEvent::Dismiss));
            }
        }
        if let (Some(nested), Some(layout)) =
            (self.nested.get_mut().as_mut(), layout.children().next())
        {
            nested.update(event, layout, cursor, renderer, clipboard, shell);
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        if let (Some(nested), Some(layout)) =
            (self.nested.borrow_mut().as_mut(), layout.children().next())
        {
            nested.draw(renderer, theme, style, layout, cursor);
        }
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let (Some(nested), Some(layout)) =
            (self.nested.get_mut().as_mut(), layout.children().next())
        {
            nested.operate(layout, renderer, operation);
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match (self.nested.borrow_mut().as_mut(), layout.children().next()) {
            (Some(nested), Some(layout)) => nested.mouse_interaction(layout, cursor, renderer),
            _ => mouse::Interaction::None,
        }
    }

    fn index(&self) -> f32 {
        self.index
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::ui::components::stdwidget_dialog;
    use iced::advanced::clipboard;

    #[test]
    fn help_content_accepts_borrowed_and_owned_lines() {
        let borrowed = HelpContent::new("Help", ["First", ""]);
        assert_eq!(borrowed.accessible_name, "Help");
        assert_eq!(borrowed.lines, ["First", ""]);

        let dynamic = format!("Example: {}", 42);
        let owned = HelpContent::new("Dynamic", vec![dynamic, "Last".to_owned()]);
        assert_eq!(owned.lines, ["Example: 42", "Last"]);
        assert!(
            HelpContent::new("Empty", std::iter::empty::<&str>())
                .lines
                .is_empty()
        );
    }

    #[test]
    fn help_visibility_transitions_are_idempotent_for_open_and_dismiss() {
        let mut state = DialogHelpState::default();
        assert!(!state.is_open());
        for (event, expected) in [
            (HelpEvent::Dismiss, false),
            (HelpEvent::Open, true),
            (HelpEvent::Open, true),
            (HelpEvent::Toggle, false),
            (HelpEvent::Toggle, true),
            (HelpEvent::Dismiss, false),
            (HelpEvent::Dismiss, false),
        ] {
            state.update(event);
            assert_eq!(state.is_open(), expected);
        }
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
        // its press dismisses help and is not captured.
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
        assert!(!shell.is_event_captured());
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
        assert!(!shell.is_event_captured());
        assert_eq!(messages, ["dismiss"]);

        // A visible trigger point is never treated as popover shield area.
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
        assert!(!shell.is_event_captured());
        assert!(messages.is_empty());
    }
}
