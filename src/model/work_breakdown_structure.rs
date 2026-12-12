use super::{HierarchyCode, WorkPackageData};
use tree_struct::{IterDFS, Node, Tree};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkBreakdownStructure {
    attribute_names: Vec<String>,
    tree: Tree<WorkPackageData>,
}

impl WorkBreakdownStructure {
    pub fn new(tree: Tree<WorkPackageData>) -> Self {
        Self {
            attribute_names: vec!["Abstract".to_owned(), "Description".to_owned()],
            tree,
        }
    }

    pub fn attribute_names(&self) -> &[String] {
        &self.attribute_names
    }

    pub fn attribute(&self, code: &HierarchyCode, name: &str) -> Option<&str> {
        let index = self
            .attribute_names
            .iter()
            .position(|attribute| attribute == name)?;
        self.node(code)?
            .content
            .attributes()
            .get(index)
            .map(String::as_str)
    }

    pub fn root(&self) -> &Node<WorkPackageData> {
        self.tree.root()
    }

    /// Traverse in preorder, preserving the tree's sibling order.
    pub fn iter(&self) -> IterDFS<'_, WorkPackageData> {
        self.tree.iter_dfs()
    }

    pub fn node(&self, code: &HierarchyCode) -> Option<&Node<WorkPackageData>> {
        self.iter()
            .find(|node| &node.content.hierarchy_code == code)
    }

    /// Returns `None` for the root or an unknown hierarchy code.
    pub fn parent(&self, code: &HierarchyCode) -> Option<&Node<WorkPackageData>> {
        self.node(code)?.parent()
    }

    /// Returns `None` for an unknown hierarchy code, or an empty collection for a leaf.
    pub fn children(&self, code: &HierarchyCode) -> Option<Box<[&Node<WorkPackageData>]>> {
        Some(self.node(code)?.children())
    }

    pub fn parent_code(&self, code: &HierarchyCode) -> Option<&HierarchyCode> {
        self.parent(code)
            .map(|parent| &parent.content.hierarchy_code)
    }

    pub fn child_codes(&self, code: &HierarchyCode) -> Option<Vec<&HierarchyCode>> {
        Some(
            self.children(code)?
                .iter()
                .map(|child| &child.content.hierarchy_code)
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_struct::NodeBuilder;

    fn package(code: &str) -> WorkPackageData {
        WorkPackageData::new(
            HierarchyCode::parse(code).unwrap(),
            vec![format!("Package {code}"), String::new()],
        )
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
            wbs.iter()
                .map(|node| &node.content.hierarchy_code)
                .collect::<Vec<_>>(),
            [
                &root.hierarchy_code,
                &first.hierarchy_code,
                &grandchild.hierarchy_code,
                &second.hierarchy_code
            ]
        );
        assert_eq!(wbs.parent_code(&root.hierarchy_code), None);
        assert_eq!(
            wbs.parent_code(&first.hierarchy_code),
            Some(&root.hierarchy_code)
        );
        assert_eq!(
            wbs.parent_code(&grandchild.hierarchy_code),
            Some(&first.hierarchy_code)
        );
        assert_eq!(
            wbs.child_codes(&root.hierarchy_code),
            Some(vec![&first.hierarchy_code, &second.hierarchy_code])
        );
        assert_eq!(
            wbs.child_codes(&first.hierarchy_code),
            Some(vec![&grandchild.hierarchy_code])
        );
        assert_eq!(wbs.child_codes(&grandchild.hierarchy_code), Some(vec![]));
        assert!(std::ptr::eq(
            wbs.parent(&first.hierarchy_code).unwrap(),
            wbs.root()
        ));
        assert!(std::ptr::eq(
            wbs.children(&first.hierarchy_code).unwrap()[0],
            wbs.node(&grandchild.hierarchy_code).unwrap()
        ));

        let cloned = wbs.clone();
        assert!(std::ptr::eq(
            cloned.parent(&first.hierarchy_code).unwrap(),
            cloned.root()
        ));
        assert!(!std::ptr::eq(cloned.root(), wbs.root()));
    }

    #[test]
    fn single_node_and_unknown_codes_are_distinguished() {
        let root = package("2");
        let wbs = WorkBreakdownStructure::new(NodeBuilder::new(root.clone()).build());
        assert_eq!(wbs.iter().count(), 1);
        assert!(wbs.parent(&root.hierarchy_code).is_none());
        assert!(wbs.children(&root.hierarchy_code).unwrap().is_empty());

        let unknown = HierarchyCode::parse("9").unwrap();
        assert!(wbs.node(&unknown).is_none());
        assert!(wbs.parent(&unknown).is_none());
        assert!(wbs.children(&unknown).is_none());
        assert_eq!(wbs.child_codes(&unknown), None);
    }

    #[test]
    fn attributes_are_aligned_and_looked_up_by_name() {
        let root = package("1");
        let child = package("1.1");
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(root.clone())
                .child(NodeBuilder::new(child.clone()))
                .build(),
        );
        assert_eq!(wbs.attribute_names(), ["Abstract", "Description"]);
        for node in wbs.iter() {
            assert_eq!(node.content.attributes().len(), wbs.attribute_names().len());
        }
        assert_eq!(
            wbs.attribute(&root.hierarchy_code, "Abstract"),
            Some("Package 1")
        );
        assert_eq!(
            wbs.attribute(&child.hierarchy_code, "Abstract"),
            Some("Package 1.1")
        );
        assert_eq!(
            wbs.attribute(&child.hierarchy_code, "Description"),
            Some("")
        );
        assert_eq!(wbs.attribute(&root.hierarchy_code, "Unknown"), None);
        assert_eq!(
            wbs.attribute(&HierarchyCode::parse("9").unwrap(), "Abstract"),
            None
        );
        let cloned = wbs.clone();
        assert_eq!(cloned.attribute_names(), wbs.attribute_names());
        assert_eq!(
            cloned.attribute(&child.hierarchy_code, "Abstract"),
            Some("Package 1.1")
        );
    }
}
