use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer, widget::Tree};
use iced::{Element, Event, Length, Rectangle, Size, Theme, mouse, touch};

use crate::ui::style::{DIALOG_SECTION_SPACING, DIALOG_SETTINGS_HEIGHT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // Placement is consumed only by the not-yet-wired composite.
pub(crate) enum Placement {
    Right,
    Left,
    Below,
}

#[allow(dead_code)] // Used by the not-yet-wired composite layout.
const HELP_PANEL_WIDTH: f32 = 320.0;

/// Unwired T-02 seam. Operation, overlay and help dismissal integration remain
/// necessary before this composite can be exposed to the application.
#[allow(dead_code)]
pub(crate) struct MeasuredComposite<Message, Renderer: TextRenderer> {
    parent: Element<'static, Message, Theme, Renderer>,
    child: Element<'static, Message, Theme, Renderer>,
    help: Element<'static, Message, Theme, Renderer>,
}

// The composite is intentionally not exposed to the application yet. Its
// layout and bounded event delegation are independently tested.
#[allow(dead_code)]
impl<Message, Renderer: TextRenderer> MeasuredComposite<Message, Renderer> {
    pub(crate) fn new(
        parent: Element<'static, Message, Theme, Renderer>,
        child: Element<'static, Message, Theme, Renderer>,
        help: Element<'static, Message, Theme, Renderer>,
    ) -> Self {
        Self {
            parent,
            child,
            help,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for MeasuredComposite<Message, Renderer>
where
    Renderer: TextRenderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(&self.parent),
            Tree::new(&self.child),
            Tree::new(&self.help),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.parent, &self.child, &self.help]);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.max();
        let child_limits = layout::Limits::new(Size::ZERO, size);
        let parent =
            self.parent
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &child_limits);
        let child =
            self.child
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, &child_limits);
        let parent = center(parent, size);
        let child = center(child, size);
        let parent_bounds = parent.bounds();
        let child_bounds = child.bounds();

        let help = [Placement::Right, Placement::Left, Placement::Below]
            .into_iter()
            .find_map(|placement| {
                let available = candidate_space(placement, size, parent_bounds, child_bounds)?;
                if available.width < HELP_PANEL_WIDTH || available.height <= 0.0 {
                    return None;
                }

                let max_size = Size::new(
                    HELP_PANEL_WIDTH,
                    available.height.min(DIALOG_SETTINGS_HEIGHT),
                );
                let help = self.help.as_widget_mut().layout(
                    &mut tree.children[2],
                    renderer,
                    &layout::Limits::new(Size::ZERO, max_size),
                );
                if !usable_help_layout(&help, max_size) {
                    return None;
                }

                let help_size = help.size();
                let position =
                    candidate_position(placement, size, parent_bounds, child_bounds, help_size);
                let help = help.move_to(position);
                let bounds = help.bounds();
                (inside(bounds, Rectangle::new(iced::Point::ORIGIN, size))
                    && !overlaps(bounds, parent_bounds)
                    && !overlaps(bounds, child_bounds))
                .then_some(help)
            })
            .unwrap_or_else(|| layout::Node::new(Size::ZERO));

        layout::Node::with_children(size, vec![parent, child, help])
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
        let visible = layout.bounds().intersection(viewport);
        let touch_position = match event {
            Event::Touch(
                touch::Event::FingerPressed { position, .. }
                | touch::Event::FingerMoved { position, .. }
                | touch::Event::FingerLifted { position, .. }
                | touch::Event::FingerLost { position, .. },
            ) => Some(*position),
            _ => None,
        };
        let pointer_inside = visible.is_some_and(|bounds| {
            touch_position.map_or_else(|| cursor.is_over(bounds), |point| bounds.contains(point))
        });
        // A clipped pointer must not activate a descendant. Still send
        // releases and other events so widgets can clear their interaction
        // state, just as a release outside a button clears its pressed state.
        let cursor = match (event, touch_position, cursor) {
            (Event::Mouse(_) | Event::Touch(_), _, _) if !pointer_inside => {
                mouse::Cursor::Unavailable
            }
            (Event::Touch(_), Some(position), mouse::Cursor::Available(_)) => {
                mouse::Cursor::Available(position)
            }
            _ => cursor,
        };
        // Do not start a clipped gesture or blur focused descendants. Touch
        // widgets may also inspect the event position directly.
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && !pointer_inside
        {
            return;
        }

        let mut layouts = layout.children();
        let (Some(_parent), Some(child), Some(help)) =
            (layouts.next(), layouts.next(), layouts.next())
        else {
            return;
        };
        if has_area(help.bounds()) {
            self.help.as_widget_mut().update(
                &mut tree.children[2],
                event,
                help,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
            if shell.is_event_captured() {
                return;
            }
        }
        self.child.as_widget_mut().update(
            &mut tree.children[1],
            event,
            child,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if !shell.is_event_captured()
            && pointer_inside
            && matches!(event, Event::Mouse(_) | Event::Touch(_))
        {
            // The nested modal barrier sits below the active child and help,
            // but above the Attributes panel.
            shell.capture_event();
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
        let mut children = layout.children();
        if let (Some(parent_layout), Some(child_layout), Some(help_layout)) =
            (children.next(), children.next(), children.next())
        {
            self.parent.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                parent_layout,
                cursor,
                viewport,
            );
            self.child.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                child_layout,
                cursor,
                viewport,
            );
            if has_area(help_layout.bounds()) {
                self.help.as_widget().draw(
                    &tree.children[2],
                    renderer,
                    theme,
                    style,
                    help_layout,
                    cursor,
                    viewport,
                );
            }
        }
    }
}

