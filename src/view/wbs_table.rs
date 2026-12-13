use super::{ACCENT, INK, PANEL, attribute_input_style, workspace_content};
use crate::app::{AttributeEditor, AttributeTarget, Message};
use crate::model::{WorkBreakdownStructure, WorkPackageData};
use iced::widget::{Space, column, container, mouse_area, row, table, text, text_input};
use iced::{Element, Fill, Point};
use tree_struct::Node;

const ATTRIBUTE_COLUMN_WIDTH: f32 = 240.0;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) column_widths: Vec<f32>,
    cursor_position: Option<Point>,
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
    }

    pub(crate) fn add_attribute(&mut self) {
        self.column_widths.push(ATTRIBUTE_COLUMN_WIDTH);
    }

    pub(crate) fn move_cursor(&mut self, position: Point) {
        self.cursor_position = Some(position);
        if let Some((index, start, width)) = self.column_drag {
            self.column_widths[index] = (width + position.x - start).max(80.0);
        }
    }

    pub(crate) fn stop_resize(&mut self) {
        self.column_drag = None;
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
) -> Element<'static, Message> {
    let rows = wbs
        .iter()
        .map(|node| (node.content.clone(), hierarchy_depth(node)))
        .collect::<Vec<_>>();
    let mut columns = vec![
        table::column(
            column_header("Hierarchy Code", column_widths[0], 0),
            |(package, depth): (WorkPackageData, usize)| hierarchy_code_cell(&package, depth),
        )
        .width(column_widths[0]),
    ];
    for (index, name) in wbs.attribute_names().iter().enumerate() {
        let name = name.clone();
        let editor = editor.cloned();
        columns.push(
            table::column(
                column_header(&name, column_widths[index + 1], index + 1),
                move |(package, _): (WorkPackageData, usize)| {
                    attribute_cell(&package, &name, index, editor.as_ref())
                },
            )
            .width(column_widths[index + 1]),
        );
    }
    let table_width = column_widths.iter().sum::<f32>() + (column_widths.len() - 1) as f32;
    let table = table::table(columns, rows)
        .width(table_width)
        .padding(0)
        .separator(1);
    let hint = if editor.is_some() {
        "Enter to save · Esc to cancel"
    } else {
        "Double-click a cell to edit"
    };
    workspace_content(table.into(), import_error, hint, editor.is_none())
}

fn hierarchy_code_cell(package: &WorkPackageData, depth: usize) -> Element<'static, Message> {
    container(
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
    .into()
}

fn attribute_cell(
    package: &WorkPackageData,
    name: &str,
    index: usize,
    editor: Option<&AttributeEditor>,
) -> Element<'static, Message> {
    if let Some(editor) = editor
        && matches!(
            &editor.target,
            AttributeTarget::Existing { code, name: edited }
                if code == &package.hierarchy_code && edited == name
        )
    {
        return text_input("Attribute value", &editor.value)
            .id("attribute-editor")
            .on_input(Message::AttributeInput)
            .on_submit(Message::SaveAttribute)
            .padding([7, 12])
            .size(14)
            .style(attribute_input_style)
            .width(Fill)
            .into();
    }
    let value = &package.attributes()[index];
    let cell = container(text(value.clone()).size(14).color(INK))
        .width(Fill)
        .padding([8, 12])
        .clip(true);
    if editor.is_none() {
        mouse_area(cell)
            .on_double_click(Message::EditAttribute {
                code: package.hierarchy_code.clone(),
                name: name.to_owned(),
            })
            .into()
    } else {
        cell.into()
    }
}

fn column_header(name: &str, width: f32, index: usize) -> Element<'static, Message> {
    let separator = mouse_area(
        container(
            container(Space::new().width(1).height(20))
                .style(|_| container::Style::default().background(ACCENT)),
        )
        .center_x(8),
    )
    .interaction(iced::mouse::Interaction::ResizingHorizontally)
    .on_press(Message::StartColumnResize(index));
    container(
        row![
            container(text(name.to_owned()).size(14).color(ACCENT))
                .padding([0, 16])
                .width(Fill),
            separator,
        ]
        .align_y(iced::Center),
    )
    .width(width)
    .padding([8, 0])
    .style(|_| container::Style::default().background(PANEL))
    .clip(true)
    .into()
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
