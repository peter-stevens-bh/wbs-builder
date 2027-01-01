//! Adapts WBS data and interaction state to the reusable table widget.

use crate::model::{
    AttributeDefinitions, AttributeId, HierarchyCode, WorkBreakdownStructure, WorkPackageId,
};
use crate::ui::components::stdwidget_hyperlink;
use iced::keyboard;

mod model;
mod view;

pub(crate) use view::{
    WbsContextMenu, WbsTableView, attribute_cell_scope_id, drag_grip_id, hyperlink_control_id,
    row_menu_scroll_id, row_menu_scroll_offset,
};

pub(crate) use model::RowMenuAction;
pub(crate) use model::TableModel;
use model::{adjacent_drag_target, hierarchy_depth, hierarchy_indentation};

const ATTRIBUTE_COLUMN_WIDTH: f32 = 240.0;
const KEYBOARD_MENU_POSITION: Position = Position { x: 0.0, y: 0.0 };

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Position {
    pub(crate) x: f32,
    pub(crate) y: f32,
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) column_widths: Vec<f32>,
    pub(crate) selected: Option<HierarchyCode>,
    pub(crate) context_menu: Option<Position>,
    cursor_position: Option<Position>,
    column_drag: Option<(usize, f32, f32)>,
    context_menu_root: bool,
    context_menu_action: Option<RowMenuAction>,
    context_menu_open_link: bool,
    context_menu_links: Vec<stdwidget_hyperlink::LinkChoice>,
    context_menu_link_index: Option<usize>,
    context_menu_package: Option<WorkPackageId>,
    context_menu_session: u64,
    next_drag_session: u64,
    drag: Option<DragState>,
}

