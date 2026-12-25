//! Adapts WBS data and interaction state to the reusable table widget.

use crate::model::{
    AttributeDefinitions, AttributeId, AttributeType, HierarchyCode, WorkBreakdownStructure,
    WorkPackageData, WorkPackageId,
};
use crate::ui::ATTRIBUTE_EDITOR_INPUT_ID;
use crate::ui::components::stdwidget_choice;
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, selectable_input, stdwidget_table,
};
use crate::ui::style::{Style, TextStyleExt, attribute_input_style, control_style, panel_style};
use iced::advanced::Widget;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};
use iced::widget::{
    Space, button, checkbox, column, container, mouse_area, opaque, row, stack, text, text_input,
};
use iced::{
    Element, Event as IcedEvent, Fill, Length, Point, Rectangle, Size, Theme, Vector, keyboard,
};

mod model;

pub(crate) use model::RowMenuAction;
pub(crate) use model::TableModel;
use model::{TableEditor, TableRow, hierarchy_depth, hierarchy_indentation};

const ATTRIBUTE_COLUMN_WIDTH: f32 = 240.0;
const ROW_MENU_WIDTH: f32 = 180.0;
const ROW_MENU_ITEM_HEIGHT: f32 = 36.0;
const ROW_MENU_PADDING: f32 = 8.0;
const ROW_MENU_HEIGHT: f32 =
    RowMenuAction::ALL.len() as f32 * ROW_MENU_ITEM_HEIGHT + ROW_MENU_PADDING * 2.0;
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
            Event::ContextMenu(ContextMenuEvent::Dismiss) => {
                self.close_row_menu();
                Outcome::Handled
            }
            Event::ContextMenu(ContextMenuEvent::Previous) => {
                self.navigate_row_menu(true);
                Outcome::Handled
            }
            Event::ContextMenu(ContextMenuEvent::Next) => {
                self.navigate_row_menu(false);
                Outcome::Handled
            }
            Event::ContextMenu(ContextMenuEvent::Activate(action)) => {
                if action.enabled(self.context_menu_root) {
                    self.context_menu_action = Some(action);
                    Outcome::InsertRow(action)
                } else {
                    Outcome::Handled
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
        }
    }

    fn key_event(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        use keyboard::key::Named;
        let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo();
        if self.context_menu.is_some() {
            return row_menu_key_event(key, modifiers, self.context_menu_action)
                .map(Event::ContextMenu);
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
        self.open_row_menu_at(code, root, position);
        Ok(())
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
        );
        Ok(())
    }

    fn close_row_menu(&mut self) {
        self.context_menu = None;
        self.context_menu_root = false;
        self.context_menu_action = None;
    }
}

impl State {
    pub(crate) fn row_menu_target_is_root(&self) -> bool {
        self.context_menu_root
    }

    pub(crate) fn row_menu_action(&self) -> Option<RowMenuAction> {
        self.context_menu_action
    }

    fn open_row_menu_at(&mut self, code: HierarchyCode, root: bool, position: Position) {
        self.stop_resize();
        self.selected = Some(code);
        self.context_menu = Some(position);
        self.context_menu_root = root;
        self.context_menu_action = RowMenuAction::first_enabled(root);
    }

