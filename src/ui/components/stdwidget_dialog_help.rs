use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{Layout, Widget, layout, renderer, widget::Tree};
use iced::{Element, Length, Rectangle, Size, Theme, mouse};

#[derive(Debug, PartialEq, Eq)]
// The selector is intentionally not wired until the later help UI gates.
#[allow(dead_code)]
pub(crate) enum Placement {
    Right,
    Left,
    Below,
}

// Keep this production policy available until a dialog can use it.
#[allow(dead_code)]
pub(crate) fn select_placement(right: bool, left: bool, below: bool) -> Option<Placement> {
    if right {
        Some(Placement::Right)
    } else if left {
        Some(Placement::Left)
    } else if below {
        Some(Placement::Below)
    } else {
        None
    }
}

/// Incomplete T-02 layout seam. It is deliberately not installed in the app:
/// until measured placement and event delegation are implemented, help stays
/// hidden and the existing modal composition remains authoritative.
#[allow(dead_code)]
pub(crate) struct MeasuredComposite<Message, Renderer: TextRenderer> {
    parent: Element<'static, Message, Theme, Renderer>,
    child: Element<'static, Message, Theme, Renderer>,
    help: Element<'static, Message, Theme, Renderer>,
}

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
        // Measure the actual help Element, but fail closed until placement is
        // implemented. The measured result is intentionally not displayed.
        let _help =
            self.help
                .as_widget_mut()
                .layout(&mut tree.children[2], renderer, &child_limits);
        let position = |node: layout::Node| {
            let node_size = node.size();
            node.move_to(iced::Point::new(
                (size.width - node_size.width) / 2.0,
                (size.height - node_size.height) / 2.0,
            ))
        };
        layout::Node::with_children(
            size,
            vec![
                position(parent),
                position(child),
                layout::Node::new(Size::ZERO),
            ],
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
        // Parent and active child remain visible. Help has no returned layout
        // node until the measured placement gate is implemented.
        let mut children = layout.children();
        if let (Some(parent_layout), Some(child_layout)) = (children.next(), children.next()) {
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::stdwidget_dialog;
    use iced::advanced::{Layout, layout, widget::Tree};
    use iced::widget::{Space, column, row, text};
    use iced::{Element, Size, Theme};

    type TestElement = Element<'static, (), Theme, ()>;

    fn panels() -> (TestElement, TestElement, TestElement) {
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
                Space::new().height(80)
            ],
            row![Space::new().width(iced::Fill), text("Save"), text("Cancel")],
        );
        let help = stdwidget_dialog::panel(
            "boolean-help",
            320.0,
            520.0,
            column![
                text("Yes/No help").size(22),
                text("Use Yes, No, true, false, 1, or 0."),
                Space::new().height(80)
            ],
            row![Space::new().width(iced::Fill), text("Close")],
        );
        (parent, child, help)
    }

    fn measured_size(element: &mut TestElement, viewport: Size) -> Size {
        let mut tree = Tree::new(&*element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, viewport),
        );
        node.size()
    }

    fn composite_layout(viewport: Size) -> (layout::Node, Vec<Rectangle>) {
        let (parent, child, help) = panels();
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

    #[test]
    fn selects_first_safe_placement_in_approved_order() {
        for (candidates, expected) in [
            ((true, true, true), Some(Placement::Right)),
            ((false, true, true), Some(Placement::Left)),
            ((false, false, true), Some(Placement::Below)),
            ((false, false, false), None),
        ] {
            let (right, left, below) = candidates;
            assert_eq!(
                select_placement(right, left, below),
                expected,
                "{candidates:?}"
            );
        }
    }

    #[test]
    fn measured_composite_places_help_right_without_changing_dialog_geometry() {
        let viewport = Size::new(1600.0, 900.0);
        let (mut parent, mut child, _) = panels();
        let parent_size = measured_size(&mut parent, viewport);
        let child_size = measured_size(&mut child, viewport);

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
    }

    #[test]
    fn measured_composite_suppresses_help_when_no_candidate_fits() {
        let viewport = Size::new(600.0, 240.0);
        let (mut parent, mut child, mut help) = panels();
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
}
