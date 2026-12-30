//! Adapts WBS data and interaction state to the reusable table widget.

use crate::model::{
    AttributeDefinitions, AttributeId, AttributeType, HierarchyCode, WorkBreakdownStructure,
    WorkPackageData, WorkPackageId,
};
use crate::ui::ATTRIBUTE_EDITOR_INPUT_ID;
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, selectable_input, stdwidget_table,
};
use crate::ui::components::{stdwidget_choice, stdwidget_emoticon_picker, stdwidget_hyperlink};
use crate::ui::style::{Style, TextStyleExt, attribute_input_style, control_style, panel_style};
use iced::advanced::Renderer as _;
use iced::advanced::Widget;
use iced::advanced::widget::{self, Operation, Tree, operation, tree};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};
use iced::widget::{
    Space, button, checkbox, column, container, mouse_area, opaque, row, scrollable, stack, text,
    text_input, tooltip,
};
use iced::{
    Element, Event as IcedEvent, Fill, Length, Point, Rectangle, Size, Theme, Vector, keyboard,
};

mod model;

pub(crate) use model::RowMenuAction;
pub(crate) use model::TableModel;
use model::{
    DragRowState, TableEditor, TableRow, adjacent_drag_target, drag_grip_label, hierarchy_depth,
    hierarchy_indentation,
};

const ATTRIBUTE_COLUMN_WIDTH: f32 = 240.0;
const ROW_MENU_WIDTH: f32 = 180.0;
const ROW_MENU_ITEM_HEIGHT: f32 = 36.0;
const ROW_MENU_PADDING: f32 = 8.0;
const KEYBOARD_MENU_POSITION: Position = Position { x: 0.0, y: 0.0 };
const DRAG_GRIP_WIDTH: f32 = 24.0;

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

pub(crate) struct WbsTableView<'a> {
    model: TableModel<'a>,
}

impl<'a> WbsTableView<'a> {
    /// Creates a WBS table view from its derived model.
    pub(crate) fn new(model: TableModel<'a>) -> Self {
        Self { model }
    }

    /// Builds the WBS table and emits table events.
    pub(crate) fn view(self) -> Element<'static, Event> {
        table(self.model)
    }
}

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

fn table(model: TableModel<'_>) -> Element<'static, Event> {
    let hierarchy_selection = model.selected.cloned();
    let drag = model.drag;
    let hierarchy = &model.columns[0];
    let mut columns = vec![TableColumn::new(
        column_header(&hierarchy.name, hierarchy.width),
        hierarchy.width,
        move |row: TableRow| {
            hierarchy_code_cell(
                &row.package,
                row.depth,
                hierarchy_selection.as_ref(),
                row.movable,
                row.drag,
                drag,
            )
        },
    )];
    for column in model.columns.iter().skip(1) {
        let name = column.name.clone();
        let id = column.attribute_id.expect("attribute columns have an ID");
        let kind = column
            .kind
            .as_ref()
            .expect("attribute columns have a type")
            .clone();
        let editor = model.editor.clone();
        let selected = model.selected.cloned();
        columns.push(TableColumn::new(
            column_header(&name, column.width),
            column.width,
            move |row: TableRow| {
                attribute_cell(
                    &row.package,
                    &name,
                    id,
                    &kind,
                    editor.as_ref(),
                    selected.as_ref(),
                    row.drag,
                )
            },
        ));
    }
    let width_indices: Vec<_> = model
        .columns
        .iter()
        .map(|column| column.width_index)
        .collect();
    stdwidget_table(
        columns,
        model.rows,
        TableOptions::new(
            drag.is_none()
                && model
                    .editor
                    .is_none_or(|editor| matches!(editor, TableEditor::Inline { .. })),
            move |index| Event::StartColumnResize(width_indices[index]),
        ),
    )
}

fn hierarchy_code_cell(
    package: &WorkPackageData,
    depth: usize,
    selected: Option<&HierarchyCode>,
    movable: bool,
    drag: DragRowState,
    active_drag: Option<DragPresentation>,
) -> Element<'static, Event> {
    let selected = selected == Some(&package.hierarchy_code);
    let mut content = row![]
        .align_y(iced::Center)
        .spacing(8)
        .push(Space::new().width(hierarchy_indentation(depth)));
    content = content.push(hierarchy_connector(depth));
    if movable {
        content = content.push(hierarchy_grip(package.id(), active_drag.is_some()));
    } else {
        content = content.push(Space::new().width(DRAG_GRIP_WIDTH));
    }
    content = content.push(
        text(package.hierarchy_code.to_string())
            .size(14)
            .color_accent(),
    );
    if let Some(feedback) = drag.feedback() {
        content = content.push(text(feedback).size(12).color_muted());
    }
    let cell = container(content)
        .width(Fill)
        .clip(true)
        .padding([8, 12])
        .style(move |_| row_style(selected, drag));
    let package_id = package.id();
    let mut target = mouse_area(cell)
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: None,
            focus_after: true,
        })
        .on_right_press(Event::OpenRowMenu(package_id));
    if let Some(active) = active_drag {
        let id = package.id();
        target = target
            .on_enter(Event::MoveTargetEntered {
                session: active.session,
                target: id,
            })
            .on_exit(Event::MoveTargetExited {
                session: active.session,
                target: id,
            })
            .on_release(Event::CommitMove {
                session: active.session,
            });
    }
    target.into()
}

