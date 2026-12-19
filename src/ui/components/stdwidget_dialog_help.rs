use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{Layout, Widget, layout, renderer, widget::Tree};
use iced::{Element, Length, Rectangle, Size, Theme, mouse};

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

/// Layout-only T-02 seam. Keep unwired until the component also owns the
/// complete modal event, operation, and overlay delegation path.
#[allow(dead_code)]
pub(crate) struct MeasuredComposite<Message, Renderer: TextRenderer> {
    parent: Element<'static, Message, Theme, Renderer>,
    child: Element<'static, Message, Theme, Renderer>,
    help: Element<'static, Message, Theme, Renderer>,
}

// The composite is intentionally not exposed to the application yet. Its
// layout is independently tested before event routing is implemented.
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