struct DragState {
    session: u64,
    source: WorkPackageId,
    target: Option<WorkPackageId>,
    selection_before: Option<HierarchyCode>,
    mode: DragMode,
    visible: Vec<WorkPackageId>,
    commit_pending: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DragMode {
    Pointer,
    Keyboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DragPresentation {
    pub(crate) session: u64,
    pub(crate) source: WorkPackageId,
    pub(crate) target: Option<WorkPackageId>,
    pub(crate) mode: DragMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DragCancellation {
    pub(crate) source: WorkPackageId,
    pub(crate) mode: DragMode,
}

/// Defines WBS table event handling, selection, and resize state.
pub(crate) trait WbsTable {
    /// Updates local table state and returns an outcome for workspace coordination.
    fn update(&mut self, event: Event) -> Outcome;
    /// Maps a supported key press to a table event.
    fn key_event(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<Event>;
    /// Resets selection, resizing, and column widths for a newly imported WBS.
    fn reset(&mut self, wbs: &WorkBreakdownStructure);
    /// Preserves matching column widths while applying changed definitions.
    fn apply_definitions(&mut self, old: &AttributeDefinitions, new: &AttributeDefinitions);
    /// Tracks the cursor and updates an active column resize.
    fn move_cursor(&mut self, position: Position);
    /// Ends an active column resize.
    fn stop_resize(&mut self);
    /// Begins resizing an available column at the current cursor position.
    fn start_resize(&mut self, index: usize) -> Result<(), &'static str>;
    /// Opens the context menu for a row at the current cursor position.
    fn open_row_menu(&mut self, code: HierarchyCode, root: bool) -> Result<(), &'static str>;
    /// Opens the context menu for the selected row at a keyboard fallback position.
    fn open_selected_row_menu(&mut self, root: bool) -> Result<(), &'static str>;
    /// Closes the row menu and clears its keyboard state.
    fn close_row_menu(&mut self);
}

impl WbsTable for State {
    fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::ContextMenuAt { session, event } => {
                if self.context_menu.is_some() && self.context_menu_session == session {
                    self.update(Event::ContextMenu(event))
                } else {
                    Outcome::Handled
                }
            }
            Event::SelectRow {
                package_id,
                clicked_attribute_id,
                focus_after,
            } => Outcome::SelectRow {
                package_id,
                clicked_attribute_id,
                focus_after,
            },
            Event::ContextMenu(ContextMenuEvent::Dismiss) => {
                self.close_row_menu();
                Outcome::DismissRowMenu
            }
            Event::ContextMenu(ContextMenuEvent::Previous) => self.navigate_row_menu(true),
            Event::ContextMenu(ContextMenuEvent::Next) => self.navigate_row_menu(false),
            Event::ContextMenu(ContextMenuEvent::Activate(action)) => {
                if self.context_menu.is_some()
                    && self.context_menu_link_index.is_none()
                    && action.enabled(self.context_menu_root)
                {
                    self.context_menu_action = Some(action);
                    Outcome::InsertRow { action }
                } else {
                    Outcome::Handled
                }
            }
            Event::ContextMenu(ContextMenuEvent::OpenLinks(session)) => {
                if self.context_menu.is_some()
                    && self.context_menu_session == session
                    && self.context_menu_package.is_some()
                    && !self.context_menu_links.is_empty()
                {
                    self.context_menu_link_index = Some(0);
                    Outcome::ScrollRowMenu { session, index: 0 }
                } else {
                    Outcome::Handled
                }
            }
            Event::ContextMenu(ContextMenuEvent::ChooseLink {
                session,
                attribute_id,
            }) => {
                if self.context_menu.is_none()
                    || self.context_menu_session != session
                    || self.context_menu_link_index.is_none()
                    || !self
                        .context_menu_links
                        .iter()
                        .any(|link| link.id == attribute_id)
                {
                    return Outcome::Handled;
                }
                let Some(package_id) = self.context_menu_package else {
                    return Outcome::Handled;
                };
                self.close_row_menu();
                Outcome::OpenMenuHyperlink {
                    package_id,
                    attribute_id,
                }
            }
            Event::StartColumnResize(index) => Outcome::StartColumnResize(index),
            Event::OpenRowMenu(id) => Outcome::OpenRowMenu(id),
            Event::OpenSelectedRowMenu => Outcome::OpenSelectedRowMenu,
            Event::EditAttribute {
                package_id,
                attribute_id,
            } => Outcome::EditAttribute {
                package_id,
                attribute_id,
            },
            Event::OpenHyperlink {
                package_id,
                attribute_id,
            } => Outcome::OpenHyperlink {
                package_id,
                attribute_id,
            },
            Event::CellInput {
                package_id,
                attribute_id,
                value,
            } => Outcome::CellInput {
                package_id,
                attribute_id,
                value,
            },
            Event::ToggleAttribute {
                package_id,
                attribute_id,
                value,
            } => Outcome::ToggleAttribute {
                package_id,
                attribute_id,
                value,
            },
            Event::ChooseAttribute {
                package_id,
                attribute_id,
                value,
            } => Outcome::ChooseAttribute {
                package_id,
                attribute_id,
                value,
            },
            Event::SaveAttribute => Outcome::SaveAttribute,
            Event::MoveGripPressed { source, mode }
            | Event::KeyboardMoveGripPressed { source, mode } => {
                if self.drag.is_some() {
                    Outcome::Handled
                } else {
                    Outcome::StartMove { source, mode }
                }
            }
            Event::MoveTargetEntered { session, target }
            | Event::KeyboardMoveTargetMoved { session, target } => {
                if let Some(drag) = self
                    .drag
                    .as_mut()
                    .filter(|drag| drag.session == session && !drag.commit_pending)
                {
                    drag.target = Some(target);
                }
                Outcome::Handled
            }
            Event::MoveTargetExited { session, target } => {
                if let Some(drag) = self.drag.as_mut().filter(|drag| {
                    drag.session == session && drag.target == Some(target) && !drag.commit_pending
                }) {
                    drag.target = None;
                }
                Outcome::Handled
            }
            Event::CommitMove { session } => {
                let Some(drag) = self
                    .drag
                    .as_mut()
                    .filter(|drag| drag.session == session && !drag.commit_pending)
                else {
                    return Outcome::Handled;
                };
                let Some(target) = drag.target else {
                    let cancellation = DragCancellation {
                        source: drag.source,
                        mode: drag.mode,
                    };
                    self.cancel_drag();
                    return Outcome::MoveCancelled {
                        source: cancellation.source,
                        mode: cancellation.mode,
                    };
                };
                drag.commit_pending = true;
                Outcome::MoveCommitted {
                    session,
                    source: drag.source,
                    target,
                }
            }
            Event::CancelMove { session } => {
                let Some(cancellation) = self
                    .drag
                    .as_ref()
                    .filter(|drag| drag.session == session)
                    .map(|drag| DragCancellation {
                        source: drag.source,
                        mode: drag.mode,
                    })
                else {
                    return Outcome::Handled;
                };
                self.cancel_drag();
                Outcome::MoveCancelled {
                    source: cancellation.source,
                    mode: cancellation.mode,
                }
            }
        }
    }

    fn key_event(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        use keyboard::key::Named;
        let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo();
        if self.context_menu.is_some() {
            return row_menu_key_event(key, modifiers, self.row_menu_active_event())
                .map(Event::ContextMenu);
        }
        if let Some(drag) = self.drag.as_ref() {
            let plain =
                !modifiers.control() && !modifiers.alt() && !modifiers.logo() && !modifiers.shift();
            let current = drag.target.unwrap_or(drag.source);
            return match key.as_ref() {
                keyboard::Key::Named(Named::ArrowUp | Named::ArrowDown) if plain => {
                    let forward = matches!(key.as_ref(), keyboard::Key::Named(Named::ArrowDown));
                    Some(Event::KeyboardMoveTargetMoved {
                        session: drag.session,
                        target: adjacent_drag_target(&drag.visible, current, forward)
                            .unwrap_or(current),
                    })
                }
                keyboard::Key::Named(Named::Enter) if plain => Some(Event::CommitMove {
                    session: drag.session,
                }),
                keyboard::Key::Named(Named::Escape | Named::Tab) => Some(Event::CancelMove {
                    session: drag.session,
                }),
                _ => None,
            };
        }
        let open_shortcut = (matches!(key, keyboard::Key::Named(Named::F10))
            && modifiers.shift()
            && !modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo())
            || (matches!(key, keyboard::Key::Named(Named::ContextMenu))
                && plain
                && !modifiers.shift());
        if open_shortcut && self.selected.is_some() {
            Some(Event::OpenSelectedRowMenu)
        } else {
            None
        }
    }

    fn reset(&mut self, wbs: &WorkBreakdownStructure) {
        let hierarchy_width = 320.0
            + wbs
                .iter()
                .map(|node| hierarchy_indentation(hierarchy_depth(node)))
                .fold(0.0, f32::max);
        self.column_widths = std::iter::once(hierarchy_width)
            .chain(std::iter::repeat_n(
                ATTRIBUTE_COLUMN_WIDTH,
                wbs.attribute_names().len(),
            ))
            .collect();
        self.column_drag = None;
        self.selected = None;
        self.drag = None;
        self.close_row_menu();
    }

    fn apply_definitions(&mut self, old: &AttributeDefinitions, new: &AttributeDefinitions) {
        let mut widths = vec![self.column_widths[0]];
        widths.extend(new.as_slice().iter().map(|definition| {
            old.as_slice()
                .iter()
                .position(|old| old.id == definition.id)
                .map_or(ATTRIBUTE_COLUMN_WIDTH, |index| {
                    self.column_widths[index + 1]
                })
        }));
        self.column_widths = widths;
    }

    fn move_cursor(&mut self, position: Position) {
        self.cursor_position = Some(position);
        if let Some((index, start, width)) = self.column_drag {
            self.column_widths[index] = (width + position.x - start).max(80.0);
        }
    }

    fn stop_resize(&mut self) {
        self.column_drag = None;
    }

    fn start_resize(&mut self, index: usize) -> Result<(), &'static str> {
        let (Some(width), Some(position)) = (self.column_widths.get(index), self.cursor_position)
        else {
            return Err("The column separator is not available.");
        };
        self.column_drag = Some((index, position.x, *width));
        Ok(())
    }

    fn open_row_menu(&mut self, code: HierarchyCode, root: bool) -> Result<(), &'static str> {
        let position = self
            .cursor_position
            .ok_or("The pointer position is not available.")?;
        self.open_row_menu_at(code, root, position)
    }

