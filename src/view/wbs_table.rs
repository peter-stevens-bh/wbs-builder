use crate::app::{AttributeEditor, AttributeTarget};
use crate::model::{
    AttributeDefinitions, AttributeId, AttributeType, HierarchyCode, WorkBreakdownStructure,
    WorkPackageData,
};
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
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::NewParent => "New parent",
            Self::AddChild => "Add child",
        }
    }
}

#[derive(Clone)]
pub(crate) struct TableRow {
    pub(crate) package: WorkPackageData,
    pub(crate) depth: usize,
}

pub(crate) struct TableColumnModel {
    pub(crate) name: String,
    pub(crate) width: f32,
    pub(crate) width_index: usize,
    pub(crate) attribute_id: Option<AttributeId>,
    pub(crate) kind: Option<AttributeType>,
}

#[derive(Clone)]
pub(crate) enum TableEditor {
    Inline {
        code: HierarchyCode,
        name: String,
        value: String,
    },
    Modal,
}

pub(crate) struct TableModel<'a> {
    pub(crate) rows: Vec<TableRow>,
    pub(crate) columns: Vec<TableColumnModel>,
    pub(crate) editor: Option<TableEditor>,
    pub(crate) selected: Option<&'a HierarchyCode>,
}

impl<'a> TableModel<'a> {
    pub(crate) fn new(
        wbs: &WorkBreakdownStructure,
        column_widths: &[f32],
        editor: Option<&AttributeEditor>,
        selected: Option<&'a HierarchyCode>,
    ) -> Self {
        let rows = wbs
            .iter()
            .map(|node| TableRow {
                package: node.content.clone(),
                depth: hierarchy_depth(node),
            })
            .collect();
        let columns = std::iter::once(("Hierarchy Code", None, None, 0))
            .chain(
                wbs.definitions()
                    .as_slice()
                    .iter()
                    .enumerate()
                    .filter(|(_, definition)| definition.visible)
                    .map(|(index, definition)| {
                        (
                            definition.name.as_str(),
                            Some(definition.id),
                            Some(definition.kind.clone()),
                            index + 1,
                        )
                    }),
            )
            .map(|(name, attribute_id, kind, width_index)| TableColumnModel {
                name: name.to_owned(),
                width: column_widths[width_index],
                width_index,
                attribute_id,
                kind,
            })
            .collect();
        Self {
            rows,
            columns,
            editor: editor.map(|editor| match &editor.target {
                AttributeTarget::Existing { code, name } => TableEditor::Inline {
                    code: code.clone(),
                    name: name.clone(),
                    value: editor.value.clone(),
                },
                AttributeTarget::Package { .. } => TableEditor::Modal,
            }),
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

pub(crate) trait WbsTable {
    fn reset(&mut self, wbs: &WorkBreakdownStructure);
    fn apply_definitions(&mut self, old: &AttributeDefinitions, new: &AttributeDefinitions);
    fn move_cursor(&mut self, position: Position);
    fn stop_resize(&mut self);
    fn cursor_position(&self) -> Option<Position>;
    fn start_resize(&mut self, index: usize) -> Result<(), &'static str>;
}

impl WbsTable for State {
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

    fn cursor_position(&self) -> Option<Position> {
        self.cursor_position
    }

    fn start_resize(&mut self, index: usize) -> Result<(), &'static str> {
        let (Some(width), Some(position)) = (self.column_widths.get(index), self.cursor_position)
        else {
            return Err("The column separator is not available.");
        };
        self.column_drag = Some((index, position.x, *width));
        Ok(())
    }
}

pub(crate) fn hierarchy_indentation(depth: usize) -> f32 {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::WorkPackageSeed;

    #[test]
    fn table_model_preserves_rows_columns_and_editing_state() {
        use tree_struct::NodeBuilder;

        let root = HierarchyCode::parse("1.2").unwrap();
        let child = HierarchyCode::parse("1.2.1").unwrap();
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(
                root.clone(),
                vec!["Root".into(), "Root detail".into()],
            ))
            .child(NodeBuilder::new(WorkPackageSeed::new(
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
        assert_eq!(wbs.ordered_values(&model.rows[1].package), ["Child", ""]);
        assert_eq!(model.selected, Some(&child));
        assert!(matches!(
            model.editor,
            Some(TableEditor::Inline { value, .. }) if value == "Draft"
        ));
    }

    #[test]
    fn hierarchy_only_table_model_has_one_column() {
        let root = WorkPackageSeed::new(HierarchyCode::parse("3.4").unwrap(), vec![]);
        let wbs = WorkBreakdownStructure::new(tree_struct::NodeBuilder::new(root).build(), vec![])
            .unwrap();
        let model = TableModel::new(&wbs, &[320.0], None, None);

        assert_eq!(model.columns.len(), 1);
        assert_eq!(model.columns[0].name, "Hierarchy Code");
        assert_eq!(model.rows.len(), 1);
        assert_eq!(model.rows[0].depth, 0);
    }

    #[test]
    fn hierarchy_depth_uses_tree_links_not_code_length() {
        use crate::model::HierarchyCode;
        use tree_struct::NodeBuilder;

        let package = |code: &str| {
            WorkPackageSeed::new(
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
