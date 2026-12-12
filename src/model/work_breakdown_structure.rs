use super::{WorkPackageData, WorkPackageId};
use tree_struct::{IterDFS, Node, Tree};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkBreakdownStructure {
    tree: Tree<WorkPackageData>,
}

impl WorkBreakdownStructure {
    pub fn new(tree: Tree<WorkPackageData>) -> Self {
        Self { tree }
    }

    pub fn root(&self) -> &Node<WorkPackageData> {
        self.tree.root()
    }

    /// Traverse in preorder, preserving the tree's sibling order.
    pub fn iter(&self) -> IterDFS<'_, WorkPackageData> {
        self.tree.iter_dfs()
    }

    pub fn node(&self, id: WorkPackageId) -> Option<&Node<WorkPackageData>> {
        self.iter().find(|node| node.content.id == id)
    }

    /// Returns `None` for the root or an unknown ID.
    pub fn parent(&self, id: WorkPackageId) -> Option<&Node<WorkPackageData>> {
        self.node(id)?.parent()
    }

    /// Returns `None` for an unknown ID, or an empty collection for a leaf.
    pub fn children(&self, id: WorkPackageId) -> Option<Box<[&Node<WorkPackageData>]>> {
        Some(self.node(id)?.children())
    }

    pub fn parent_id(&self, id: WorkPackageId) -> Option<WorkPackageId> {
        self.parent(id).map(|parent| parent.content.id)
    }

    pub fn child_ids(&self, id: WorkPackageId) -> Option<Vec<WorkPackageId>> {
        Some(
            self.children(id)?
                .iter()
                .map(|child| child.content.id)
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::HierarchyCode;
    use tree_struct::NodeBuilder;
    use uuid::Uuid;

    fn package(code: &str) -> WorkPackageData {
        WorkPackageData {
            id: WorkPackageId(Uuid::new_v4()),
            hierarchy_code: HierarchyCode::parse(code).unwrap(),
            abstract_text: format!("Package {code}"),
            description: String::new(),
        }
    }

    #[test]
    fn traversal_and_relationships_come_from_the_tree() {
        let root = package("1.2");
        let first = package("1.2.1");
        let grandchild = package("1.2.1.1");
        let second = package("1.2.2");
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(root.clone())
                .child(NodeBuilder::new(first.clone()).child(NodeBuilder::new(grandchild.clone())))
                .child(NodeBuilder::new(second.clone()))
                .build(),
        );

        assert_eq!(wbs.root().content, root);
        assert_eq!(
            wbs.iter().map(|node| node.content.id).collect::<Vec<_>>(),
            [root.id, first.id, grandchild.id, second.id]
        );
        assert_eq!(wbs.parent_id(root.id), None);
        assert_eq!(wbs.parent_id(first.id), Some(root.id));
        assert_eq!(wbs.parent_id(grandchild.id), Some(first.id));
        assert_eq!(wbs.child_ids(root.id), Some(vec![first.id, second.id]));
        assert_eq!(wbs.child_ids(first.id), Some(vec![grandchild.id]));
        assert_eq!(wbs.child_ids(grandchild.id), Some(vec![]));
        assert!(std::ptr::eq(wbs.parent(first.id).unwrap(), wbs.root()));
        assert!(std::ptr::eq(
            wbs.children(first.id).unwrap()[0],
            wbs.node(grandchild.id).unwrap()
        ));

        let cloned = wbs.clone();
        assert!(std::ptr::eq(
            cloned.parent(first.id).unwrap(),
            cloned.root()
        ));
        assert!(!std::ptr::eq(cloned.root(), wbs.root()));
    }

    #[test]
    fn single_node_and_unknown_ids_are_distinguished() {
        let root = package("2");
        let wbs = WorkBreakdownStructure::new(NodeBuilder::new(root.clone()).build());
        assert_eq!(wbs.iter().count(), 1);
        assert!(wbs.parent(root.id).is_none());
        assert!(wbs.children(root.id).unwrap().is_empty());

        let unknown = WorkPackageId(Uuid::new_v4());
        assert!(wbs.node(unknown).is_none());
        assert!(wbs.parent(unknown).is_none());
        assert!(wbs.children(unknown).is_none());
        assert_eq!(wbs.child_ids(unknown), None);
    }
}
