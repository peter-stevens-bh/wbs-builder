//! Viewport-local composition of the active dialog and its optional help.

use super::{Event, HELP_WIDTH};
use crate::ui::style::{Style, OVERLAY};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    text::Renderer as TextRenderer,
    widget::{Operation, Tree, tree},
};
use iced::{Color, Element, Event as IcedEvent, Fill, Length, Point, Rectangle, Size, Theme, Vector, keyboard};

pub(crate) fn compose<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    parent: Element<'a, Message, Theme, Renderer>,
    dialog: Element<'a, Message, Theme, Renderer>,
    help: Option<Element<'a, Message, Theme, Renderer>>,
    help_event: impl Fn(Event) -> Message + 'a,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(Composite { parent, dialog, help, help_event: Box::new(help_event) })
}

struct Composite<'a, Message, Renderer: TextRenderer> {
    parent: Element<'a, Message, Theme, Renderer>,
    dialog: Element<'a, Message, Theme, Renderer>,
    help: Option<Element<'a, Message, Theme, Renderer>>,
    help_event: Box<dyn Fn(Event) -> Message + 'a>,
}

#[derive(Default)]
struct Visibility {
    requested: bool,
    reported: Option<bool>,
}

fn contains(outer: Rectangle, inner: Rectangle) -> bool {
    inner.width > 0.0 && inner.height > 0.0
        && inner.x >= outer.x && inner.y >= outer.y
        && inner.x + inner.width <= outer.x + outer.width
        && inner.y + inner.height <= outer.y + outer.height
}

/// Inspect the actual shared reading-panel structure, including its pinned action.
fn usable(node: &layout::Node) -> bool {
    let panel = Layout::new(node);
    let Some(column) = panel.children().next() else { return false };
    let mut sections = column.children();
    let Some(reading) = sections.next() else { return false };
    let Some(actions) = sections.next() else { return false };
    let Some(close) = actions.children().last() else { return false };
    contains(panel.bounds(), reading.bounds())
        && contains(panel.bounds(), close.bounds())
        && reading.children().next().is_some_and(|region| {
            contains(reading.bounds(), region.bounds())
        })
}

/// Candidate positions use the measured dialog; neither panel is resized to fit.
fn positions(viewport: Size, dialog: Rectangle, help: Size) -> [Point; 3] {
    [
        Point::new(dialog.x + dialog.width + Style::DIALOG_SECTION_SPACING, dialog.y),
        Point::new(dialog.x - Style::DIALOG_SECTION_SPACING - help.width, dialog.y),
        Point::new(
            (viewport.width - help.width) / 2.0,
            dialog.y + dialog.height + Style::DIALOG_SECTION_SPACING,
        ),
    ]
}

