//! Draws table borders and detects separator presses for resizing.

use super::{TableOptions, separator_at, table_border};
use iced::advanced::Renderer as _;
use iced::advanced::Widget;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector};

pub(super) fn wrap<'a, Message: Clone + 'a>(
    content: Element<'a, Message>,
    widths: Vec<f32>,
    options: TableOptions<'a, Message>,
) -> Element<'a, Message> {
    Element::new(ResizableTable {
        content,
        column_widths: widths,
        enabled: options.enabled,
        on_start_resize: options.on_start_resize,
        resize_state: ResizeState::default(),
    })
}

#[derive(Default)]
struct ResizeState {
    active_index: Option<usize>,
}

struct ResizableTable<'a, Message> {
    content: Element<'a, Message>,
    column_widths: Vec<f32>,
    enabled: bool,
    on_start_resize: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    resize_state: ResizeState,
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, iced::Renderer>
    for ResizableTable<'a, Message>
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
        renderer: &iced::Renderer,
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
        renderer: &iced::Renderer,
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
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Mouse(mouse::Event::CursorLeft)
        ) {
            self.resize_state.active_index = None;
        }
        if self.enabled
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            )
            && let Some(index) = cursor.position().and_then(|position| {
                separator_at(position, layout.bounds(), *viewport, &self.column_widths)
            })
        {
            self.resize_state.active_index = Some(index);
            if let Some(on_start_resize) = &self.on_start_resize {
                shell.publish(on_start_resize(index));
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
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.enabled
            && cursor.position().is_some_and(|position| {
                separator_at(position, layout.bounds(), *viewport, &self.column_widths).is_some()
            })
        {
            return mouse::Interaction::ResizingHorizontally;
        }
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
        renderer: &mut iced::Renderer,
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
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: table_border(theme),
                ..renderer::Quad::default()
            },
            iced::Color::TRANSPARENT,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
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
    use crate::ui::components::stdwidget_table::SEPARATOR_WIDTH;
    use iced::Point;

    #[test]
    fn separator_hit_testing_includes_nearby_pixels_and_respects_the_viewport() {
        let bounds = Rectangle {
            x: 100.0,
            y: 10.0,
            width: 242.0,
            height: 100.0,
        };
        let viewport = Rectangle {
            x: 178.0,
            y: 20.0,
            width: 122.0,
            height: 70.0,
        };
        let widths = [80.0, 80.0, 80.0];

        assert_eq!(
            separator_at(Point::new(178.0, 50.0), bounds, viewport, &widths),
            Some(0)
        );
        assert_eq!(
            separator_at(Point::new(185.0, 50.0), bounds, viewport, &widths),
            None
        );
        assert_eq!(
            separator_at(Point::new(257.0, 50.0), bounds, viewport, &widths),
            Some(1)
        );
        assert_eq!(
            separator_at(Point::new(266.0, 50.0), bounds, viewport, &widths),
            None
        );
        assert_eq!(
            separator_at(Point::new(180.0, 15.0), bounds, viewport, &widths),
            None
        );
    }

    #[test]
    fn outer_border_matches_separator_color_and_is_thicker() {
        let theme = Theme::Dark;
        let border = table_border(&theme);
        assert_eq!(
            border.color,
            theme.extended_palette().background.strong.color
        );
        assert!(border.width > SEPARATOR_WIDTH);
    }
}
