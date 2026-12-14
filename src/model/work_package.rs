use super::{AttributeId, HierarchyCode};
use std::collections::HashMap;

pub trait WorkPackage {
    fn hierarchy_code(&self) -> &HierarchyCode;
    fn attributes(&self) -> &HashMap<AttributeId, String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageData {
    pub hierarchy_code: HierarchyCode,
    pub(super) attributes: HashMap<AttributeId, String>,
}

impl WorkPackageData {
    pub fn new(hierarchy_code: HierarchyCode, attributes: HashMap<AttributeId, String>) -> Self {
        Self {
            hierarchy_code,
            attributes,
        }
    }

    pub fn attributes(&self) -> &HashMap<AttributeId, String> {
        &self.attributes
    }
}

impl WorkPackage for WorkPackageData {
    fn hierarchy_code(&self) -> &HierarchyCode {
        &self.hierarchy_code
    }

    fn attributes(&self) -> &HashMap<AttributeId, String> {
        &self.attributes
    }
}

/// Positional values used only while constructing a WBS from ordered input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageSeed {
    pub hierarchy_code: HierarchyCode,
    pub attributes: Vec<String>,
}

impl WorkPackageSeed {
    pub fn new(hierarchy_code: HierarchyCode, attributes: Vec<String>) -> Self {
        Self {
            hierarchy_code,
            attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AttributeId, HierarchyCode, WorkPackageData};
    use std::collections::HashMap;

    #[test]
    fn attributes_can_be_used_as_tree_node_content() {
        let name = AttributeId::new();
        let details = AttributeId::new();
        let root = WorkPackageData::new(
            HierarchyCode::parse("1").unwrap(),
            HashMap::from([
                (name, "Project".to_owned()),
                (details, "Project description".to_owned()),
            ]),
        );
        let child = WorkPackageData::new(
            HierarchyCode::parse("1.1").unwrap(),
            HashMap::from([(name, "Analysis".to_owned()), (details, String::new())]),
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