#[allow(dead_code)] // Layout helpers are called by the not-yet-wired composite.
fn center(node: layout::Node, size: Size) -> layout::Node {
    let node_size = node.size();
    node.move_to(iced::Point::new(
        (size.width - node_size.width) / 2.0,
        (size.height - node_size.height) / 2.0,
    ))
}

#[allow(dead_code)]
fn candidate_space(
    placement: Placement,
    size: Size,
    parent: Rectangle,
    child: Rectangle,
) -> Option<Size> {
    if !size.width.is_finite()
        || !size.height.is_finite()
        || !inside(parent, Rectangle::new(iced::Point::ORIGIN, size))
        || !inside(child, Rectangle::new(iced::Point::ORIGIN, size))
        || !has_area(parent)
        || !has_area(child)
    {
        return None;
    }

    let available = match placement {
        Placement::Right => Size::new(
            size.width
                - (parent.x + parent.width).max(child.x + child.width)
                - DIALOG_SECTION_SPACING,
            size.height,
        ),
        Placement::Left => Size::new(parent.x.min(child.x) - DIALOG_SECTION_SPACING, size.height),
        Placement::Below => Size::new(
            size.width,
            size.height
                - (parent.y + parent.height).max(child.y + child.height)
                - DIALOG_SECTION_SPACING,
        ),
    };

    (available.width > 0.0 && available.height > 0.0).then_some(available)
}

#[allow(dead_code)]
fn candidate_position(
    placement: Placement,
    size: Size,
    parent: Rectangle,
    child: Rectangle,
    help: Size,
) -> iced::Point {
    match placement {
        Placement::Right => iced::Point::new(
            (parent.x + parent.width).max(child.x + child.width) + DIALOG_SECTION_SPACING,
            (size.height - help.height) / 2.0,
        ),
        Placement::Left => iced::Point::new(
            parent.x.min(child.x) - DIALOG_SECTION_SPACING - help.width,
            (size.height - help.height) / 2.0,
        ),
        Placement::Below => iced::Point::new(
            (size.width - help.width) / 2.0,
            (parent.y + parent.height).max(child.y + child.height) + DIALOG_SECTION_SPACING,
        ),
    }
}

#[allow(dead_code)]
fn usable_help_layout(node: &layout::Node, max: Size) -> bool {
    let size = node.size();
    if !has_area(Rectangle::new(iced::Point::ORIGIN, size))
        || size.width < HELP_PANEL_WIDTH
        || size.width > max.width
        || size.height > max.height
        || !size.width.is_finite()
        || !size.height.is_finite()
    {
        return false;
    }

    // Help panels use stdwidget_dialog::panel: one content-sized column,
    // followed by its scroll viewport and pinned action row. Reject a panel
    // that was constrained until either the reading area or Close is clipped.
    let Some(column) = node.children().first() else {
        return false;
    };
    let Some(reading) = column.children().first() else {
        return false;
    };
    let Some(actions) = column.children().get(1) else {
        return false;
    };
    let Some(close) = actions.children().last() else {
        return false;
    };
    let column_bounds = Rectangle::new(iced::Point::ORIGIN, column.size());
    inside(column.bounds(), Rectangle::new(iced::Point::ORIGIN, size))
        && has_area(reading.bounds())
        && has_area(actions.bounds())
        && has_area(close.bounds())
        && inside(reading.bounds(), column_bounds)
        && inside(actions.bounds(), column_bounds)
        && inside(
            close.bounds(),
            Rectangle::new(iced::Point::ORIGIN, actions.size()),
        )
}

#[allow(dead_code)]
fn has_area(bounds: Rectangle) -> bool {
    bounds.width > 0.0 && bounds.height > 0.0
}

#[allow(dead_code)]
fn inside(bounds: Rectangle, viewport: Rectangle) -> bool {
    bounds.x >= viewport.x
        && bounds.y >= viewport.y
        && bounds.x + bounds.width <= viewport.x + viewport.width
        && bounds.y + bounds.height <= viewport.y + viewport.height
}

