//! Owns the organization-chart context menu state and presentation.

use crate::model::WorkPackageId;
use iced::widget::{Space, button, column, container, mouse_area, opaque, row, stack, text};
use iced::{Element, Fill, Point, Size, keyboard};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextMenuEvent {
    Dismiss,
    Previous,
    Next,
    Activate,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ChartMenuState {
    cursor_position: Option<Point>,
    position: Option<Point>,
    target: Option<WorkPackageId>,
}

impl ChartMenuState {
    pub(crate) fn move_cursor(&mut self, position: Point) {
        self.cursor_position = Some(position);
    }

    pub(crate) fn open(&mut self, target: WorkPackageId) {
        self.position = Some(self.cursor_position.unwrap_or(Point::new(0.0, 0.0)));
        self.target = Some(target);
    }

    pub(crate) fn close(&mut self) {
        self.position = None;
        self.target = None;
    }

    pub(crate) fn reset(&mut self) {
        self.cursor_position = None;
        self.close();
    }

    pub(crate) fn is_open(&self) -> bool {
        self.position.is_some() && self.target.is_some()
    }

    pub(crate) fn target(&self) -> Option<WorkPackageId> {
        self.target
    }

    pub(crate) fn position(&self) -> Option<Point> {
        self.position
    }

    pub(crate) fn key_event(
        &self,
        key: &keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Option<ContextMenuEvent> {
        use keyboard::key::Named;
        let plain =
            !modifiers.control() && !modifiers.alt() && !modifiers.logo() && !modifiers.shift();
        match key.as_ref() {
            keyboard::Key::Named(Named::Escape | Named::Tab) => Some(ContextMenuEvent::Dismiss),
            keyboard::Key::Named(Named::ArrowUp) if plain => Some(ContextMenuEvent::Previous),
            keyboard::Key::Named(Named::ArrowDown) if plain => Some(ContextMenuEvent::Next),
            keyboard::Key::Named(Named::Enter | Named::Space) if plain => {
                Some(ContextMenuEvent::Activate)
            }
            keyboard::Key::Character(value) if plain && value == " " => {
                Some(ContextMenuEvent::Activate)
            }
            _ => None,
        }
    }
}

const CHART_MENU_WIDTH: f32 = 180.0;
const CHART_MENU_ITEM_HEIGHT: f32 = 36.0;
const CHART_MENU_PADDING: f32 = 8.0;

pub(crate) struct ChartContextMenu {
    position: Point,
    size: Size,
}

impl ChartContextMenu {
    pub(crate) fn new(position: Point, size: Size) -> Self {
        Self { position, size }
    }

    pub(crate) fn view(self) -> Element<'static, ContextMenuEvent> {
        chart_context_menu(self.position, self.size)
    }
}

fn chart_context_menu(position: Point, size: Size) -> Element<'static, ContextMenuEvent> {
    let dismiss = opaque(
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(ContextMenuEvent::Dismiss)
        .on_right_press(ContextMenuEvent::Dismiss),
    );
    let item = button(text("Add child").size(15))
        .width(Fill)
        .height(CHART_MENU_ITEM_HEIGHT)
        .padding([10, 12])
        .on_press(ContextMenuEvent::Activate)
        .style(|_, status| crate::ui::style::control_style(status, true, false));
    let panel = opaque(
        container(column![item])
            .padding(CHART_MENU_PADDING)
            .width(CHART_MENU_WIDTH)
            .style(crate::ui::style::panel_style),
    );
    let menu_height = CHART_MENU_ITEM_HEIGHT + CHART_MENU_PADDING * 2.0;
    let x = position
        .x
        .clamp(0.0, (size.width - CHART_MENU_WIDTH).max(0.0));
    let y = position.y.clamp(0.0, (size.height - menu_height).max(0.0));
    stack![
        dismiss,
        column![Space::new().height(y), row![Space::new().width(x), panel]]
    ]
    .width(Fill)
    .height(Fill)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_menu_state_tracks_stable_target_and_pointer_position() {
        let target = WorkPackageId::new();
        let mut menu = ChartMenuState::default();

        menu.move_cursor(Point::new(24.0, 32.0));
        menu.open(target);

        assert!(menu.is_open());
        assert_eq!(menu.target(), Some(target));
        assert_eq!(menu.position(), Some(Point::new(24.0, 32.0)));

        menu.close();
        assert!(!menu.is_open());
        assert_eq!(menu.target(), None);
        assert_eq!(menu.position(), None);
    }

    #[test]
    fn chart_menu_keyboard_events_activate_and_dismiss_only_when_plain() {
        let menu = ChartMenuState::default();
        let enter = keyboard::Key::Named(keyboard::key::Named::Enter);
        let escape = keyboard::Key::Named(keyboard::key::Named::Escape);
        let up = keyboard::Key::Named(keyboard::key::Named::ArrowUp);

        assert_eq!(
            menu.key_event(&enter, keyboard::Modifiers::empty()),
            Some(ContextMenuEvent::Activate)
        );
        assert_eq!(
            menu.key_event(&escape, keyboard::Modifiers::empty()),
            Some(ContextMenuEvent::Dismiss)
        );
        assert_eq!(
            menu.key_event(&up, keyboard::Modifiers::empty()),
            Some(ContextMenuEvent::Previous)
        );
        assert_eq!(menu.key_event(&enter, keyboard::Modifiers::ALT,), None);
    }
}
