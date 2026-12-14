use super::{
    ACCENT, ACCENT_HOVER, INK, attribute_input_style, control_style, panel_style, workspace_content,
};
use crate::app::{AttributeEditor, AttributeTarget, Message};
use crate::model::{HierarchyCode, WorkBreakdownStructure, WorkPackageData};
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header as component_column_header, stdwidget_table,
};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, renderer};
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, row, stack, text, text_input,
};
use iced::{Element, Event, Fill, Length, Point, Rectangle, Size, Theme};
use tree_struct::Node;

const ATTRIBUTE_COLUMN_WIDTH: f32 = 240.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Position {
    pub(crate) x: f32,
    pub(crate) y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowMenuAction {
    NewParent,
    AddChild,
}

impl RowMenuAction {
    fn label(self) -> &'static str {
        match self {
            Self::NewParent => "New parent",
            Self::AddChild => "Add child",
        }
    }
}

#[derive(Clone)]
struct TableRow {
    package: WorkPackageData,
    depth: usize,
}

struct TableColumnModel {
    name: String,
    width: f32,
}

struct TableModel<'a> {
    rows: Vec<TableRow>,
    columns: Vec<TableColumnModel>,
    editor: Option<&'a AttributeEditor>,
    selected: Option<&'a HierarchyCode>,
}

impl<'a> TableModel<'a> {
    fn new(
        wbs: &WorkBreakdownStructure,
        column_widths: &[f32],
        editor: Option<&'a AttributeEditor>,
        selected: Option<&'a HierarchyCode>,
    ) -> Self {
        let rows = wbs
            .iter()
            .map(|node| TableRow {
                package: node.content.clone(),
                depth: hierarchy_depth(node),
            })
            .collect();
        let columns = std::iter::once("Hierarchy Code")
            .chain(wbs.attribute_names().iter().map(String::as_str))
            .enumerate()
            .map(|(index, name)| TableColumnModel {
                name: name.to_owned(),
                width: column_widths[index],
            })
            .collect();
        Self {
            rows,
            columns,
            editor,
            selected,
        }
    }
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) column_widths: Vec<f32>,
    pub(crate) selected: Option<HierarchyCode>,
    pub(crate) context_menu: Option<Position>,
    cursor_position: Option<Position>,
    column_drag: Option<(usize, f32, f32)>,
}

impl State {
    pub(crate) fn reset(&mut self, wbs: &WorkBreakdownStructure) {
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

    pub(crate) fn add_attribute(&mut self) {
        self.column_widths.push(ATTRIBUTE_COLUMN_WIDTH);
    }

    pub(crate) fn move_cursor(&mut self, x: f32, y: f32) {
        let position = Position { x, y };
        self.cursor_position = Some(position);
        if let Some((index, start, width)) = self.column_drag {
            self.column_widths[index] = (width + position.x - start).max(80.0);
        }
    }

    pub(crate) fn stop_resize(&mut self) {
        self.column_drag = None;
    }

    pub(crate) fn cursor_position(&self) -> Option<Position> {
        self.cursor_position
    }

    pub(crate) fn start_resize(&mut self, index: usize) -> Result<(), &'static str> {
        let (Some(width), Some(position)) = (self.column_widths.get(index), self.cursor_position)
        else {
            return Err("The column separator is not available.");
        };
        self.column_drag = Some((index, position.x, *width));
        Ok(())
    }
}

fn hierarchy_indentation(depth: usize) -> f32 {
    (depth as f32 * 24.0).min(480.0)
}

fn hierarchy_depth(node: &Node<WorkPackageData>) -> usize {
    let mut depth = 0;
    let mut parent = node.parent();
    while let Some(node) = parent {
        depth += 1;
        parent = node.parent();
    }
    depth
}

