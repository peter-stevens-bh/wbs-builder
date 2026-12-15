use crate::model::{AttributeId, AttributeType, HierarchyCode, WorkPackageData};
use crate::ui::components::stdwidget_choice;
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, selectable_input, stdwidget_table,
};
use crate::view::wbs_table::{
    RowMenuAction, TableEditor, TableModel, TableRow, hierarchy_indentation,
};
use crate::view::{ACCENT, ACCENT_HOVER, INK, attribute_input_style, control_style, panel_style};
use iced::widget::{
    Space, button, checkbox, column, container, mouse_area, opaque, row, stack, text, text_input,
};
use iced::{Element, Fill, Point, Size, Theme};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    StartColumnResize(usize),
    OpenRowMenu(HierarchyCode),
    ContextMenu(ContextMenuEvent),
    EditAttribute {
        code: HierarchyCode,
        name: String,
    },
    CellInput {
        code: HierarchyCode,
        name: String,
        value: String,
    },
    ToggleAttribute {
        code: HierarchyCode,
        name: String,
        value: bool,
    },
    ChooseAttribute {
        code: HierarchyCode,
        name: String,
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
    pub(crate) fn new(model: TableModel<'a>) -> Self {
        Self { model }
    }

    pub(crate) fn view(self) -> Element<'static, Event> {
        table(self.model)
    }
}

pub(crate) struct WbsContextMenu {
    position: Point,
    size: Size,
}

impl WbsContextMenu {
    pub(crate) fn new(position: Point, size: Size) -> Self {
        Self { position, size }
    }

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
        .on_right_press(Event::OpenRowMenu(package.hierarchy_code.clone()))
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
    if let AttributeType::Choice { choices } = kind {
        let code = package.hierarchy_code.clone();
        let name = name.to_owned();
        let selected = selected == Some(&code);
        let input = stdwidget_choice::ChoiceView::new(choices, &package.attributes()[&id])
            .view()
            .map(
                move |stdwidget_choice::Event::Selected(value)| Event::ChooseAttribute {
                    code: code.clone(),
                    name: name.clone(),
                    value,
                },
            );
        return mouse_area(
            container(input)
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected)),
        )
        .on_right_press(Event::OpenRowMenu(package.hierarchy_code.clone()))
        .into();
    }
    if *kind == AttributeType::YesNo {
        let code = package.hierarchy_code.clone();
        let name = name.to_owned();
        let selected = selected == Some(&code);
        let input = checkbox(package.attributes()[&id] == "Yes").on_toggle(move |value| {
            Event::ToggleAttribute {
                code: code.clone(),
                name: name.clone(),
                value,
            }
        });
        return mouse_area(
            container(input)
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected)),
        )
        .on_right_press(Event::OpenRowMenu(package.hierarchy_code.clone()))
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
    let code = package.hierarchy_code.clone();
    let field = name.to_owned();
    let mut input = text_input("", &value)
        .on_input(move |value| Event::CellInput {
            code: code.clone(),
            name: field.clone(),
            value,
        })
        .on_submit(Event::SaveAttribute)
        .padding([7, 12])
        .size(14)
        .style(move |theme, status| table_input_style(theme, status, active))
        .width(Fill);
    if active {
        input = input.id("attribute-editor");
    }
    let input = selectable_input(
        input.into(),
        editor.is_none_or(|editor| matches!(editor, TableEditor::Inline { .. })),
        Event::EditAttribute {
            code: package.hierarchy_code.clone(),
            name: name.to_owned(),
        },
    );
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(input)
        .width(Fill)
        .style(move |_| row_style(selected));
    mouse_area(cell)
        .on_right_press(Event::OpenRowMenu(package.hierarchy_code.clone()))
        .into()
}

fn row_style(selected: bool) -> container::Style {
    if selected {
        container::Style::default().background(ACCENT_HOVER)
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
        style.value = INK;
    }
    style
}

fn hierarchy_connector(depth: usize) -> iced::widget::Row<'static, Event> {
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
    use crate::model::WorkBreakdownStructure;
    use crate::model::WorkPackageSeed;
    use tree_struct::NodeBuilder;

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
