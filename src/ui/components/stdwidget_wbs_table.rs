use crate::app::Message;
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, stdwidget_table,
};
use crate::view::wbs_table::{TableModel, TableRow, attribute_cell, hierarchy_code_cell};
use iced::Element;

pub(crate) fn table(model: TableModel<'_>) -> Element<'static, Message> {
    let hierarchy_selection = model.selected.cloned();
    let hierarchy = &model.columns[0];
    let mut columns = vec![TableColumn::new(
        column_header(&hierarchy.name, hierarchy.width),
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
            column_header(&name, column.width),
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
    stdwidget_table(
        columns,
        model.rows,
        TableOptions::new(model.editor.is_none(), Message::StartColumnResize),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{HierarchyCode, WorkBreakdownStructure, WorkPackageData};
    use tree_struct::NodeBuilder;

    #[test]
    fn adapter_builds_cells_for_hierarchy_and_attributes() {
        let package = |code: &str, name: &str| {
            WorkPackageData::new(HierarchyCode::parse(code).unwrap(), vec![name.into()])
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
        let root = WorkPackageData::new(HierarchyCode::parse("1").unwrap(), vec![]);
        let wbs = WorkBreakdownStructure::new(NodeBuilder::new(root).build(), vec![]).unwrap();
        let model = TableModel::new(&wbs, &[320.0], None, None);
        let table = table(model);

        assert_eq!(table.as_widget().children()[0].children.len(), 2);
    }
}
