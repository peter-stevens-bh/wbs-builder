//! Builds the table's row and column models from WBS and editor state.

use crate::model::{
    AttributeId, AttributeType, HierarchyCode, WorkBreakdownStructure, WorkPackageData,
};
use crate::ui::components::stdwidget_value_editor::{AttributeEditor, AttributeTarget};
use tree_struct::Node;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowMenuAction {
    AddSiblingBefore,
    AddSiblingAfter,
    NewParent,
    AddChild,
}

impl RowMenuAction {
    pub(crate) const ALL: [Self; 4] = [
        Self::AddSiblingBefore,
        Self::AddSiblingAfter,
        Self::NewParent,
        Self::AddChild,
    ];

    /// Returns the displayed label for a row-menu action.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::AddSiblingBefore => "Add sibling before",
            Self::AddSiblingAfter => "Add sibling after",
            Self::NewParent => "New parent",
            Self::AddChild => "Add child",
        }
    }

    /// Reports whether this action is available for the selected row.
    pub(crate) fn enabled(self, root: bool) -> bool {
        !root || !matches!(self, Self::AddSiblingBefore | Self::AddSiblingAfter)
    }

    /// Returns the first enabled action for a row-menu.
    pub(crate) fn first_enabled(root: bool) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.enabled(root))
    }

    /// Moves cyclically to the next enabled action.
    pub(crate) fn adjacent(self, root: bool, reverse: bool) -> Self {
        let index = Self::ALL
            .iter()
            .position(|action| *action == self)
            .expect("row-menu action belongs to the action list");
        for offset in 1..=Self::ALL.len() {
            let next = if reverse {
                (index + Self::ALL.len() - offset) % Self::ALL.len()
            } else {
                (index + offset) % Self::ALL.len()
            };
            let action = Self::ALL[next];
            if action.enabled(root) {
                return action;
            }
        }
        self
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
    /// Derives visible table rows, columns, and editor state from a WBS.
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

/// Computes the capped horizontal indentation for a tree depth.
pub(crate) fn hierarchy_indentation(depth: usize) -> f32 {
    (depth as f32 * 24.0).min(480.0)
}

/// Counts the ancestors of a work-package node.
pub(crate) fn hierarchy_depth(node: &Node<WorkPackageData>) -> usize {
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
    fn row_menu_actions_have_exact_order_and_root_availability() {
        assert_eq!(
            RowMenuAction::ALL
                .map(|action| action.label())
                .into_iter()
                .collect::<Vec<_>>(),
            [
                "Add sibling before",
                "Add sibling after",
                "New parent",
                "Add child"
            ]
        );
        assert_eq!(
            RowMenuAction::ALL.map(|action| action.enabled(true)),
            [false, false, true, true]
        );
        assert!(
            RowMenuAction::ALL
                .into_iter()
                .all(|action| action.enabled(false))
        );
        assert_eq!(
            RowMenuAction::NewParent.adjacent(true, true),
            RowMenuAction::AddChild
        );
        assert_eq!(
            RowMenuAction::AddChild.adjacent(true, false),
            RowMenuAction::NewParent
        );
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
