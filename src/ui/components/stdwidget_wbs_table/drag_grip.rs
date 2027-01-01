//! Renders the hierarchy drag grip and manages its widget-local focus.

use super::model::drag_grip_label;
use super::{DragMode, Event};
use crate::model::WorkPackageId;
use crate::ui::style::{Style, TextStyleExt};
use iced::advanced::Renderer as _;
use iced::advanced::Widget;
use iced::advanced::widget::{self, Operation, Tree, operation, tree};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};
use iced::widget::{container, mouse_area, text};
use iced::{Element, Event as IcedEvent, Length, Rectangle, Size, Theme, Vector, keyboard};

pub(super) const DRAG_GRIP_WIDTH: f32 = 24.0;

pub(crate) fn drag_grip_id(package_id: WorkPackageId) -> String {
    format!("wbs-drag-grip-{package_id}")
}

pub(super) fn hierarchy_grip(
    package_id: WorkPackageId,
    drag_active: bool,
) -> Element<'static, Event> {
    let content = mouse_area(
        container(text(drag_grip_label()).size(14).color_muted())
            .width(DRAG_GRIP_WIDTH)
            .height(24.0)
            .center_x(DRAG_GRIP_WIDTH)
            .center_y(24.0),
    )
    .on_press(Event::MoveGripPressed {
        source: package_id,
        mode: DragMode::Pointer,
    })
    .into();
    Element::new(HierarchyDragGrip {
        content,
        on_pickup: Event::KeyboardMoveGripPressed {
            source: package_id,
            mode: DragMode::Keyboard,
        },
        id: drag_grip_id(package_id).into(),
        drag_active,
    })
}

#[derive(Default)]
struct DragGripFocus {
    focused: bool,
}

impl operation::Focusable for DragGripFocus {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

struct HierarchyDragGrip {
    content: Element<'static, Event>,
    on_pickup: Event,
    id: widget::Id,
    drag_active: bool,
}

impl Widget<Event, Theme, iced::Renderer> for HierarchyDragGrip {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<DragGripFocus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(DragGripFocus::default())
    }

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
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.focusable(
            Some(&self.id),
            layout.bounds(),
            tree.state.downcast_mut::<DragGripFocus>(),
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &IcedEvent,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Event>,
        viewport: &Rectangle,
    ) {
        if matches!(
            event,
            IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) {
            let focused = cursor
                .position()
                .is_some_and(|point| viewport.contains(point) && layout.bounds().contains(point));
            tree.state.downcast_mut::<DragGripFocus>().focused = focused;
            shell.request_redraw();
        }
        if let IcedEvent::Keyboard(keyboard::Event::KeyPressed {
            key,
            modifiers,
            repeat: false,
            ..
        }) = event
            && !self.drag_active
            && tree.state.downcast_ref::<DragGripFocus>().focused
            && !modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo()
            && matches!(
                key.as_ref(),
                keyboard::Key::Named(keyboard::key::Named::Enter | keyboard::key::Named::Space)
                    | keyboard::Key::Character(" ")
            )
        {
            shell.publish(self.on_pickup.clone());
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
        if tree.state.downcast_ref::<DragGripFocus>().focused {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: iced::Border {
                        color: Style::ACCENT_FOCUS,
                        width: 1.0,
                        radius: 2.0.into(),
                    },
                    ..renderer::Quad::default()
                },
                iced::Color::TRANSPARENT,
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Event, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