    fn open_selected_row_menu(&mut self, root: bool) -> Result<(), &'static str> {
        let code = self
            .selected
            .clone()
            .ok_or("No work package is selected.")?;
        self.open_row_menu_at(
            code,
            root,
            self.cursor_position.unwrap_or(KEYBOARD_MENU_POSITION),
        )
    }

    fn close_row_menu(&mut self) {
        self.context_menu = None;
        self.context_menu_root = false;
        self.context_menu_action = None;
        self.context_menu_open_link = false;
        self.context_menu_links.clear();
        self.context_menu_link_index = None;
        self.context_menu_package = None;
    }
}

impl State {
    pub(crate) fn start_drag(
        &mut self,
        source: WorkPackageId,
        mode: DragMode,
        wbs: &WorkBreakdownStructure,
    ) -> Result<u64, String> {
        if self.drag.is_some() {
            return Err("A work-package move is already active.".to_owned());
        }
        let source_node = wbs
            .iter()
            .find(|node| node.content.id() == source)
            .ok_or("The source work package is no longer available.")?;
        if source_node.parent().is_none() {
            return Err("The root work package cannot be moved.".to_owned());
        }
        let session = self
            .next_drag_session
            .checked_add(1)
            .ok_or("No more work-package move sessions are available.")?;
        self.next_drag_session = session;
        self.stop_resize();
        self.close_row_menu();
        self.drag = Some(DragState {
            session,
            source,
            target: None,
            selection_before: self.selected.clone(),
            mode,
            visible: wbs.iter().map(|node| node.content.id()).collect(),
            commit_pending: false,
        });
        self.selected = Some(source_node.content.hierarchy_code.clone());
        Ok(session)
    }