pub(crate) fn drag_grip_id(package_id: WorkPackageId) -> String {
    format!("wbs-drag-grip-{package_id}")
}

fn hierarchy_grip(package_id: WorkPackageId, drag_active: bool) -> Element<'static, Event> {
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

pub(crate) fn attribute_cell_scope_id(package_id: WorkPackageId, id: AttributeId) -> String {
    format!("attribute-cell-{package_id}-{id}")
}

pub(crate) fn hyperlink_control_id(package_id: WorkPackageId, id: AttributeId) -> String {
    format!("hyperlink-cell-{package_id}-{id}")
}

fn hyperlink_control<Renderer: iced::advanced::text::Renderer + 'static>(
    content: Element<'static, Event, Theme, Renderer>,
    package_id: WorkPackageId,
    attribute_id: AttributeId,
) -> Element<'static, Event, Theme, Renderer> {
    let edit = Event::EditAttribute {
        package_id,
        attribute_id,
    };
    crate::ui::components::stdwidget_dialog::focusable_control_with_id(
        mouse_area(content)
            .on_press(edit.clone())
            .on_right_press(Event::OpenRowMenu(package_id))
            .into(),
        edit,
        Some(hyperlink_control_id(package_id, attribute_id).into()),
    )
}

fn attribute_cell(
    package: &WorkPackageData,
    name: &str,
    id: AttributeId,
    kind: &AttributeType,
    editor: Option<&TableEditor>,
    selected: Option<&HierarchyCode>,
    drag: DragRowState,
) -> Element<'static, Event> {
    if let AttributeType::Emoticon { options } = kind {
        let package_id = package.id();
        let selected = selected == Some(&package.hierarchy_code);
        let input = stdwidget_emoticon_picker::grid(options, &package.attributes()[&id]).map(
            move |event| match event {
                stdwidget_emoticon_picker::Event::Opened => Event::SelectRow {
                    package_id,
                    clicked_attribute_id: Some(id),
                    focus_after: false,
                },
                stdwidget_emoticon_picker::Event::Selected(value) => Event::ChooseAttribute {
                    package_id,
                    attribute_id: id,
                    value,
                },
            },
        );
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package_id))
        .into();
    }
    if matches!(kind, AttributeType::Date { .. } | AttributeType::Hyperlink) {
        let selected = selected == Some(&package.hierarchy_code);
        let value = crate::ui::number_locale::display(kind, &package.attributes()[&id])
            .unwrap_or_else(|error| format!("{kind} display error: {error}"));
        if matches!(kind, AttributeType::Hyperlink) {
            let package_id = package.id();
            let description = container(text(value).size(14)).padding([8, 12]).width(Fill);
            let content = row![
                hyperlink_control(description.into(), package_id, id),
                stdwidget_hyperlink::open_button(
                    Event::OpenHyperlink {
                        package_id,
                        attribute_id: id,
                    },
                    package_id,
                    id
                ),
            ]
            .align_y(iced::Alignment::Center);
            return mouse_area(
                container(content)
                    .id(attribute_cell_scope_id(package_id, id))
                    .width(Fill)
                    .style(move |_| row_style(selected, drag)),
            )
            .on_right_press(Event::OpenRowMenu(package_id))
            .into();
        }
        let cell = container(text(value).size(14))
            .id(attribute_cell_scope_id(package.id(), id))
            .padding([8, 12])
            .width(Fill)
            .style(move |_| row_style(selected, drag));
        let area = mouse_area(cell)
            .on_press(Event::SelectRow {
                package_id: package.id(),
                clicked_attribute_id: Some(id),
                focus_after: true,
            })
            .on_right_press(Event::OpenRowMenu(package.id()));
        return area.into();
    }
    if let AttributeType::Choice { choices } = kind {
        let code = package.hierarchy_code.clone();
        let package_id = package.id();
        let selected = selected == Some(&code);
        let input = stdwidget_choice::ChoiceView::new(choices, &package.attributes()[&id])
            .view_with_open()
            .map(move |event| match event {
                stdwidget_choice::Event::Opened => Event::SelectRow {
                    package_id,
                    clicked_attribute_id: Some(id),
                    focus_after: false,
                },
                stdwidget_choice::Event::Selected(value) => Event::ChooseAttribute {
                    package_id,
                    attribute_id: id,
                    value,
                },
            });
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into();
    }
    if *kind == AttributeType::YesNo {
        let code = package.hierarchy_code.clone();
        let package_id = package.id();
        let selected = selected == Some(&code);
        let input = checkbox(package.attributes()[&id] == "Yes").on_toggle(move |value| {
            Event::ToggleAttribute {
                package_id,
                attribute_id: id,
                value,
            }
        });
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into();
    }
    let active = editor.is_some_and(|editor| {
        matches!(
            editor,
            TableEditor::Inline { code, name: edited, .. }
                if code == &package.hierarchy_code && edited == name
        )
    });
    let value = match editor {
        Some(TableEditor::Inline { value, .. }) if active => value.clone(),
        _ => match crate::ui::number_locale::display(kind, &package.attributes()[&id]) {
            Ok(value) => value,
            Err(error) => format!("Number display error: {error}"),
        },
    };
    let package_id = package.id();
    let mut input = text_input("", &value)
        .on_input(move |value| Event::CellInput {
            package_id,
            attribute_id: id,
            value,
        })
        .on_submit(Event::SaveAttribute)
        .padding([7, 12])
        .size(14)
        .style(move |theme, status| table_input_style(theme, status, active))
        .width(Fill);
    if active {
        input = input.id(ATTRIBUTE_EDITOR_INPUT_ID);
    }
    let input = selectable_input(
        input.into(),
        editor.is_none_or(|editor| matches!(editor, TableEditor::Inline { .. })),
        Event::EditAttribute {
            package_id,
            attribute_id: id,
        },
    );
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(input)
        .id(attribute_cell_scope_id(package_id, id))
        .width(Fill)
        .style(move |_| row_style(selected, drag));
    mouse_area(cell)
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into()
}

