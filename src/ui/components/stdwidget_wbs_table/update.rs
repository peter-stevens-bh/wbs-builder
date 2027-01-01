//! Handles table interactions, keyboard navigation, and resize coordination.

use super::model::{adjacent_drag_target, hierarchy_depth, hierarchy_indentation};
use super::{
    ATTRIBUTE_COLUMN_WIDTH, ContextMenuEvent, DragCancellation, Event, KEYBOARD_MENU_POSITION,
    Outcome, Position, State, WbsTable,
};
use crate::model::{AttributeDefinitions, HierarchyCode, WorkBreakdownStructure};
use iced::keyboard;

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

pub(super) fn row_menu_key_event(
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