    pub(crate) fn cancel_drag(&mut self) -> Option<DragCancellation> {
        let drag = self.drag.take()?;
        self.selected = drag.selection_before;
        Some(DragCancellation {
            source: drag.source,
            mode: drag.mode,
        })
    }

    pub(crate) fn complete_drag(&mut self, moved_code: HierarchyCode) {
        if self.drag.take().is_some() {
            self.selected = Some(moved_code);
        }
    }

    pub(crate) fn clear_project(&mut self) {
        self.column_widths.clear();
        self.column_drag = None;
        self.context_menu = None;
        self.cursor_position = None;
        self.selected = None;
        self.drag = None;
        self.close_row_menu();
    }

    pub(crate) fn drag_presentation(&self) -> Option<DragPresentation> {
        self.drag.as_ref().map(|drag| DragPresentation {
            session: drag.session,
            source: drag.source,
            target: drag.target,
            mode: drag.mode,
        })
    }

    pub(crate) fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub(crate) fn is_resizing(&self) -> bool {
        self.column_drag.is_some()
    }

    pub(crate) fn row_menu_target_is_root(&self) -> bool {
        self.context_menu_root
    }

    pub(crate) fn row_menu_action(&self) -> Option<RowMenuAction> {
        self.context_menu_action
    }

    pub(crate) fn row_menu_package(&self) -> Option<WorkPackageId> {
        self.context_menu_package
    }

    pub(crate) fn row_menu_session(&self) -> u64 {
        self.context_menu_session
    }

    pub(crate) fn has_menu_pointer(&self) -> bool {
        self.cursor_position.is_some()
    }

    pub(crate) fn set_row_menu_links(
        &mut self,
        package_id: WorkPackageId,
        links: Vec<stdwidget_hyperlink::LinkChoice>,
    ) {
        self.context_menu_package = Some(package_id);
        self.context_menu_links = links;
    }