pub(super) fn content(
    wbs: &WorkBreakdownStructure,
    import_error: Option<String>,
    column_widths: &[f32],
    editor: Option<&AttributeEditor>,
    selected: Option<&HierarchyCode>,
) -> Element<'static, Message> {
    let model = TableModel::new(wbs, column_widths, editor, selected);
    let hierarchy_selection = model.selected.cloned();
    let hierarchy = &model.columns[0];
    let mut columns = vec![TableColumn::new(
        component_column_header(&hierarchy.name, hierarchy.width),
        hierarchy.width,
        move |row: TableRow| {
            hierarchy_code_cell(&row.package, row.depth, hierarchy_selection.as_ref())
        },
    )];
    for (index, column) in model.columns.iter().skip(1).enumerate() {
        let name = column.name.clone();
        let editor = model.editor.cloned();
        let selected = model.selected.cloned();
        columns.push(TableColumn::new(
            component_column_header(&name, column.width),
            column.width,
            move |row: TableRow| {
                attribute_cell(
                    &row.package,
                    &name,
                    index,
                    editor.as_ref(),
                    selected.as_ref(),
                )
            },
        ));
    }
    let table = stdwidget_table(
        columns,
        model.rows,
        TableOptions::new(editor.is_none(), Message::StartColumnResize),
    );
    let hint = if editor.is_some() {
        "Enter to save · Esc to cancel"
    } else {
        "Click a cell to edit"
    };
    workspace_content(table, import_error, hint, editor.is_none())
}

fn hierarchy_code_cell(
    package: &WorkPackageData,
    depth: usize,
    selected: Option<&HierarchyCode>,
) -> Element<'static, Message> {
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(
        row![
            Space::new().width(hierarchy_indentation(depth)),
            hierarchy_connector(depth),
            text(package.hierarchy_code.to_string())
                .size(14)
                .color(ACCENT),
        ]
        .align_y(iced::Center)
        .spacing(8),
    )
    .width(Fill)
    .clip(true)
    .padding([8, 12])
    .style(move |_| row_style(selected));
    mouse_area(cell)
        .on_right_press(Message::OpenRowMenu(package.hierarchy_code.clone()))
        .into()
}

fn attribute_cell(
    package: &WorkPackageData,
    name: &str,
    index: usize,
    editor: Option<&AttributeEditor>,
    selected: Option<&HierarchyCode>,
) -> Element<'static, Message> {
    let active = editor.is_some_and(|editor| {
        matches!(
            &editor.target,
            AttributeTarget::Existing { code, name: edited }
                if code == &package.hierarchy_code && edited == name
        )
    });
    let value = editor
        .filter(|_| active)
        .map_or(&package.attributes()[index], |editor| &editor.value);
    let code = package.hierarchy_code.clone();
    let field = name.to_owned();
    let mut input = text_input("", value)
        .on_input(move |value| Message::CellInput {
            code: code.clone(),
            name: field.clone(),
            value,
        })
        .on_submit(Message::SaveAttribute)
        .padding([7, 12])
        .size(14)
        .style(move |theme, status| table_input_style(theme, status, active))
        .width(Fill);
    if active {
        input = input.id("attribute-editor");
    }
    let input = Element::new(CellInput {
        content: input.into(),
        focusable: editor
            .is_none_or(|editor| matches!(editor.target, AttributeTarget::Existing { .. })),
        on_press: Message::EditAttribute {
            code: package.hierarchy_code.clone(),
            name: name.to_owned(),
        },
    });
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(input)
        .width(Fill)
        .style(move |_| row_style(selected));
    mouse_area(cell)
        .on_right_press(Message::OpenRowMenu(package.hierarchy_code.clone()))
        .into()
}

fn row_style(selected: bool) -> container::Style {
    if selected {
        container::Style::default().background(ACCENT_HOVER)
    } else {
        container::Style::default()
    }
}

pub(super) fn context_menu(position: Point, size: Size) -> Element<'static, Message> {
    let dismiss = opaque(
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(Message::DismissRowMenu)
        .on_right_press(Message::DismissRowMenu),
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
        style.value = INK;
    }
    style
}

struct CellInput {
    content: Element<'static, Message>,
    focusable: bool,
    on_press: Message,
}

impl Widget<Message, Theme, iced::Renderer> for CellInput {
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
        if self.focusable {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) && cursor
            .position()
            .is_some_and(|point| viewport.contains(point) && layout.bounds().contains(point))
        {
            shell.publish(self.on_press.clone());
        }
        let translated = translated_mouse_move(event, cursor);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            translated.as_ref().unwrap_or(event),
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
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
}

