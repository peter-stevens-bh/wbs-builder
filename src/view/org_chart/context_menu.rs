//! Owns the organization-chart context menu state and presentation.

use crate::model::{AttributeId, WorkPackageId};
use crate::ui::components::stdwidget_hyperlink::LinkChoice;
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, row, scrollable, stack, text, tooltip,
};
use iced::{Element, Fill, Point, Size, keyboard};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextMenuEvent {
    Dismiss,
    Previous,
    Next,
    Activate,
    AddChild(u64),
    OpenLinks(u64),
    ChooseLink {
        session: u64,
        attribute_id: AttributeId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Focus {
    #[default]
    AddChild,
    OpenLink,
    Link(usize),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ChartMenuState {
    cursor_position: Option<Point>,
    position: Option<Point>,
    target: Option<WorkPackageId>,
    links: Vec<LinkChoice>,
    focus: Focus,
    session: u64,
}

impl ChartMenuState {
    pub(crate) fn move_cursor(&mut self, position: Point) {
        self.cursor_position = Some(position);
    }

    pub(crate) fn open(
        &mut self,
        target: WorkPackageId,
        links: Vec<LinkChoice>,
    ) -> Result<(), &'static str> {
        let session = self
            .session
            .checked_add(1)
            .ok_or("No more chart-menu sessions are available.")?;
        self.position = Some(self.cursor_position.unwrap_or(Point::new(0.0, 0.0)));
        self.target = Some(target);
        self.links = links;
        self.focus = Focus::AddChild;
        self.session = session;
        Ok(())
    }

    pub(crate) fn close(&mut self) {
        self.position = None;
        self.target = None;
        self.links.clear();
        self.focus = Focus::AddChild;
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

    pub(crate) fn active_event(&self) -> Option<ContextMenuEvent> {
        if !self.is_open() {
            return None;
        }
        match self.focus {
            Focus::AddChild => Some(ContextMenuEvent::AddChild(self.session)),
            Focus::OpenLink => Some(ContextMenuEvent::OpenLinks(self.session)),
            Focus::Link(index) => self
                .links
                .get(index)
                .map(|link| ContextMenuEvent::ChooseLink {
                    session: self.session,
                    attribute_id: link.id,
                }),
        }
    }

    pub(crate) fn navigate(&mut self, reverse: bool) -> Option<usize> {
        if !self.is_open() {
            return None;
        }
        match self.focus {
            Focus::AddChild | Focus::OpenLink => {
                if !self.links.is_empty() {
                    self.focus = if self.focus == Focus::AddChild {
                        Focus::OpenLink
                    } else {
                        Focus::AddChild
                    };
                }
                None
            }
            Focus::Link(index) => {
                let len = self.links.len();
                if len == 0 {
                    return None;
                }
                let next = if reverse {
                    (index + len - 1) % len
                } else {
                    (index + 1) % len
                };
                self.focus = Focus::Link(next);
                Some(next)
            }
        }
    }

    pub(crate) fn start_links(&mut self, session: u64) -> bool {
        if !self.is_open() || self.session != session || self.links.is_empty() {
            return false;
        }
        self.focus = Focus::Link(0);
        true
    }

    pub(crate) fn chosen_link(
        &self,
        session: u64,
        attribute_id: AttributeId,
    ) -> Option<WorkPackageId> {
        if self.is_open()
            && self.session == session
            && matches!(self.focus, Focus::Link(_))
            && self.links.iter().any(|link| link.id == attribute_id)
        {
            self.target
        } else {
            None
        }
    }

    pub(crate) fn allows_add_child(&self, session: u64) -> bool {
        self.is_open() && self.session == session && !matches!(self.focus, Focus::Link(_))
    }

    pub(crate) fn session(&self) -> u64 {
        self.session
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
    menu: ChartMenuState,
}

impl ChartContextMenu {
    pub(crate) fn new(position: Point, size: Size, menu: &ChartMenuState) -> Self {
        Self {
            position,
            size,
            menu: menu.clone(),
        }
    }

    pub(crate) fn view(self) -> Element<'static, ContextMenuEvent> {
        chart_context_menu(self.position, self.size, self.menu)
    }
}

pub(crate) fn scroll_id(session: u64) -> String {
    format!("tree-link-menu-{session}")
}

pub(crate) fn scroll_offset(index: usize) -> f32 {
    index as f32 * CHART_MENU_ITEM_HEIGHT
}

fn chart_context_menu(
    position: Point,
    size: Size,
    menu: ChartMenuState,
) -> Element<'static, ContextMenuEvent> {
    let dismiss = opaque(
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(ContextMenuEvent::Dismiss)
        .on_right_press(ContextMenuEvent::Dismiss),
    );
    let mut items = column![];
    let count;
    if let Focus::Link(selected) = menu.focus {
        count = menu.links.len();
        for (index, link) in menu.links.iter().enumerate() {
            let label = link.name.clone();
            let item = button(
                container(
                    text(label.clone())
                        .size(15)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(Fill)
                .clip(true),
            )
            .width(Fill)
            .height(CHART_MENU_ITEM_HEIGHT)
            .padding([10, 12])
            .on_press(ContextMenuEvent::ChooseLink {
                session: menu.session,
                attribute_id: link.id,
            })
            .style(move |_, status| {
                crate::ui::style::control_style(status, index == selected, false)
            });
            items = items.push(tooltip(item, text(label), tooltip::Position::Top));
        }
    } else {
        count = 2;
        let add = button(text("Add child").size(15))
            .width(Fill)
            .height(CHART_MENU_ITEM_HEIGHT)
            .padding([10, 12])
            .on_press(ContextMenuEvent::AddChild(menu.session))
            .style(move |_, status| {
                crate::ui::style::control_style(status, menu.focus == Focus::AddChild, false)
            });
        let open = button(text("Open link").size(15))
            .width(Fill)
            .height(CHART_MENU_ITEM_HEIGHT)
            .padding([10, 12])
            .style(move |_, status| {
                crate::ui::style::control_style(status, menu.focus == Focus::OpenLink, false)
            });
        let open = if menu.links.is_empty() {
            open
        } else {
            open.on_press(ContextMenuEvent::OpenLinks(menu.session))
        };
        items = items.push(add).push(open);
    }
    let width = CHART_MENU_WIDTH.min(size.width.max(0.0));
    let menu_height = (count as f32 * CHART_MENU_ITEM_HEIGHT + CHART_MENU_PADDING * 2.0)
        .min(size.height.max(0.0));
    let panel = opaque(
        container(
            scrollable(items)
                .id(scroll_id(menu.session))
                .height((menu_height - CHART_MENU_PADDING * 2.0).max(0.0)),
        )
        .padding(CHART_MENU_PADDING)
        .width(width)
        .height(menu_height)
        .style(crate::ui::style::panel_style),
    );
    let x = position.x.clamp(0.0, (size.width - width).max(0.0));
    let y = position.y.clamp(0.0, (size.height - menu_height).max(0.0));
    let content = stack![
        dismiss,
        column![Space::new().height(y), row![Space::new().width(x), panel]]
    ]
    .width(Fill)
    .height(Fill)
    .into();
    menu_keyboard(content, menu)
}

fn menu_keyboard<Renderer: iced::advanced::Renderer + 'static>(
    content: Element<'static, ContextMenuEvent, iced::Theme, Renderer>,
    menu: ChartMenuState,
) -> Element<'static, ContextMenuEvent, iced::Theme, Renderer> {
    crate::ui::components::stdwidget_keyboard::capture(content, move |key, modifiers| {
        menu.key_event(key, modifiers)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_menu_space_cannot_activate_a_focused_background_control() {
        use crate::ui::components::stdwidget_dialog::focusable_control_with_id;
        use iced::advanced::widget::{Operation, Tree, operation};
        use iced::advanced::{Layout, Shell, clipboard, layout, mouse};
        use iced::{Event, Rectangle, Theme};

        let background = focusable_control_with_id(
            Space::new().width(100).height(100).into(),
            ContextMenuEvent::Dismiss,
            Some("background-link".into()),
        );
        let mut menu = ChartMenuState::default();
        menu.open(WorkPackageId::new(), vec![]).unwrap();
        let overlay = menu_keyboard(Space::new().width(100).height(100).into(), menu);
        let mut content: Element<'_, ContextMenuEvent, Theme, ()> =
            stack![background, overlay].into();
        let mut tree = Tree::new(&content);
        let node = content.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(100.0, 100.0)),
        );
        let mut focus = operation::focusable::focus::<()>("background-link".into());
        content.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut focus),
        );
        let mut focused = operation::focusable::is_focused("background-link".into());
        content.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut focused),
        );
        assert!(matches!(focused.finish(), operation::Outcome::Some(true)));
        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        content.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert!(shell.is_event_captured());
        assert_eq!(messages, [ContextMenuEvent::Activate]);
    }

    #[test]
    fn chart_menu_state_tracks_stable_target_and_pointer_position() {
        let target = WorkPackageId::new();
        let mut menu = ChartMenuState::default();

        menu.move_cursor(Point::new(24.0, 32.0));
        menu.open(target, vec![]).unwrap();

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

    #[test]
    fn chart_menu_link_choice_navigation_selects_each_link() {
        let target = WorkPackageId::new();
        let first_link = AttributeId::new();
        let second_link = AttributeId::new();
        let mut menu = ChartMenuState::default();

        menu.open(
            target,
            vec![
                LinkChoice {
                    id: first_link,
                    name: "First".to_owned(),
                },
                LinkChoice {
                    id: second_link,
                    name: "Second".to_owned(),
                },
            ],
        )
        .unwrap();
        let session = menu.session();

        assert!(menu.start_links(session));
        assert_eq!(
            menu.active_event(),
            Some(ContextMenuEvent::ChooseLink {
                session,
                attribute_id: first_link,
            })
        );

        assert_eq!(menu.navigate(false), Some(1));
        assert_eq!(
            menu.active_event(),
            Some(ContextMenuEvent::ChooseLink {
                session,
                attribute_id: second_link,
            })
        );

        assert_eq!(menu.navigate(true), Some(0));
        assert_eq!(
            menu.active_event(),
            Some(ContextMenuEvent::ChooseLink {
                session,
                attribute_id: first_link,
            })
        );
    }

    #[test]
    fn chart_menu_link_choice_navigation_wraps_at_both_ends() {
        let first_link = AttributeId::new();
        let last_link = AttributeId::new();
        let mut menu = ChartMenuState::default();

        menu.open(
            WorkPackageId::new(),
            vec![
                LinkChoice {
                    id: first_link,
                    name: "First".to_owned(),
                },
                LinkChoice {
                    id: last_link,
                    name: "Last".to_owned(),
                },
            ],
        )
        .unwrap();
        let session = menu.session();
        assert!(menu.start_links(session));

        assert_eq!(menu.navigate(true), Some(1));
        assert_eq!(
            menu.active_event(),
            Some(ContextMenuEvent::ChooseLink {
                session,
                attribute_id: last_link,
            })
        );

        assert_eq!(menu.navigate(false), Some(0));
        assert_eq!(
            menu.active_event(),
            Some(ContextMenuEvent::ChooseLink {
                session,
                attribute_id: first_link,
            })
        );
    }

    #[test]
    fn chart_menu_rejects_link_actions_from_stale_sessions() {
        let target = WorkPackageId::new();
        let link_id = AttributeId::new();
        let links = vec![LinkChoice {
            id: link_id,
            name: "Project".to_owned(),
        }];
        let mut menu = ChartMenuState::default();

        menu.open(target, links.clone()).unwrap();
        let stale_session = menu.session();
        menu.close();
        menu.open(target, links).unwrap();
        let current_session = menu.session();

        assert_ne!(stale_session, current_session);
        assert!(!menu.start_links(stale_session));
        assert_eq!(menu.chosen_link(stale_session, link_id), None);
        assert!(!menu.allows_add_child(stale_session));
        assert!(menu.allows_add_child(current_session));

        assert!(menu.start_links(current_session));
        assert_eq!(menu.chosen_link(stale_session, link_id), None);
        assert_eq!(menu.chosen_link(current_session, link_id), Some(target));
    }
}