    fn open_row_menu_at(
        &mut self,
        code: HierarchyCode,
        root: bool,
        position: Position,
    ) -> Result<(), &'static str> {
        let session = self
            .context_menu_session
            .checked_add(1)
            .ok_or("No more row-menu sessions are available.")?;
        self.stop_resize();
        self.selected = Some(code);
        self.context_menu = Some(position);
        self.context_menu_root = root;
        self.context_menu_action = RowMenuAction::first_enabled(root);
        self.context_menu_open_link = false;
        self.context_menu_links.clear();
        self.context_menu_link_index = None;
        self.context_menu_package = None;
        self.context_menu_session = session;
        Ok(())
    }

    pub(crate) fn row_menu_active_event(&self) -> Option<ContextMenuEvent> {
        if let Some(index) = self.context_menu_link_index {
            return self
                .context_menu_links
                .get(index)
                .map(|link| ContextMenuEvent::ChooseLink {
                    session: self.context_menu_session,
                    attribute_id: link.id,
                });
        }
        if self.context_menu_open_link {
            Some(ContextMenuEvent::OpenLinks(self.context_menu_session))
        } else {
            self.context_menu_action.map(ContextMenuEvent::Activate)
        }
    }

    fn navigate_row_menu(&mut self, reverse: bool) -> Outcome {
        if self.context_menu.is_none() {
            return Outcome::Handled;
        }
        if let Some(index) = self.context_menu_link_index {
            let len = self.context_menu_links.len();
            if len > 0 {
                let next = if reverse {
                    (index + len - 1) % len
                } else {
                    (index + 1) % len
                };
                self.context_menu_link_index = Some(next);
                return Outcome::ScrollRowMenu {
                    session: self.context_menu_session,
                    index: next,
                };
            }
            return Outcome::Handled;
        }
        let mut actions = RowMenuAction::ALL
            .into_iter()
            .filter(|action| action.enabled(self.context_menu_root))
            .map(Some)
            .collect::<Vec<_>>();
        if !self.context_menu_links.is_empty() {
            actions.push(None);
        }
        let current = if self.context_menu_open_link {
            None
        } else {
            self.context_menu_action
        };
        let index = actions
            .iter()
            .position(|action| *action == current)
            .unwrap_or(0);
        let next = if reverse {
            (index + actions.len() - 1) % actions.len()
        } else {
            (index + 1) % actions.len()
        };
        self.context_menu_action = actions[next];
        self.context_menu_open_link = actions[next].is_none();
        Outcome::Handled
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    SelectRow {
        package_id: WorkPackageId,
        clicked_attribute_id: Option<AttributeId>,
        focus_after: bool,
    },
    StartColumnResize(usize),
    OpenRowMenu(WorkPackageId),
    OpenSelectedRowMenu,
    ContextMenu(ContextMenuEvent),
    ContextMenuAt {
        session: u64,
        event: ContextMenuEvent,
    },
    EditAttribute {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    },
    OpenHyperlink {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    },
    CellInput {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        value: String,
    },
    ToggleAttribute {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        value: bool,
    },
    ChooseAttribute {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        value: String,
    },
    SaveAttribute,
    MoveGripPressed {
        source: WorkPackageId,
        mode: DragMode,
    },
    KeyboardMoveGripPressed {
        source: WorkPackageId,
        mode: DragMode,
    },
    MoveTargetEntered {
        session: u64,
        target: WorkPackageId,
    },
    MoveTargetExited {
        session: u64,
        target: WorkPackageId,
    },
    KeyboardMoveTargetMoved {
        session: u64,
        target: WorkPackageId,
    },
    CommitMove {
        session: u64,
    },
    CancelMove {
        session: u64,
    },
}

pub(crate) enum Outcome {
    Handled,
    DismissRowMenu,
    SelectRow {
        package_id: WorkPackageId,
        clicked_attribute_id: Option<AttributeId>,
        focus_after: bool,
    },
    InsertRow {
        action: RowMenuAction,
    },
    StartColumnResize(usize),
    OpenRowMenu(WorkPackageId),
    OpenSelectedRowMenu,
    EditAttribute {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    },
    OpenHyperlink {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    },
    OpenMenuHyperlink {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    },
    ScrollRowMenu {
        session: u64,
        index: usize,
    },
    CellInput {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        value: String,
    },
    ToggleAttribute {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        value: bool,
    },
    ChooseAttribute {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        value: String,
    },
    SaveAttribute,
    StartMove {
        source: WorkPackageId,
        mode: DragMode,
    },
    MoveCommitted {
        session: u64,
        source: WorkPackageId,
        target: WorkPackageId,
    },
    MoveCancelled {
        source: WorkPackageId,
        mode: DragMode,
    },
}

