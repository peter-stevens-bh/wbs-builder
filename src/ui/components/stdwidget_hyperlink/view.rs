//! Builds the open-link button and renders its icon.

use super::open_control_id;
use crate::model::{AttributeId, WorkPackageId};
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::{Style, control_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Widget, layout, mouse, renderer};
use iced::widget::{button, text, tooltip};
use iced::{Element, Length, Rectangle, Size, Theme};

const ICON_SIZE: f32 = 16.0;

/// Builds a keyboard-focusable open button with a descriptive tooltip.
pub(crate) fn open_button<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    event: Message,
    package_id: WorkPackageId,
    attribute_id: AttributeId,
) -> Element<'static, Message, Theme, Renderer> {
    open_button_with_id(event, open_control_id(package_id, attribute_id))
}

pub(crate) fn open_button_with_id<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    event: Message,
    id: impl Into<iced::widget::Id>,
) -> Element<'static, Message, Theme, Renderer> {
    let button = button(Element::new(OpenIcon))
        .padding([4, 8])
        .style(|_, status| control_style(status, false, false))
        .on_press(event.clone());
    tooltip(
        stdwidget_dialog::focusable_control_with_id(button.into(), event, Some(id.into())),
        text("Open link"),
        tooltip::Position::Top,
    )
    .into()
}

struct OpenIcon;

impl<Message, Renderer: iced::advanced::Renderer> Widget<Message, Theme, Renderer> for OpenIcon {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(ICON_SIZE), Length::Fixed(ICON_SIZE))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, ICON_SIZE, ICON_SIZE)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let origin = layout.bounds().position();
        let mut line = |x, y, width, height| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(
                        iced::Point::new(origin.x + x, origin.y + y),
                        Size::new(width, height),
                    ),
                    ..renderer::Quad::default()
                },
                Style::INK,
            );
        };
        line(2.0, 5.0, 1.5, 9.0);
        line(2.0, 12.5, 9.0, 1.5);
        line(9.5, 9.0, 1.5, 5.0);
        line(2.0, 5.0, 5.0, 1.5);
        line(8.0, 2.0, 6.0, 1.5);
        line(12.5, 2.0, 1.5, 6.0);
        for offset in 0..6 {
            let offset = offset as f32;
            line(7.0 + offset, 8.0 - offset, 2.0, 2.0);
        }
    }
}