fn row_style(selected: bool, drag: DragRowState) -> container::Style {
    let mut style = container::Style::default();
    match drag {
        DragRowState::None if selected => {
            style.background = Some(Style::ACCENT_HOVER.into());
        }
        DragRowState::Source => {
            style.background = Some(Style::ACCENT_HOVER.into());
            style.border = iced::Border {
                color: Style::ACCENT_FOCUS,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::SourceInvalidTarget => {
            style.background = Some(Style::PANEL.into());
            style.border = iced::Border {
                color: Style::ERROR,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::ValidTarget => {
            style.background = Some(Style::ACCENT_HOVER.into());
            style.border = iced::Border {
                color: Style::ACCENT_FOCUS,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::InvalidTarget => {
            style.background = Some(Style::PANEL.into());
            style.border = iced::Border {
                color: Style::ERROR,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::None => {}
    }
    style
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

fn table_input_style(theme: &Theme, status: text_input::Status, active: bool) -> text_input::Style {
    let mut style = attribute_input_style(theme, status);
    if !active {
        style.background = iced::Color::TRANSPARENT.into();
        style.border.width = 0.0;
        style.value = Style::INK;
    }
    style
}

fn hierarchy_connector(depth: usize) -> iced::widget::Row<'static, Event> {
    let line = |width, height| {
        container(Space::new().width(width).height(height))
            .style(|_| container::Style::default().background(Style::ACCENT))
    };
    let mut connector = row![].height(17);
    for _ in 0..depth.saturating_sub(1) {
        connector = connector.push(container(line(1, 17)).center_x(16));
    }
    if depth > 0 {
        connector = connector.push(column![line(1, 8), line(12, 1), Space::new().height(8)]);
    }
    connector
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::WorkBreakdownStructure;
    use crate::model::WorkPackageSeed;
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
