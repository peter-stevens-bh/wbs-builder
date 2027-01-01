//! Renders the WBS row context menu and its link-selection submenu.

use super::update::row_menu_key_event;
use super::{ContextMenuEvent, RowMenuAction, State};
use crate::ui::components::stdwidget_hyperlink;
use crate::ui::style::{control_style, panel_style};
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, row, scrollable, stack, text, tooltip,
};
use iced::{Element, Fill, Point, Size};

const ROW_MENU_WIDTH: f32 = 180.0;
const ROW_MENU_ITEM_HEIGHT: f32 = 36.0;
const ROW_MENU_PADDING: f32 = 8.0;

pub(crate) struct WbsContextMenu {
    position: Point,
    size: Size,
    root: bool,
    active: Option<ContextMenuEvent>,
    open_link: bool,
    session: u64,
    links: Vec<stdwidget_hyperlink::LinkChoice>,
    link_index: Option<usize>,
}

impl WbsContextMenu {
    /// Creates a row context menu at the given position and viewport size.
    pub(crate) fn new(position: Point, size: Size, state: &State) -> Self {
        Self {
            position,
            size,
            root: state.context_menu_root,
            active: state.row_menu_active_event(),
            open_link: state.context_menu_open_link,
            session: state.context_menu_session,
            links: state.context_menu_links.clone(),
            link_index: state.context_menu_link_index,
        }
    }

    /// Builds the row context menu and emits its local events.
    pub(crate) fn view(self) -> Element<'static, ContextMenuEvent> {
        context_menu(self)
    }
}

pub(crate) fn row_menu_scroll_id(session: u64) -> String {
    format!("grid-link-menu-{session}")
}

pub(crate) fn row_menu_scroll_offset(index: usize) -> f32 {
    index as f32 * ROW_MENU_ITEM_HEIGHT
}

fn context_menu(menu: WbsContextMenu) -> Element<'static, ContextMenuEvent> {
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
    if let Some(selected) = menu.link_index {
        for (index, link) in menu.links.iter().enumerate() {
            let label = link.name.clone();
            let button = button(
                container(
                    text(label.clone())
                        .size(15)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(Fill)
                .clip(true),
            )
            .width(Fill)
            .height(ROW_MENU_ITEM_HEIGHT)
            .padding([10, 12])
            .style(move |_, status| control_style(status, index == selected, false))
            .on_press(ContextMenuEvent::ChooseLink {
                session: menu.session,
                attribute_id: link.id,
            });
            items = items.push(tooltip(button, text(label), tooltip::Position::Top));
        }
    } else {
        for action in RowMenuAction::ALL {
            let enabled = action.enabled(menu.root);
            let focused = enabled && menu.active == Some(ContextMenuEvent::Activate(action));
            let item = button(text(action.label()).size(15))
                .width(Fill)
                .height(ROW_MENU_ITEM_HEIGHT)
                .padding([10, 12])
                .style(move |_, status| control_style(status, focused, false));
            items = items.push(if enabled {
                item.on_press(ContextMenuEvent::Activate(action))
            } else {
                item
            });
        }
        let open = button(text("Open link").size(15))
            .width(Fill)
            .height(ROW_MENU_ITEM_HEIGHT)
            .padding([10, 12])
            .style(move |_, status| control_style(status, menu.open_link, false));
        items = items.push(if menu.links.is_empty() {
            open
        } else {
            open.on_press(ContextMenuEvent::OpenLinks(menu.session))
        });
    }
    let count = if menu.link_index.is_some() {
        menu.links.len()
    } else {
        RowMenuAction::ALL.len() + 1
    };
    let width = ROW_MENU_WIDTH.min(menu.size.width.max(0.0));
    let height = (count as f32 * ROW_MENU_ITEM_HEIGHT + ROW_MENU_PADDING * 2.0)
        .min(menu.size.height.max(0.0));
    let panel = opaque(
        container(
            scrollable(items)
                .id(row_menu_scroll_id(menu.session))
                .height((height - ROW_MENU_PADDING * 2.0).max(0.0)),
        )
        .padding(ROW_MENU_PADDING)
        .width(width)
        .height(height)
        .style(panel_style),
    );
    let x = menu
        .position
        .x
        .clamp(0.0, (menu.size.width - width).max(0.0));
    let y = menu
        .position
        .y
        .clamp(0.0, (menu.size.height - height).max(0.0));
    let content = stack![
        dismiss,
        column![Space::new().height(y), row![Space::new().width(x), panel]]
    ]
    .width(Fill)
    .height(Fill)
    .into();
    let active = menu.active;
    crate::ui::components::stdwidget_keyboard::capture(content, move |key, modifiers| {
        row_menu_key_event(key, modifiers, active)
    })
}