impl Event {
    pub(crate) fn is_move_event(&self) -> bool {
        matches!(
            self,
            Self::MoveGripPressed { .. }
                | Self::KeyboardMoveGripPressed { .. }
                | Self::MoveTargetEntered { .. }
                | Self::MoveTargetExited { .. }
                | Self::KeyboardMoveTargetMoved { .. }
                | Self::CommitMove { .. }
                | Self::CancelMove { .. }
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextMenuEvent {
    Dismiss,
    Previous,
    Next,
    Activate(RowMenuAction),
    OpenLinks(u64),
    ChooseLink {
        session: u64,
        attribute_id: AttributeId,
    },
}

fn row_menu_key_event(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
    active: Option<ContextMenuEvent>,
) -> Option<ContextMenuEvent> {
    use keyboard::key::Named;
    let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo() && !modifiers.shift();
    match key.as_ref() {
        keyboard::Key::Named(Named::Escape | Named::Tab) => Some(ContextMenuEvent::Dismiss),
        keyboard::Key::Named(Named::ArrowUp) if plain => Some(ContextMenuEvent::Previous),
        keyboard::Key::Named(Named::ArrowDown) if plain => Some(ContextMenuEvent::Next),
        keyboard::Key::Named(Named::Enter | Named::Space) if plain => active,
        keyboard::Key::Character(value) if plain && value == " " => active,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::view::{hierarchy_connector, hyperlink_control, table};
    use super::*;
    use crate::model::WorkBreakdownStructure;
    use crate::model::WorkPackageSeed;
    use iced::advanced::widget::{Tree, operation};
    use iced::advanced::{Layout, Shell, layout, mouse};
    use iced::widget::{Space, container};
    use iced::{Element, Event as IcedEvent, Rectangle, Size, Theme};
    use tree_struct::NodeBuilder;

    #[test]
    fn blank_hyperlink_control_click_edits_once_and_right_click_opens_row_menu() {
        let package_id = WorkPackageId::new();
        let attribute_id = AttributeId::new();
        let mut element: Element<'static, Event, Theme, ()> = hyperlink_control(
            container(Space::new().width(80).height(30)).into(),
            package_id,
            attribute_id,
        );
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(200.0, 100.0)),
        );
        let cursor = mouse::Cursor::Available(node.bounds().center());
        let viewport = Rectangle::with_size(node.size());
        let mut messages = Vec::new();
        for button in [mouse::Button::Left, mouse::Button::Right] {
            element.as_widget_mut().update(
                &mut tree,
                &IcedEvent::Mouse(mouse::Event::ButtonPressed(button)),
                Layout::new(&node),
                cursor,
                &(),
                &mut iced::advanced::clipboard::Null,
                &mut Shell::new(&mut messages),
                &viewport,
            );
        }
        assert!(matches!(
            messages.as_slice(),
            [Event::EditAttribute { package_id: p, attribute_id: a }, Event::OpenRowMenu(menu)]
                if *p == package_id && *a == attribute_id && *menu == package_id
        ));
    }

    #[test]
    fn focused_hyperlink_control_emits_its_cell_identity_on_space() {
        let package_id = WorkPackageId::new();
        let attribute_id = AttributeId::new();
        let mut element: Element<'static, Event, Theme, ()> = hyperlink_control(
            container(Space::new().width(80).height(30)).into(),
            package_id,
            attribute_id,
        );
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(200.0, 100.0)),
        );
        let mut focus =
            operation::focusable::focus(hyperlink_control_id(package_id, attribute_id).into());
        element
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = IcedEvent::Keyboard(keyboard::Event::KeyPressed {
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
        element.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut iced::advanced::clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert!(shell.is_event_captured());
        assert!(matches!(
            messages.as_slice(),
            [Event::EditAttribute { package_id: p, attribute_id: a }] if *p == package_id && *a == attribute_id
        ));
    }

    fn drag_test_wbs() -> WorkBreakdownStructure {
        let package = |code: &str, value: &str| {
            WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
        };
        WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Root"))
                .child(NodeBuilder::new(package("1.1", "First")))
                .child(
                    NodeBuilder::new(package("1.2", "Second"))
                        .child(NodeBuilder::new(package("1.2.1", "Detail"))),
                )
                .build(),
            vec!["Name".into()],
        )
        .unwrap()
    }

    fn drag_id(wbs: &WorkBreakdownStructure, code: &str) -> WorkPackageId {
        wbs.node(&HierarchyCode::parse(code).unwrap())
            .unwrap()
            .content
            .id()
    }

    #[test]
    fn escape_dismisses_only_an_open_context_menu() {
        let mut state = State::default();
        let escape = keyboard::Key::Named(keyboard::key::Named::Escape);
        let modifiers = keyboard::Modifiers::empty();
        assert!(state.key_event(&escape, modifiers).is_none());
        state.context_menu = Some(Position { x: 1.0, y: 2.0 });
        assert!(
            state
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::Enter),
                    modifiers
                )
                .is_none()
        );
        let event = state.key_event(&escape, modifiers).unwrap();
        assert!(matches!(state.update(event), Outcome::DismissRowMenu));
        assert!(state.context_menu.is_none());
    }

    #[test]
    fn row_menu_keyboard_opens_navigates_wraps_and_activates() {
        let mut state = State::default();
        let context_menu = keyboard::Key::Named(keyboard::key::Named::ContextMenu);
        assert!(
            state
                .key_event(&context_menu, keyboard::Modifiers::empty())
                .is_none()
        );

        state.selected = Some(HierarchyCode::parse("1").unwrap());
        let event = state
            .key_event(&context_menu, keyboard::Modifiers::empty())
            .unwrap();
        assert!(matches!(event, Event::OpenSelectedRowMenu));
        state.open_selected_row_menu(true).unwrap();
        assert_eq!(state.row_menu_action(), Some(RowMenuAction::NewParent));

        let previous = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::ArrowUp),
                keyboard::Modifiers::empty(),
            )
            .unwrap();
        assert!(matches!(state.update(previous), Outcome::Handled));
        assert_eq!(state.row_menu_action(), Some(RowMenuAction::NewParent));

        let next = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::ArrowDown),
                keyboard::Modifiers::empty(),
            )
            .unwrap();
        assert!(matches!(state.update(next), Outcome::Handled));
        assert_eq!(state.row_menu_action(), Some(RowMenuAction::NewParent));

        let activate = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::Space),
                keyboard::Modifiers::empty(),
            )
            .unwrap();
        assert!(matches!(
            state.update(activate),
            Outcome::InsertRow {
                action: RowMenuAction::NewParent,
            }
        ));
    }

    #[test]
    fn shift_f10_opens_nonroot_menu_and_tab_or_escape_dismisses_without_activation() {
        let mut state = State::default();
        state.selected = Some(HierarchyCode::parse("1.1").unwrap());
        let f10 = keyboard::Key::Named(keyboard::key::Named::F10);
        let event = state.key_event(&f10, keyboard::Modifiers::SHIFT).unwrap();
        assert!(matches!(event, Event::OpenSelectedRowMenu));
        state.open_selected_row_menu(false).unwrap();
        assert_eq!(
            state.row_menu_action(),
            Some(RowMenuAction::AddSiblingBefore)
        );

        let dismiss = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::Tab),
                keyboard::Modifiers::SHIFT,
            )
            .unwrap();
        assert!(matches!(state.update(dismiss), Outcome::DismissRowMenu));
        assert!(state.context_menu.is_none());
        assert_eq!(state.selected, Some(HierarchyCode::parse("1.1").unwrap()));

        state.open_selected_row_menu(false).unwrap();
        let escape = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::Escape),
                keyboard::Modifiers::empty(),
            )
            .unwrap();
        assert!(matches!(state.update(escape), Outcome::DismissRowMenu));
        assert!(state.context_menu.is_none());
    }

    #[test]
    fn hierarchy_connectors_draw_one_segment_per_level() {
        for (depth, segments) in [(0, 0), (1, 1), (3, 3)] {
            let connector: Element<'_, Event> = hierarchy_connector(depth).into();
            assert_eq!(connector.as_widget().children().len(), segments);
        }
    }

    #[test]
    fn adapter_builds_cells_for_hierarchy_and_attributes() {
        let package = |code: &str, name: &str| {
            WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![name.into()])
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Root"))
                .child(NodeBuilder::new(package("1.1", "Child")))
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let model = TableModel::new(&wbs, &[320.0, 240.0], None, None);
        let table = table(model);

        assert_eq!(table.as_widget().children()[0].children.len(), 6);
    }

    #[test]
    fn adapter_builds_hierarchy_only_table() {
        let root = WorkPackageSeed::new(HierarchyCode::parse("1").unwrap(), vec![]);
        let wbs = WorkBreakdownStructure::new(NodeBuilder::new(root).build(), vec![]).unwrap();
        let model = TableModel::new(&wbs, &[320.0], None, None);
        let table = table(model);

        assert_eq!(table.as_widget().children()[0].children.len(), 2);
    }

    #[test]
    fn drag_state_begin_cancel_and_complete_restore_or_replace_selection() {
        let wbs = drag_test_wbs();
        let source = drag_id(&wbs, "1.1");
        let mut state = State::default();
        state.selected = Some(HierarchyCode::parse("1.2").unwrap());

        let first = state
            .start_drag(source, DragMode::Pointer, &wbs)
            .expect("movable source starts drag");
        assert_eq!(state.selected, Some(HierarchyCode::parse("1.1").unwrap()));
        assert!(matches!(
            state.drag_presentation(),
            Some(DragPresentation {
                session,
                source: actual,
                target: None,
                mode: DragMode::Pointer
            }) if session == first && actual == source
        ));
        let cancellation = state.cancel_drag().expect("active drag cancels");
        assert_eq!(cancellation.source, source);
        assert_eq!(state.selected, Some(HierarchyCode::parse("1.2").unwrap()));

        let second = state
            .start_drag(source, DragMode::Keyboard, &wbs)
            .expect("new drag starts");
        assert!(second > first);
        state.complete_drag(HierarchyCode::parse("1.2.2").unwrap());
        assert_eq!(state.selected, Some(HierarchyCode::parse("1.2.2").unwrap()));
        assert!(state.drag_presentation().is_none());
    }

    #[test]
    fn drag_state_rejects_stale_tokens_and_duplicate_releases() {
        let wbs = drag_test_wbs();
        let source = drag_id(&wbs, "1.1");
        let target = drag_id(&wbs, "1.2");
        let mut state = State::default();
        let session = state.start_drag(source, DragMode::Pointer, &wbs).unwrap();

        assert!(matches!(
            state.update(Event::MoveTargetEntered {
                session: session.wrapping_add(1),
                target,
            }),
            Outcome::Handled
        ));
        assert_eq!(state.drag_presentation().unwrap().target, None);
        assert!(matches!(
            state.update(Event::MoveTargetEntered { session, target }),
            Outcome::Handled
        ));
        assert!(matches!(
            state.update(Event::CommitMove { session }),
            Outcome::MoveCommitted {
                session: actual,
                source: actual_source,
                target: actual_target,
            } if actual == session && actual_source == source && actual_target == target
        ));
        assert!(matches!(
            state.update(Event::CommitMove { session }),
            Outcome::Handled
        ));
    }

    #[test]
    fn drag_target_exit_only_clears_the_matching_target() {
        let wbs = drag_test_wbs();
        let source = drag_id(&wbs, "1.1");
        let first = drag_id(&wbs, "1.2");
        let second = drag_id(&wbs, "1");
        let mut state = State::default();
        let session = state.start_drag(source, DragMode::Pointer, &wbs).unwrap();

        let _ = state.update(Event::MoveTargetEntered {
            session,
            target: first,
        });
        let _ = state.update(Event::MoveTargetEntered {
            session,
            target: second,
        });
        let _ = state.update(Event::MoveTargetExited {
            session,
            target: first,
        });
        assert_eq!(state.drag_presentation().unwrap().target, Some(second));
        let _ = state.update(Event::MoveTargetExited {
            session,
            target: second,
        });
        assert_eq!(state.drag_presentation().unwrap().target, None);
    }

    #[test]
    fn project_reset_invalidates_drag_but_preserves_monotonic_sessions() {
        let wbs = drag_test_wbs();
        let source = drag_id(&wbs, "1.1");
        let mut state = State::default();
        let first = state.start_drag(source, DragMode::Keyboard, &wbs).unwrap();

        state.reset(&wbs);

        assert!(state.drag_presentation().is_none());
        let second = state.start_drag(source, DragMode::Keyboard, &wbs).unwrap();
        assert!(second > first);
        assert!(matches!(
            state.update(Event::CommitMove { session: first }),
            Outcome::Handled
        ));
    }

    #[test]
    fn keyboard_drag_traverses_targets_drops_and_cancels() {
        let wbs = drag_test_wbs();
        let source = drag_id(&wbs, "1.1");
        let target = drag_id(&wbs, "1.2");
        let mut state = State::default();
        let session = state.start_drag(source, DragMode::Keyboard, &wbs).unwrap();

        let down = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::ArrowDown),
                keyboard::Modifiers::empty(),
            )
            .unwrap();
        assert!(matches!(state.update(down), Outcome::Handled));
        assert_eq!(state.drag_presentation().unwrap().target, Some(target));
        let enter = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::Enter),
                keyboard::Modifiers::empty(),
            )
            .unwrap();
        assert!(matches!(
            state.update(enter),
            Outcome::MoveCommitted { session: current, .. } if current == session
        ));
        state.cancel_drag();

        let new_session = state.start_drag(source, DragMode::Keyboard, &wbs).unwrap();
        let escape = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::Escape),
                keyboard::Modifiers::empty(),
            )
            .unwrap();
        assert!(matches!(
            state.update(escape),
            Outcome::MoveCancelled { source: current, .. } if current == source
        ));
        assert!(new_session > session);
    }
}