    fn navigate_row_menu(&mut self, reverse: bool) {
        self.context_menu_action = match self.context_menu_action {
            Some(action) => Some(action.adjacent(self.context_menu_root, reverse)),
            None => RowMenuAction::first_enabled(self.context_menu_root),
        };
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    StartColumnResize(usize),
    OpenRowMenu(WorkPackageId),
    OpenSelectedRowMenu,
    ContextMenu(ContextMenuEvent),
    EditAttribute {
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
}

pub(crate) enum Outcome {
    Handled,
    InsertRow(RowMenuAction),
    StartColumnResize(usize),
    OpenRowMenu(WorkPackageId),
    OpenSelectedRowMenu,
    EditAttribute {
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextMenuEvent {
    Dismiss,
    Previous,
    Next,
    Activate(RowMenuAction),
}

fn row_menu_key_event(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
    active: Option<RowMenuAction>,
) -> Option<ContextMenuEvent> {
    use keyboard::key::Named;
    let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo() && !modifiers.shift();
    match key.as_ref() {
        keyboard::Key::Named(Named::Escape | Named::Tab) => Some(ContextMenuEvent::Dismiss),
        keyboard::Key::Named(Named::ArrowUp) if plain => Some(ContextMenuEvent::Previous),
        keyboard::Key::Named(Named::ArrowDown) if plain => Some(ContextMenuEvent::Next),
        keyboard::Key::Named(Named::Enter | Named::Space) if plain => {
            active.map(ContextMenuEvent::Activate)
        }
        keyboard::Key::Character(value) if plain && value == " " => {
            active.map(ContextMenuEvent::Activate)
        }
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
    action: Option<RowMenuAction>,
}

impl WbsContextMenu {
    /// Creates a row context menu at the given position and viewport size.
    pub(crate) fn new(
        position: Point,
        size: Size,
        root: bool,
        action: Option<RowMenuAction>,
    ) -> Self {
        Self {
            position,
            size,
            root,
            action,
        }
    }

    /// Builds the row context menu and emits its local events.
    pub(crate) fn view(self) -> Element<'static, ContextMenuEvent> {
        context_menu(self.position, self.size, self.root, self.action)
    }
}

fn table(model: TableModel<'_>) -> Element<'static, Event> {
    let hierarchy_selection = model.selected.cloned();
    let hierarchy = &model.columns[0];
    let mut columns = vec![TableColumn::new(
        column_header(&hierarchy.name, hierarchy.width),
        hierarchy.width,
        move |row: TableRow| {
            hierarchy_code_cell(&row.package, row.depth, hierarchy_selection.as_ref())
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
            model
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
) -> Element<'static, Event> {
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(
        row![
            Space::new().width(hierarchy_indentation(depth)),
            hierarchy_connector(depth),
            text(package.hierarchy_code.to_string())
                .size(14)
                .color_accent(),
        ]
        .align_y(iced::Center)
        .spacing(8),
    )
    .width(Fill)
    .clip(true)
    .padding([8, 12])
    .style(move |_| row_style(selected));
    mouse_area(cell)
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into()
}

pub(crate) fn attribute_cell_scope_id(package_id: WorkPackageId, id: AttributeId) -> String {
    format!("attribute-cell-{package_id}-{id}")
}

fn attribute_cell(
    package: &WorkPackageData,
    name: &str,
    id: AttributeId,
    kind: &AttributeType,
    editor: Option<&TableEditor>,
    selected: Option<&HierarchyCode>,
) -> Element<'static, Event> {
    if matches!(kind, AttributeType::Date { .. }) {
        let selected = selected == Some(&package.hierarchy_code);
        let value = crate::ui::number_locale::display(kind, &package.attributes()[&id])
            .unwrap_or_else(|error| format!("Date display error: {error}"));
        let cell = container(text(value).size(14))
            .id(attribute_cell_scope_id(package.id(), id))
            .padding([8, 12])
            .width(Fill)
            .style(move |_| row_style(selected));
        return mouse_area(cell)
            .on_press(Event::EditAttribute {
                package_id: package.id(),
                attribute_id: id,
            })
            .on_right_press(Event::OpenRowMenu(package.id()))
            .into();
    }
    if let AttributeType::Choice { choices } = kind {
        let code = package.hierarchy_code.clone();
        let package_id = package.id();
        let selected = selected == Some(&code);
        let input = stdwidget_choice::ChoiceView::new(choices, &package.attributes()[&id])
            .view()
            .map(
                move |stdwidget_choice::Event::Selected(value)| Event::ChooseAttribute {
                    package_id,
                    attribute_id: id,
                    value,
                },
            );
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected)),
        )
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
                .style(move |_| row_style(selected)),
        )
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
        .style(move |_| row_style(selected));
    mouse_area(cell)
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into()
}

fn row_style(selected: bool) -> container::Style {
    if selected {
        container::Style::default().background(Style::ACCENT_HOVER)
    } else {
        container::Style::default()
    }
}

fn context_menu(
    position: Point,
    size: Size,
    root: bool,
    active: Option<RowMenuAction>,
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
    let item = |action: RowMenuAction| {
        let enabled = action.enabled(root);
        let focused = enabled && active == Some(action);
        let item = button(text(action.label()).size(15))
            .width(Fill)
            .height(ROW_MENU_ITEM_HEIGHT)
            .padding([10, 12])
            .style(move |_, status| control_style(status, focused, false));
        if enabled {
            item.on_press(ContextMenuEvent::Activate(action))
        } else {
            item
        }
    };
    let mut items = column![];
    for action in RowMenuAction::ALL {
        items = items.push(item(action));
    }
    let panel = opaque(
        container(items)
            .padding(ROW_MENU_PADDING)
            .width(ROW_MENU_WIDTH)
            .style(panel_style),
    );
    let x = position
        .x
        .clamp(0.0, (size.width - ROW_MENU_WIDTH).max(0.0));
    let y = position
        .y
        .clamp(0.0, (size.height - ROW_MENU_HEIGHT).max(0.0));
    let content = stack![
        dismiss,
        column![Space::new().height(y), row![Space::new().width(x), panel]]
    ]
    .width(Fill)
    .height(Fill)
    .into();
    Element::new(RowMenuKeyboard { content, active })
}

struct RowMenuKeyboard {
    content: Element<'static, ContextMenuEvent>,
    active: Option<RowMenuAction>,
}

impl Widget<ContextMenuEvent, Theme, iced::Renderer> for RowMenuKeyboard {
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
        event: &IcedEvent,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, ContextMenuEvent>,
        viewport: &Rectangle,
    ) {
        if let IcedEvent::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            && let Some(event) = row_menu_key_event(key, *modifiers, self.active)
            && !matches!(
                key.as_ref(),
                keyboard::Key::Named(keyboard::key::Named::Escape)
            )
        {
            shell.publish(event);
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
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, ContextMenuEvent, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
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
        assert!(matches!(state.update(event), Outcome::Handled));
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
        assert_eq!(state.row_menu_action(), Some(RowMenuAction::AddChild));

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
            Outcome::InsertRow(RowMenuAction::NewParent)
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
        assert!(matches!(state.update(dismiss), Outcome::Handled));
        assert!(state.context_menu.is_none());
        assert_eq!(state.selected, Some(HierarchyCode::parse("1.1").unwrap()));

        state.open_selected_row_menu(false).unwrap();
        let escape = state
            .key_event(
                &keyboard::Key::Named(keyboard::key::Named::Escape),
                keyboard::Modifiers::empty(),
            )
            .unwrap();
        assert!(matches!(state.update(escape), Outcome::Handled));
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
}
