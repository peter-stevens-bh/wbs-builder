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
use crate::ui::style::{
    Style, TextStyleExt, attribute_input_style, control_style, panel_style,
};
use iced::widget::{
    Space, button, checkbox, column, container, mouse_area, opaque, row, stack, text, text_input,
};
use iced::{Element, Fill, Point, Size, Theme, keyboard};

mod model;

pub(crate) use model::TableModel;
use model::{RowMenuAction, TableEditor, TableRow, hierarchy_depth, hierarchy_indentation};

const ATTRIBUTE_COLUMN_WIDTH: f32 = 240.0;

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
}

/// Defines WBS table event handling, selection, and resize state.
pub(crate) trait WbsTable {
    /// Updates local table state and returns an outcome for workspace coordination.
    fn update(&mut self, event: Event) -> Outcome;
    /// Maps a supported key press to a table event.
    fn key_event(&self, key: &keyboard::Key) -> Option<Event>;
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
    fn open_row_menu(&mut self, code: HierarchyCode) -> Result<(), &'static str>;
}

impl WbsTable for State {
    fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::ContextMenu(ContextMenuEvent::Dismiss) => {
                self.context_menu = None;
                Outcome::Handled
            }
            Event::ContextMenu(ContextMenuEvent::InsertParent) => Outcome::InsertRow(true),
            Event::ContextMenu(ContextMenuEvent::InsertChild) => Outcome::InsertRow(false),
            Event::StartColumnResize(index) => Outcome::StartColumnResize(index),
            Event::OpenRowMenu(id) => Outcome::OpenRowMenu(id),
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

    fn key_event(&self, key: &keyboard::Key) -> Option<Event> {
        if self.context_menu.is_some() && *key == keyboard::Key::Named(keyboard::key::Named::Escape)
        {
            Some(Event::ContextMenu(ContextMenuEvent::Dismiss))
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
        self.context_menu = None;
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

    fn open_row_menu(&mut self, code: HierarchyCode) -> Result<(), &'static str> {
        let position = self
            .cursor_position
            .ok_or("The pointer position is not available.")?;
        self.stop_resize();
        self.selected = Some(code);
        self.context_menu = Some(position);
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    StartColumnResize(usize),
    OpenRowMenu(WorkPackageId),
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
    InsertRow(bool),
    StartColumnResize(usize),
    OpenRowMenu(WorkPackageId),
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

#[derive(Debug, Clone)]
pub(crate) enum ContextMenuEvent {
    Dismiss,
    InsertParent,
    InsertChild,
}

impl From<RowMenuAction> for ContextMenuEvent {
    fn from(action: RowMenuAction) -> Self {
        match action {
            RowMenuAction::NewParent => Self::InsertParent,
            RowMenuAction::AddChild => Self::InsertChild,
        }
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
}

impl WbsContextMenu {
    /// Creates a row context menu at the given position and viewport size.
    pub(crate) fn new(position: Point, size: Size) -> Self {
        Self { position, size }
    }

    /// Builds the row context menu and emits its local events.
    pub(crate) fn view(self) -> Element<'static, ContextMenuEvent> {
        context_menu(self.position, self.size)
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

fn context_menu(position: Point, size: Size) -> Element<'static, ContextMenuEvent> {
    let dismiss = opaque(
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(ContextMenuEvent::Dismiss)
        .on_right_press(ContextMenuEvent::Dismiss),
    );
    let item = |label, message| {
        button(text(label).size(15))
            .width(Fill)
            .padding([10, 12])
            .style(|_, status| control_style(status, false, false))
            .on_press(message)
    };
    let panel = opaque(
        container(column![
            item(
                RowMenuAction::NewParent.label(),
                RowMenuAction::NewParent.into()
            ),
            item(
                RowMenuAction::AddChild.label(),
                RowMenuAction::AddChild.into()
            ),
        ])
        .padding(8)
        .width(180)
        .style(panel_style),
    );
    let x = position.x.clamp(0.0, (size.width - 180.0).max(0.0));
    let y = position.y.clamp(0.0, (size.height - 98.0).max(0.0));
    stack![
        dismiss,
        column![Space::new().height(y), row![Space::new().width(x), panel]]
    ]
    .width(Fill)
    .height(Fill)
    .into()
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
        assert!(state.key_event(&escape).is_none());
        state.context_menu = Some(Position { x: 1.0, y: 2.0 });
        assert!(
            state
                .key_event(&keyboard::Key::Named(keyboard::key::Named::Enter))
                .is_none()
        );
        let event = state.key_event(&escape).unwrap();
        assert!(matches!(state.update(event), Outcome::Handled));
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