impl<Message: Clone, Renderer: TextRenderer> Widget<Message, Theme, Renderer>
    for Composite<'_, Message, Renderer>
{
    fn tag(&self) -> tree::Tag { tree::Tag::of::<Visibility>() }
    fn state(&self) -> tree::State { tree::State::new(Visibility::default()) }
    fn children(&self) -> Vec<Tree> {
        let mut children = vec![Tree::new(&self.parent), Tree::new(&self.dialog)];
        if let Some(help) = &self.help { children.push(Tree::new(help)); }
        children
    }
    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<Visibility>();
        if state.requested != self.help.is_some() {
            state.requested = self.help.is_some();
            state.reported = None;
        }
        let mut elements = vec![&self.parent, &self.dialog];
        if let Some(help) = &self.help { elements.push(help); }
        tree.diff_children(&elements);
    }
    fn size(&self) -> Size<Length> { Size::new(Fill, Fill) }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let size = limits.max();
        let bounds = Rectangle::with_size(size);
        let panel_limits = layout::Limits::new(Size::ZERO, size);
        let parent = self.parent.as_widget_mut().layout(&mut tree.children[0], renderer, &panel_limits)
            .align(iced::Alignment::Center, iced::Alignment::Center, size);
        let mut dialog = self.dialog.as_widget_mut().layout(&mut tree.children[1], renderer, &panel_limits)
            .align(iced::Alignment::Center, iced::Alignment::Center, size);
        let mut help_node = layout::Node::new(Size::ZERO);
        if let Some(help) = &mut self.help
            && contains(bounds, dialog.bounds())
        {
            // Side candidates share height constraints but are measured independently.
            for side in 0..3 {
                let available_height = if side == 2 {
                    size.height - dialog.size().height - Style::DIALOG_SECTION_SPACING
                } else {
                    size.height - dialog.bounds().y
                };
                if available_height <= 0.0 { continue; }
                let candidate = help.as_widget_mut().layout(
                    &mut tree.children[2], renderer,
                    &layout::Limits::new(
                        Size::ZERO,
                        Size::new(HELP_WIDTH, available_height.min(Style::DIALOG_SETTINGS_HEIGHT)),
                    ),
                );
                if !usable(&candidate) { continue; }
                let dialog_candidate = if side == 2 {
                    dialog.clone().move_to(Point::new(
                        dialog.bounds().x,
                        (size.height - dialog.size().height
                            - Style::DIALOG_SECTION_SPACING - candidate.size().height) / 2.0,
                    ))
                } else { dialog.clone() };
                let position = positions(size, dialog_candidate.bounds(), candidate.size())[side];
                let candidate = candidate.move_to(position);
                if contains(bounds, dialog_candidate.bounds())
                    && contains(bounds, candidate.bounds())
                    && !dialog_candidate.bounds().intersects(&candidate.bounds())
                {
                    dialog = dialog_candidate;
                    help_node = candidate;
                    break;
                }
            }
        }
        layout::Node::with_children(size, vec![parent, dialog, help_node])
    }
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let mut nodes = layout.children();
        let _parent = nodes.next();
        let dialog = nodes.next().unwrap();
        let help = nodes.next().unwrap();
        // Never expose the obscured Attributes controls to focus/blur operations.
        self.dialog.as_widget_mut().operate(&mut tree.children[1], dialog, renderer, operation);
        if help.bounds().width > 0.0 && let Some(element) = &mut self.help {
            element.as_widget_mut().operate(&mut tree.children[2], help, renderer, operation);
        }
    }
    fn update(&mut self, tree: &mut Tree, event: &IcedEvent, layout: Layout<'_>, cursor: mouse::Cursor,
        renderer: &Renderer, clipboard: &mut dyn Clipboard, shell: &mut Shell<'_, Message>, viewport: &Rectangle,
    ) {
        if shell.is_event_captured() { return; }
        let mut nodes = layout.children();
        let _parent = nodes.next();
        let dialog = nodes.next().unwrap();
        let help = nodes.next().unwrap();
        let visible = help.bounds().width > 0.0;
        let state = tree.state.downcast_mut::<Visibility>();
        if self.help.is_some() && state.reported != Some(visible) {
            state.reported = Some(visible);
            shell.publish((self.help_event)(if visible { Event::Opened } else { Event::Unavailable }));
        }
        if visible {
            if let IcedEvent::Keyboard(keyboard::Event::KeyPressed { key, modifiers, repeat, .. }) = event {
                use keyboard::{Key, key::Named};
                // Escape and captured modal shortcuts have exactly one existing root route.
                let root_key = matches!(key.as_ref(), Key::Named(Named::Escape | Named::Tab | Named::Enter | Named::ArrowUp | Named::ArrowDown | Named::F2 | Named::F3 | Named::F4 | Named::F9))
                    || (modifiers.control() && matches!(key.as_ref(), Key::Character("i" | "I" | "d" | "D")));
                if root_key {
                    // Up/Down and unmodified Enter are not forwarded when captured.
                    if !modifiers.control() && matches!(key.as_ref(), Key::Named(Named::ArrowUp | Named::ArrowDown)) {
                        if !repeat { shell.publish((self.help_event)(Event::Scroll(if matches!(key.as_ref(), Key::Named(Named::ArrowUp)) { -48 } else { 48 }))); }
                    } else if !modifiers.control() && matches!(key.as_ref(), Key::Named(Named::Enter)) {
                        if !repeat { shell.publish((self.help_event)(Event::Navigate(false))); }
                    }
                    shell.capture_event();
                    return;
                }
                if matches!(key.as_ref(), Key::Named(Named::PageUp | Named::PageDown | Named::Home | Named::End)) {
                    if !repeat {
                        let amount = match key.as_ref() {
                            Key::Named(Named::PageUp) => -240,
                            Key::Named(Named::PageDown) => 240,
                            Key::Named(Named::Home) => -i32::MAX,
                            _ => i32::MAX,
                        };
                        shell.publish((self.help_event)(Event::Scroll(amount)));
                    }
                    shell.capture_event();
                    return;
                }
                if !matches!(key.as_ref(), Key::Named(Named::Space) | Key::Character(" ")) {
                    if !repeat { shell.publish((self.help_event)(Event::Close)); }
                    shell.capture_event();
                    return;
                }
            }
            let pointer = matches!(event, IcedEvent::Mouse(_));
            if !pointer || cursor.is_over(help.bounds()) {
                if let Some(element) = &mut self.help {
                    element.as_widget_mut().update(&mut tree.children[2], event, help, cursor, renderer, clipboard, shell, viewport);
                }
                if shell.is_event_captured() { return; }
            }
            if matches!(event, IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)))
                && !cursor.is_over(help.bounds())
            {
                shell.publish((self.help_event)(if cursor.is_over(dialog.bounds()) { Event::Dismiss } else { Event::Close }));
            }
        }
        if matches!(event, IcedEvent::Keyboard(_)) && visible {
            shell.capture_event();
            return;
        }
        // Deliver outside pointer presses too: observed fields must report blur.
        self.dialog.as_widget_mut().update(&mut tree.children[1], event, dialog, cursor, renderer, clipboard, shell, viewport);
        if matches!(event, IcedEvent::Mouse(_)) { shell.capture_event(); }
    }
    fn draw(&self, tree: &Tree, renderer: &mut Renderer, theme: &Theme, style: &renderer::Style,
        layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle,
    ) {
        let mut nodes = layout.children();
        self.parent.as_widget().draw(&tree.children[0], renderer, theme, style, nodes.next().unwrap(), mouse::Cursor::Unavailable, viewport);
        renderer.fill_quad(renderer::Quad { bounds: layout.bounds(), ..renderer::Quad::default() },
            Color::from_rgba(OVERLAY.r, OVERLAY.g, OVERLAY.b, 0.68));
        self.dialog.as_widget().draw(&tree.children[1], renderer, theme, style, nodes.next().unwrap(), cursor, viewport);
        let help = nodes.next().unwrap();
        if help.bounds().width > 0.0 && let Some(element) = &self.help {
            element.as_widget().draw(&tree.children[2], renderer, theme, style, help, cursor, viewport);
        }
    }
    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        let mut nodes = layout.children();
        let _ = nodes.next();
        let dialog = nodes.next().unwrap();
        let help = nodes.next().unwrap();
        if help.bounds().width > 0.0 && cursor.is_over(help.bounds()) && let Some(element) = &self.help {
            return element.as_widget().mouse_interaction(&tree.children[2], help, cursor, viewport, renderer);
        }
        self.dialog.as_widget().mouse_interaction(&tree.children[1], dialog, cursor, viewport, renderer)
    }
    fn overlay<'b>(&'b mut self, tree: &'b mut Tree, layout: Layout<'b>, renderer: &Renderer, viewport: &Rectangle, translation: Vector)
        -> Option<overlay::Element<'b, Message, Theme, Renderer>>
    {
        let dialog = layout.children().nth(1).unwrap();
        self.dialog.as_widget_mut().overlay(&mut tree.children[1], dialog, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BooleanSettingsDraft;
    use crate::ui::components::{stdwidget_boolean_settings as boolean, stdwidget_dialog};
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use iced::advanced::{widget::Tree, layout};
    use iced::{Element, Size, Theme};

    fn widget(request: bool) -> Element<'static, boolean::Event, Theme, ()> {
        let mut state = boolean::State::new_draft(BooleanSettingsDraft {
            default_value: "maybe".into(),
        });
        state.update(boolean::Event::Blur);
        if request {
            state.update(boolean::Event::Help(crate::ui::components::stdwidget_dialog_help::Event::Request));
        }
        state.modal(stdwidget_dialog::panel(
            crate::ui::components::stdwidget_attribute_editor::State::SCOPE,
            560.0,
            620.0,
            iced::widget::text("Attributes"),
            stdwidget_dialog::save_cancel(boolean::Event::Dialog(DialogAction::Save), boolean::Event::Dialog(DialogAction::Cancel)),
        ), |event| event)
    }

    fn layout(widget: &mut Element<'_, boolean::Event, Theme, ()>, tree: &mut Tree, size: Size) -> layout::Node {
        widget.as_widget_mut().layout(tree, &(), &layout::Limits::new(Size::ZERO, size))
    }

    #[test]
    fn measured_help_right_below_no_fit_and_resize_use_real_nodes() {
        let mut widget = widget(true);
        let mut tree = Tree::new(&widget);
        let wide = layout(&mut widget, &mut tree, Size::new(1280.0, 720.0));
        let child = wide.children()[1].bounds();
        let help = wide.children()[2].bounds();
        assert!(help.width > 0.0);
        assert!(help.x >= child.x + child.width);
        assert!(wide.bounds().contains(help.position()));
        let below = layout(&mut widget, &mut tree, Size::new(760.0, 720.0));
        let child_below = below.children()[1].bounds();
        let help_below = below.children()[2].bounds();
        assert!(help_below.height > 0.0);
        assert!(help_below.y >= child_below.y + child_below.height);
        assert_eq!(child.size(), child_below.size());
        let unsafe_node = layout(&mut widget, &mut tree, Size::new(480.0, 280.0));
        assert_eq!(unsafe_node.children()[2].size(), Size::ZERO);
        let wide_again = layout(&mut widget, &mut tree, Size::new(1280.0, 720.0));
        assert_eq!(wide_again.children()[2].bounds(), help);
    }

    #[test]
    fn measured_help_hidden_initially_preserves_dialog_size() {
        let mut closed = widget(false);
        let mut open = widget(true);
        let mut closed_tree = Tree::new(&closed);
        let mut open_tree = Tree::new(&open);
        let size = Size::new(1280.0, 720.0);
        let closed_node = layout(&mut closed, &mut closed_tree, size);
        let open_node = layout(&mut open, &mut open_tree, size);
        assert_eq!(closed_node.children()[2].size(), Size::ZERO);
        assert_eq!(closed_node.children()[1].size(), open_node.children()[1].size());
    }

    #[test]
    fn measured_help_shared_panel_has_usable_reading_and_close() {
        let mut panel = crate::ui::components::stdwidget_dialog_help::panel::<()>(
            super::super::HELP_SCOPE, HELP_WIDTH, Style::DIALOG_SETTINGS_HEIGHT,
            "Yes/No settings help", "Use Yes, No, true, false, 1, or 0; leave empty for no default.",
        );
        let mut tree = Tree::new(&panel);
        let node = panel.as_widget_mut().layout(&mut tree, &(), &layout::Limits::new(Size::ZERO, Size::new(320.0, 520.0)));
        assert!(usable(&node), "{node:#?}");
    }
}