#[allow(dead_code)]
fn overlaps(a: Rectangle, b: Rectangle) -> bool {
    a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::stdwidget_dialog;
    use iced::advanced::{Layout, layout, widget::Tree};
    use iced::widget::{Space, column, row, text};
    use iced::{Element, Length, Size, Theme};
    use std::cell::Cell;
    use std::rc::Rc;

    type TestElement = Element<'static, (), Theme, ()>;

    struct DrawMarker {
        size: Size,
        draws: Rc<Cell<usize>>,
        help_panel: bool,
    }

    impl Widget<(), Theme, ()> for DrawMarker {
        fn size(&self) -> Size<Length> {
            Size::new(
                Length::Fixed(self.size.width),
                Length::Fixed(self.size.height),
            )
        }

        fn layout(
            &mut self,
            _tree: &mut Tree,
            _renderer: &(),
            limits: &layout::Limits,
        ) -> layout::Node {
            let size = Size::new(
                self.size.width.min(limits.max().width),
                self.size.height.min(limits.max().height),
            );
            if self.help_panel {
                let reading = layout::Node::new(Size::new(size.width - 48.0, 32.0));
                let close = layout::Node::new(Size::new(64.0, 24.0))
                    .move_to(iced::Point::new(size.width - 48.0 - 64.0, 0.0));
                let actions =
                    layout::Node::with_children(Size::new(size.width - 48.0, 24.0), vec![close])
                        .move_to(iced::Point::new(0.0, 48.0));
                let column = layout::Node::with_children(
                    Size::new(size.width - 48.0, size.height - 48.0),
                    vec![reading, actions],
                )
                .move_to(iced::Point::new(24.0, 24.0));
                layout::Node::with_children(size, vec![column])
            } else {
                layout::Node::new(size)
            }
        }

        fn draw(
            &self,
            _tree: &Tree,
            _renderer: &mut (),
            _theme: &Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &Rectangle,
        ) {
            self.draws.set(self.draws.get() + 1);
        }
    }

    fn panels(compact_help: bool) -> (TestElement, TestElement, TestElement) {
        let parent = stdwidget_dialog::panel(
            stdwidget_dialog::DEFINITIONS_SCOPE,
            720.0,
            520.0,
            column![text("Attributes").size(22), Space::new().height(80)],
            row![Space::new().width(iced::Fill), text("Save")],
        );
        let child = stdwidget_dialog::panel(
            stdwidget_dialog::BOOLEAN_SCOPE,
            480.0,
            520.0,
            column![
                text("Yes/No settings").size(22),
                text("Default"),
                text("Default value must be Yes or No").color(iced::Color::from_rgb(0.9, 0.2, 0.2)),
                Space::new().height(80)
            ],
            row![Space::new().width(iced::Fill), text("Save"), text("Cancel")],
        );
        let help_content = if compact_help {
            column![
                text("Yes/No help").size(22),
                text("Use Yes, No, true, false, 1, or 0."),
                Space::new().height(48)
            ]
        } else {
            column![
                text("Yes/No help").size(22),
                text("Use Yes, No, true, false, 1, or 0."),
                Space::new().height(80)
            ]
        };
        let help = stdwidget_dialog::panel(
            "boolean-help",
            320.0,
            520.0,
            help_content,
            row![
                Space::new().width(iced::Fill),
                stdwidget_dialog::action("Close", (), false)
            ],
        );
        (parent, child, help)
    }

    fn measured_size(element: &mut TestElement, viewport: Size) -> Size {
        measured_node(element, viewport).size()
    }

    fn measured_node(element: &mut TestElement, viewport: Size) -> layout::Node {
        let mut tree = Tree::new(&*element);
        element
            .as_widget_mut()
            .layout(&mut tree, &(), &layout::Limits::new(Size::ZERO, viewport))
    }

    fn composite_layout(viewport: Size) -> (layout::Node, Vec<Rectangle>) {
        let (parent, child, help) = panels(false);
        let mut composite: TestElement = Element::new(MeasuredComposite::new(parent, child, help));
        let mut tree = Tree::new(&composite);
        let node = composite.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, viewport),
        );
        let bounds = Layout::new(&node)
            .children()
            .map(|child| child.bounds())
            .collect();
        (node, bounds)
    }

    fn normalized_geometry(node: &layout::Node) -> Vec<Rectangle> {
        fn collect(node: &layout::Node, origin: iced::Point, output: &mut Vec<Rectangle>) {
            let bounds = node.bounds();
            let translated = Rectangle::new(
                iced::Point::new(origin.x + bounds.x, origin.y + bounds.y),
                bounds.size(),
            );
            output.push(translated);
            for child in node.children() {
                collect(child, iced::Point::new(translated.x, translated.y), output);
            }
        }

        let bounds = node.bounds();
        let mut output = Vec::new();
        collect(node, iced::Point::new(-bounds.x, -bounds.y), &mut output);
        output
    }

    fn help_controls(layout: Layout<'_>) -> (Rectangle, Rectangle, Rectangle) {
        let panel = layout.bounds();
        let column = layout.children().next().expect("panel column");
        let mut column_children = column.children();
        let reading = column_children.next().expect("reading viewport").bounds();
        let actions = column_children.next().expect("pinned action row");
        let close = actions.children().last().expect("Close action").bounds();
        (panel, reading, close)
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Interaction {
        ParentSave,
        ChildEdit(String),
        ChildSave,
        HelpClose,
    }

    type InteractionElement = Element<'static, Interaction, Theme, ()>;

    fn interaction_composite() -> InteractionElement {
        let parent = stdwidget_dialog::panel(
            stdwidget_dialog::DEFINITIONS_SCOPE,
            720.0,
            520.0,
            column![text("Attributes"), Space::new().height(250)],
            row![
                Space::new().width(iced::Fill),
                stdwidget_dialog::action("Save", Interaction::ParentSave, true)
            ],
        );
        let child = stdwidget_dialog::panel(
            stdwidget_dialog::BOOLEAN_SCOPE,
            480.0,
            520.0,
            column![
                text("Yes/No settings"),
                iced::widget::text_input("Default", "")
                    .on_input(Interaction::ChildEdit)
                    .width(iced::Fill)
            ],
            row![
                Space::new().width(iced::Fill),
                stdwidget_dialog::action("Save", Interaction::ChildSave, true)
            ],
        );
        let help = stdwidget_dialog::panel(
            "boolean-help",
            320.0,
            520.0,
            column![
                text("Yes/No help"),
                text("Use Yes or No."),
                Space::new().height(48)
            ],
            row![
                Space::new().width(iced::Fill),
                stdwidget_dialog::action("Close", Interaction::HelpClose, false)
            ],
        );
        // Use the real child's opaque panel boundary, as the existing nested
        // modal does. The viewport barrier must be supplied by the composite's
        // routing, not a test wrapper that hides missing production routing.
        Element::new(MeasuredComposite::new(
            parent,
            iced::widget::opaque(child),
            help,
        ))
    }

    fn interaction_node(
        composite: &mut InteractionElement,
        tree: &mut Tree,
        viewport: Size,
    ) -> layout::Node {
        composite
            .as_widget_mut()
            .layout(tree, &(), &layout::Limits::new(Size::ZERO, viewport))
    }

    fn send_interaction(
        composite: &mut InteractionElement,
        tree: &mut Tree,
        node: &layout::Node,
        event: iced::Event,
        cursor: mouse::Cursor,
        messages: &mut Vec<Interaction>,
    ) -> bool {
        send_interaction_in(
            composite,
            tree,
            node,
            event,
            cursor,
            messages,
            &Rectangle::with_size(node.size()),
        )
    }

    fn send_interaction_in(
        composite: &mut InteractionElement,
        tree: &mut Tree,
        node: &layout::Node,
        event: iced::Event,
        cursor: mouse::Cursor,
        messages: &mut Vec<Interaction>,
        viewport: &Rectangle,
    ) -> bool {
        let mut shell = iced::advanced::Shell::new(messages);
        composite.as_widget_mut().update(
            tree,
            &event,
            Layout::new(node),
            cursor,
            &(),
            &mut iced::advanced::clipboard::Null,
            &mut shell,
            viewport,
        );
        shell.is_event_captured()
    }

    fn click_interaction(
        composite: &mut InteractionElement,
        tree: &mut Tree,
        node: &layout::Node,
        point: iced::Point,
        messages: &mut Vec<Interaction>,
    ) -> [bool; 2] {
        [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ]
        .map(|event| {
            send_interaction(
                composite,
                tree,
                node,
                iced::Event::Mouse(event),
                mouse::Cursor::Available(point),
                messages,
            )
        })
    }

    #[test]
    fn measured_composite_click_on_visible_help_emits_close_once() {
        let mut composite = interaction_composite();
        let mut tree = Tree::new(&composite);
        let node = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0));
        let help = Layout::new(&node).children().nth(2).expect("help");
        let (panel, reading, close) = help_controls(help);
        assert!(has_area(panel) && has_area(reading) && has_area(close));
        assert!(inside(close, panel));
        let mut messages = Vec::new();
        let captured = click_interaction(
            &mut composite,
            &mut tree,
            &node,
            close.center(),
            &mut messages,
        );
        assert_eq!(
            messages,
            [Interaction::HelpClose],
            "a visible real Close button must receive one press/release through the composite"
        );
        assert_eq!(captured, [true, true]);
    }

    #[test]
    fn measured_composite_child_input_works_and_modal_barrier_blocks_parent_action() {
        let mut composite = interaction_composite();
        let mut tree = Tree::new(&composite);
        let node = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0));
        let mut layouts = Layout::new(&node).children();
        let parent = layouts.next().expect("parent");
        let child = layouts.next().expect("opaque child");
        assert!(has_area(layouts.next().expect("help").bounds()));
        let parent_save = help_controls(parent).2;
        // Iced's opaque helper delegates layout unchanged (no wrapper node).
        let input = child
            .children()
            .next()
            .expect("panel column")
            .children()
            .next()
            .expect("reading container")
            .children()
            .next()
            .expect("scrollable")
            .children()
            .next()
            .expect("content column")
            .children()
            .nth(1)
            .expect("real text input")
            .bounds();
        assert!(has_area(input) && inside(input, child.bounds()));
        assert!(inside(parent_save, parent.bounds()));
        assert!(!child.bounds().contains(parent_save.center()));
        let mut messages = Vec::new();
        click_interaction(
            &mut composite,
            &mut tree,
            &node,
            input.center(),
            &mut messages,
        );
        let key = iced::keyboard::Key::Character("Y".into());
        let typed = send_interaction(
            &mut composite,
            &mut tree,
            &node,
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::KeyY),
                location: iced::keyboard::Location::Standard,
                modifiers: iced::keyboard::Modifiers::empty(),
                text: Some("Y".into()),
                repeat: false,
            }),
            mouse::Cursor::Available(input.center()),
            &mut messages,
        );
        let blocked = click_interaction(
            &mut composite,
            &mut tree,
            &node,
            parent_save.center(),
            &mut messages,
        );
        assert_eq!(
            (messages, typed, blocked),
            (vec![Interaction::ChildEdit("Y".into())], true, [true, true]),
            "child input must edit/capture once; the viewport modal barrier must consume the lower parent click without Save"
        );
    }

    #[test]
    fn measured_composite_no_fit_help_cannot_receive_click_at_previous_close_position() {
        let mut composite = interaction_composite();
        let mut tree = Tree::new(&composite);
        let wide = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0));
        let (_, _, close) = help_controls(Layout::new(&wide).children().nth(2).expect("help"));
        assert!(has_area(close));
        // Move to a genuine no-fit layout using the same production Tree.
        let narrow = interaction_node(&mut composite, &mut tree, Size::new(600.0, 240.0));
        assert_eq!(narrow.children()[2].size(), Size::ZERO);
        let mut messages = Vec::new();
        click_interaction(
            &mut composite,
            &mut tree,
            &narrow,
            close.center(),
            &mut messages,
        );
        // Also probe the suppressed node's origin inside the current viewport.
        click_interaction(
            &mut composite,
            &mut tree,
            &narrow,
            iced::Point::new(1.0, 1.0),
            &mut messages,
        );
        assert!(
            messages.is_empty(),
            "suppressed help must not emit Close or leak a dialog action"
        );
    }

    #[test]
    fn measured_composite_touch_close_and_parent_barrier_use_absolute_positions() {
        let mut composite = interaction_composite();
        let mut tree = Tree::new(&composite);
        let node = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0))
            .move_to(iced::Point::new(73.0, 41.0));
        let mut layouts = Layout::new(&node).children();
        let parent_save = help_controls(layouts.next().unwrap()).2.center();
        let child = layouts.next().unwrap().bounds();
        let close = help_controls(layouts.next().unwrap()).2.center();
        assert!(!child.contains(parent_save));
        let viewport = node.bounds();
        let mut messages = Vec::new();
        for (id, point) in [(0, close), (1, parent_save)] {
            for event in [
                touch::Event::FingerPressed {
                    id: touch::Finger(id),
                    position: point,
                },
                touch::Event::FingerLifted {
                    id: touch::Finger(id),
                    position: point,
                },
            ] {
                assert!(send_interaction_in(
                    &mut composite,
                    &mut tree,
                    &node,
                    Event::Touch(event),
                    // A stale mouse position must not redirect touch.
                    mouse::Cursor::Available(if id == 0 { parent_save } else { close }),
                    &mut messages,
                    &viewport,
                ));
            }
        }
        assert_eq!(messages, [Interaction::HelpClose]);
    }

    #[test]
    fn measured_composite_concurrent_touch_releases_stay_with_pressed_control() {
        let run = |release_close_on_save: bool| {
            let mut composite = interaction_composite();
            let mut tree = Tree::new(&composite);
            let node = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0));
            let mut layouts = Layout::new(&node).children();
            let parent = layouts.next().unwrap();
            let child = layouts.next().unwrap();
            let help = layouts.next().unwrap();
            let save = help_controls(child).2.center();
            let close = help_controls(help).2.center();
            assert!(child.bounds().contains(save));
            assert!(help.bounds().contains(close));
            assert!(!child.bounds().contains(close));
            assert!(!help.bounds().contains(save));
            assert!(parent.bounds().contains(save));

            let mut messages = Vec::new();
            let mut snapshots = Vec::new();
            for event in [
                touch::Event::FingerPressed {
                    id: touch::Finger(1),
                    position: save,
                },
                touch::Event::FingerPressed {
                    id: touch::Finger(2),
                    position: close,
                },
                // The child gesture ends before the later help gesture.
                touch::Event::FingerLifted {
                    id: touch::Finger(1),
                    position: save,
                },
                touch::Event::FingerLifted {
                    id: touch::Finger(2),
                    position: if release_close_on_save { save } else { close },
                },
            ] {
                assert!(send_interaction(
                    &mut composite,
                    &mut tree,
                    &node,
                    Event::Touch(event),
                    mouse::Cursor::Available(save),
                    &mut messages,
                ));
                snapshots.push(messages.clone());
            }
            snapshots
        };

        assert_eq!(
            (run(false), run(true)),
            (
                vec![
                    vec![],
                    vec![],
                    vec![Interaction::ChildSave],
                    vec![Interaction::ChildSave, Interaction::HelpClose],
                ],
                vec![
                    vec![],
                    vec![],
                    vec![Interaction::ChildSave],
                    vec![Interaction::ChildSave],
                ],
            ),
            "each contact must finish its own gesture; releasing the help contact over Save must not cause a phantom Save"
        );
    }

    #[test]
    fn measured_composite_clipped_click_does_not_activate_and_release_clears_press() {
        let mut composite = interaction_composite();
        let mut tree = Tree::new(&composite);
        let node = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0))
            .move_to(iced::Point::new(73.0, 41.0));
        let close = help_controls(Layout::new(&node).children().nth(2).unwrap())
            .2
            .center();
        let viewport = node.bounds();
        let clipped = Rectangle::new(
            viewport.position(),
            Size::new(close.x - viewport.x - 1.0, viewport.height),
        );
        let mut messages = Vec::new();
        for button in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            assert!(!send_interaction_in(
                &mut composite,
                &mut tree,
                &node,
                Event::Mouse(button),
                mouse::Cursor::Available(close),
                &mut messages,
                &clipped,
            ));
        }
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        assert!(send_interaction_in(
            &mut composite,
            &mut tree,
            &node,
            press,
            mouse::Cursor::Available(close),
            &mut messages,
            &viewport,
        ));
        assert!(send_interaction_in(
            &mut composite,
            &mut tree,
            &node,
            release.clone(),
            mouse::Cursor::Available(close),
            &mut messages,
            &clipped,
        ));
        send_interaction_in(
            &mut composite,
            &mut tree,
            &node,
            release,
            mouse::Cursor::Available(close),
            &mut messages,
            &viewport,
        );
        assert!(messages.is_empty());
    }

    #[test]
    fn measured_composite_clipped_and_suppressed_touch_do_not_activate_help() {
        let mut composite = interaction_composite();
        let mut tree = Tree::new(&composite);
        let wide = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0));
        let close = help_controls(Layout::new(&wide).children().nth(2).unwrap())
            .2
            .center();
        let clipped = Rectangle::new(iced::Point::ORIGIN, Size::new(close.x - 1.0, 900.0));
        let mut messages = Vec::new();
        let touch = |position| {
            [
                touch::Event::FingerPressed {
                    id: touch::Finger(0),
                    position,
                },
                touch::Event::FingerLifted {
                    id: touch::Finger(0),
                    position,
                },
            ]
        };
        for event in touch(close) {
            assert!(!send_interaction_in(
                &mut composite,
                &mut tree,
                &wide,
                Event::Touch(event),
                mouse::Cursor::Available(close),
                &mut messages,
                &clipped,
            ));
        }
        let narrow = interaction_node(&mut composite, &mut tree, Size::new(600.0, 240.0));
        assert_eq!(narrow.children()[2].size(), Size::ZERO);
        for event in touch(iced::Point::new(1.0, 1.0)) {
            assert!(send_interaction(
                &mut composite,
                &mut tree,
                &narrow,
                Event::Touch(event),
                mouse::Cursor::Available(iced::Point::new(1.0, 1.0)),
                &mut messages,
            ));
        }
        assert!(messages.is_empty());
    }

    #[test]
    fn measured_composite_touch_lost_clears_close_press_without_activation() {
        let mut composite = interaction_composite();
        let mut tree = Tree::new(&composite);
        let node = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0));
        let close = help_controls(Layout::new(&node).children().nth(2).unwrap())
            .2
            .center();
        let id = touch::Finger(0);
        let mut messages = Vec::new();
        for event in [
            touch::Event::FingerPressed {
                id,
                position: close,
            },
            touch::Event::FingerMoved {
                id,
                position: close,
            },
            touch::Event::FingerLost {
                id,
                position: close,
            },
            touch::Event::FingerLifted {
                id,
                position: close,
            },
        ] {
            assert!(send_interaction(
                &mut composite,
                &mut tree,
                &node,
                Event::Touch(event),
                mouse::Cursor::Available(close),
                &mut messages,
            ));
        }
        assert!(messages.is_empty());
    }

    #[test]
    fn measured_composite_touch_focuses_real_child_input() {
        let mut composite = interaction_composite();
        let mut tree = Tree::new(&composite);
        let node = interaction_node(&mut composite, &mut tree, Size::new(1600.0, 900.0));
        let input = Layout::new(&node)
            .children()
            .nth(1)
            .unwrap()
            .children()
            .next()
            .unwrap()
            .children()
            .next()
            .unwrap()
            .children()
            .next()
            .unwrap()
            .children()
            .next()
            .unwrap()
            .children()
            .nth(1)
            .unwrap()
            .bounds()
            .center();
        let id = touch::Finger(0);
        let mut messages = Vec::new();
        for event in [
            touch::Event::FingerPressed {
                id,
                position: input,
            },
            touch::Event::FingerLifted {
                id,
                position: input,
            },
        ] {
            assert!(send_interaction(
                &mut composite,
                &mut tree,
                &node,
                Event::Touch(event),
                mouse::Cursor::Available(input),
                &mut messages,
            ));
        }
        let clipped = Rectangle::new(iced::Point::ORIGIN, Size::new(input.x - 1.0, 900.0));
        assert!(!send_interaction_in(
            &mut composite,
            &mut tree,
            &node,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            mouse::Cursor::Available(input),
            &mut messages,
            &clipped,
        ));
        let key = iced::keyboard::Key::Character("Y".into());
        assert!(send_interaction(
            &mut composite,
            &mut tree,
            &node,
            Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::KeyY),
                location: iced::keyboard::Location::Standard,
                modifiers: iced::keyboard::Modifiers::empty(),
                text: Some("Y".into()),
                repeat: false,
            }),
            mouse::Cursor::Available(input),
            &mut messages,
        ));
        assert_eq!(messages, [Interaction::ChildEdit("Y".into())]);
    }

    #[test]
    fn measured_composite_places_help_right_without_changing_dialog_geometry() {
        let viewport = Size::new(1600.0, 900.0);
        let (mut parent, mut child, _) = panels(false);
        let parent_node = measured_node(&mut parent, viewport);
        let child_node = measured_node(&mut child, viewport);
        let parent_size = parent_node.size();
        let child_size = child_node.size();

        let (node, bounds) = composite_layout(viewport);
        assert_eq!(node.size(), viewport);
        assert_eq!(bounds.len(), 3);
        assert_eq!(
            Size::new(bounds[0].width, bounds[0].height),
            parent_size,
            "the parent dialog must retain its measured size"
        );
        assert_eq!(
            Size::new(bounds[1].width, bounds[1].height),
            child_size,
            "the active child must retain its measured size"
        );
        assert_eq!(
            normalized_geometry(&node.children()[1]),
            normalized_geometry(&child_node),
            "the child's complete internal layout, including validation geometry, must remain unchanged"
        );
        assert_eq!(
            (bounds[0].x, bounds[0].y),
            (
                (viewport.width - parent_size.width) / 2.0,
                (viewport.height - parent_size.height) / 2.0
            ),
            "the parent must retain its viewport-centered position"
        );
        assert_eq!(
            (bounds[1].x, bounds[1].y),
            (
                (viewport.width - child_size.width) / 2.0,
                (viewport.height - child_size.height) / 2.0
            ),
            "the active child must retain its viewport-centered position"
        );
        assert!(
            bounds[2].width > 0.0 && bounds[2].height > 0.0,
            "a real help Element must have a visible measured node when right-side space fits"
        );
        assert!(
            bounds[2].x >= bounds[1].x + bounds[1].width + 16.0,
            "right placement must keep help separate from the active child"
        );
        assert!(bounds[2].x + bounds[2].width <= viewport.width);
        assert!(bounds[2].y >= 0.0);
        assert!(bounds[2].y + bounds[2].height <= viewport.height);
        let mut children = Layout::new(&node).children();
        children.next();
        children.next();
        let (panel, reading, close) = help_controls(children.next().expect("help layout"));
        assert!(
            has_area(reading),
            "the help reading viewport must be usable"
        );
        assert!(has_area(close), "the Close action must be reachable");
        assert!(inside(reading, panel));
        assert!(inside(close, panel));
    }

    #[test]
    fn measured_composite_suppresses_help_when_no_candidate_fits() {
        let viewport = Size::new(600.0, 240.0);
        let (mut parent, mut child, mut help) = panels(false);
        let parent_size = measured_size(&mut parent, viewport);
        let child_size = measured_size(&mut child, viewport);
        let help_size = measured_size(&mut help, viewport);
        assert!(child_size.width + 16.0 + help_size.width > viewport.width);
        assert!(
            parent_size.height.max(child_size.height) + 16.0 + help_size.height > viewport.height
        );

        let (_, bounds) = composite_layout(viewport);
        assert_eq!(bounds.len(), 3);
        assert_eq!(bounds[2].size(), Size::ZERO);
    }

    #[test]
    fn measured_composite_suppresses_unusable_help_when_candidate_space_fits() {
        let viewport = Size::new(1600.0, 900.0);
        let (parent, child, _) = panels(false);
        let unusable_help: TestElement = Space::new()
            .width(Length::Fixed(320.0))
            .height(Length::Fixed(120.0))
            .into();
        let mut composite: TestElement =
            Element::new(MeasuredComposite::new(parent, child, unusable_help));
        let mut tree = Tree::new(&composite);
        let node = composite.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, viewport),
        );

        let children = node.children();
        let parent = children[0].bounds();
        let child = children[1].bounds();
        let right_space = viewport.width
            - (parent.x + parent.width).max(child.x + child.width)
            - DIALOG_SECTION_SPACING;
        assert!(right_space >= HELP_PANEL_WIDTH);
        assert_eq!(children[2].size(), Size::ZERO);
    }

    #[test]
    fn measured_composite_uses_real_below_candidate_when_sides_do_not_fit() {
        let viewport = Size::new(760.0, 700.0);
        let (node, bounds) = {
            let (parent, child, help) = panels(true);
            let mut composite: TestElement =
                Element::new(MeasuredComposite::new(parent, child, help));
            let mut tree = Tree::new(&composite);
            let node = composite.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, viewport),
            );
            let bounds = Layout::new(&node)
                .children()
                .map(|child| child.bounds())
                .collect::<Vec<_>>();
            (node, bounds)
        };
        assert_eq!(bounds.len(), 3);
        assert!(bounds[2].width > 0.0 && bounds[2].height > 0.0);
        assert!(bounds[2].y >= bounds[0].y + bounds[0].height + DIALOG_SECTION_SPACING);
        assert!(bounds[2].y >= bounds[1].y + bounds[1].height + DIALOG_SECTION_SPACING);
        assert!(bounds[2].x >= 0.0);
        assert!(bounds[2].x + bounds[2].width <= viewport.width);
        let (panel, reading, close) =
            help_controls(Layout::new(&node).children().nth(2).expect("help layout"));
        assert!(has_area(reading));
        assert!(has_area(close));
        assert!(inside(reading, panel));
        assert!(inside(close, panel));
    }

    #[test]
    fn measured_composite_recomputes_help_after_viewport_resize() {
        let (parent, child, help) = panels(false);
        let mut composite: TestElement = Element::new(MeasuredComposite::new(parent, child, help));
        let mut tree = Tree::new(&composite);
        for (viewport, expected_help) in [
            (Size::new(1600.0, 900.0), true),
            (Size::new(600.0, 240.0), false),
            (Size::new(1600.0, 900.0), true),
        ] {
            let node = composite.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, viewport),
            );
            let help = Layout::new(&node).children().nth(2).expect("help node");
            assert_eq!(has_area(help.bounds()), expected_help, "{viewport:?}");
        }
    }

    #[test]
    fn measured_composite_draws_visible_help_and_skips_suppressed_help() {
        let parent_draws = Rc::new(Cell::new(0));
        let child_draws = Rc::new(Cell::new(0));
        let help_draws = Rc::new(Cell::new(0));
        let marker = |size: Size, draws: &Rc<Cell<usize>>, help_panel: bool| {
            Element::new(DrawMarker {
                size,
                draws: draws.clone(),
                help_panel,
            })
        };
        let mut composite: TestElement = Element::new(MeasuredComposite::new(
            marker(Size::new(300.0, 200.0), &parent_draws, false),
            marker(Size::new(260.0, 200.0), &child_draws, false),
            marker(Size::new(320.0, 120.0), &help_draws, true),
        ));
        let mut tree = Tree::new(&composite);
        let mut renderer = ();
        let theme = Theme::Light;
        let style = renderer::Style::default();
        for (viewport_size, expected_help_draws) in
            [(Size::new(1000.0, 600.0), 1), (Size::new(600.0, 240.0), 1)]
        {
            let node = composite.as_widget_mut().layout(
                &mut tree,
                &renderer,
                &layout::Limits::new(Size::ZERO, viewport_size),
            );
            composite.as_widget().draw(
                &tree,
                &mut renderer,
                &theme,
                &style,
                Layout::new(&node),
                mouse::Cursor::Unavailable,
                &Rectangle::new(iced::Point::ORIGIN, viewport_size),
            );
            assert_eq!(
                parent_draws.get(),
                if viewport_size.width > 600.0 { 1 } else { 2 }
            );
            assert_eq!(child_draws.get(), parent_draws.get());
            assert_eq!(help_draws.get(), expected_help_draws);
        }
    }
}
