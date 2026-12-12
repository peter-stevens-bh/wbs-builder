use super::HierarchyCode;

pub trait WorkPackage {
    fn hierarchy_code(&self) -> &HierarchyCode;
    fn attributes(&self) -> &[String];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageData {
    pub hierarchy_code: HierarchyCode,
    pub(super) attributes: Vec<String>,
}

impl WorkPackageData {
    pub fn new(hierarchy_code: HierarchyCode, attributes: Vec<String>) -> Self {
        Self {
            hierarchy_code,
            attributes,
        }
    }

    pub fn attributes(&self) -> &[String] {
        &self.attributes
    }
}

impl WorkPackage for WorkPackageData {
    fn hierarchy_code(&self) -> &HierarchyCode {
        &self.hierarchy_code
    }

    fn attributes(&self) -> &[String] {
        &self.attributes
    }
}

#[cfg(test)]
mod tests {
    use super::{HierarchyCode, WorkPackageData};

    #[test]
    fn attributes_can_be_used_as_tree_node_content() {
        let root = WorkPackageData::new(
            HierarchyCode::parse("1").unwrap(),
            vec!["Project".to_owned(), "Project description".to_owned()],
        );
        let child = WorkPackageData::new(
            HierarchyCode::parse("1.1").unwrap(),
            vec!["Analysis".to_owned(), String::new()],
        );
        let tree = tree_struct::NodeBuilder::new(root.clone())
            .child(tree_struct::NodeBuilder::new(child.clone()))
            .build();
        assert_eq!(tree.root().content, root);
        let children = tree.root().children();
        assert_eq!(children[0].content, child);
        assert_eq!(children[0].parent().unwrap().content, root);
    }
}