fn translated_mouse_move(event: &Event, cursor: mouse::Cursor) -> Option<Event> {
    // Scrollable translates the cursor but not CursorMoved's position.
    match (event, cursor.position()) {
        (Event::Mouse(mouse::Event::CursorMoved { .. }), Some(position)) => {
            Some(Event::Mouse(mouse::Event::CursorMoved { position }))
        }
        _ => None,
    }
}

fn hierarchy_connector(depth: usize) -> iced::widget::Row<'static, Message> {
    let line = |width, height| {
        container(Space::new().width(width).height(height))
            .style(|_| container::Style::default().background(ACCENT))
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

    #[test]
    fn table_model_preserves_rows_columns_and_editing_state() {
        use tree_struct::NodeBuilder;

        let root = HierarchyCode::parse("1.2").unwrap();
        let child = HierarchyCode::parse("1.2.1").unwrap();
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageData::new(
                root.clone(),
                vec!["Root".into(), "Root detail".into()],
            ))
            .child(NodeBuilder::new(WorkPackageData::new(
                child.clone(),
                vec!["Child".into(), String::new()],
            )))
            .build(),
            vec!["Name".into(), "Details".into()],
        )
        .unwrap();
        let editor = AttributeEditor {
            target: AttributeTarget::Existing {
                code: child.clone(),
                name: "Name".into(),
            },
            value: "Draft".into(),
        };
        let model = TableModel::new(&wbs, &[320.0, 200.0, 240.0], Some(&editor), Some(&child));

        assert_eq!(
            model
                .columns
                .iter()
                .map(|column| (column.name.as_str(), column.width))
                .collect::<Vec<_>>(),
            [
                ("Hierarchy Code", 320.0),
                ("Name", 200.0),
                ("Details", 240.0)
            ]
        );
        assert_eq!(
            model
                .rows
                .iter()
                .map(|row| (&row.package.hierarchy_code, row.depth))
                .collect::<Vec<_>>(),
            [(&root, 0), (&child, 1)]
        );
        assert_eq!(model.rows[1].package.attributes(), ["Child", ""]);
        assert_eq!(model.selected, Some(&child));
        assert_eq!(model.editor.unwrap().value, "Draft");
    }

    #[test]
    fn hierarchy_only_table_model_has_one_column() {
        let root = WorkPackageData::new(HierarchyCode::parse("3.4").unwrap(), vec![]);
        let wbs = WorkBreakdownStructure::new(tree_struct::NodeBuilder::new(root).build(), vec![])
            .unwrap();
        let model = TableModel::new(&wbs, &[320.0], None, None);

        assert_eq!(model.columns.len(), 1);
        assert_eq!(model.columns[0].name, "Hierarchy Code");
        assert_eq!(model.rows.len(), 1);
        assert_eq!(model.rows[0].depth, 0);
    }

    #[test]
    fn mouse_motion_uses_scrolled_content_coordinates() {
        let event = Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(410.0, 192.0),
        });
        let cursor = mouse::Cursor::Available(Point::new(630.0, 192.0));
        assert!(matches!(
            translated_mouse_move(&event, cursor),
            Some(Event::Mouse(mouse::Event::CursorMoved { position }))
                if position == Point::new(630.0, 192.0)
        ));
        assert!(translated_mouse_move(&event, mouse::Cursor::Unavailable).is_none());
    }

    #[test]
    fn hierarchy_connectors_draw_one_segment_per_level() {
        for (depth, segments) in [(0, 0), (1, 1), (3, 3)] {
            let connector: Element<'_, Message> = hierarchy_connector(depth).into();
            assert_eq!(connector.as_widget().children().len(), segments);
        }
    }

    #[test]
    fn hierarchy_depth_uses_tree_links_not_code_length() {
        use crate::model::HierarchyCode;
        use tree_struct::NodeBuilder;

        let package = |code: &str| {
            WorkPackageData::new(
                HierarchyCode::parse(code).unwrap(),
                vec![code.to_owned(), String::new()],
            )
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1.2"))
                .child(NodeBuilder::new(package("9")).child(NodeBuilder::new(package("3.4.5.6"))))
                .child(NodeBuilder::new(package("2")))
                .build(),
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();
        assert_eq!(
            wbs.iter().map(hierarchy_depth).collect::<Vec<_>>(),
            [0, 1, 2, 1]
        );
    }
}
