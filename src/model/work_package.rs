use super::HierarchyCode;
use uuid::Uuid;

pub trait WorkPackage {
    fn id(&self) -> WorkPackageId;
    fn hierarchy_code(&self) -> &HierarchyCode;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkPackageId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageData {
    pub id: WorkPackageId,
    pub hierarchy_code: HierarchyCode,
    pub abstract_text: String,
    pub description: String,
}

impl WorkPackage for WorkPackageData {
    fn id(&self) -> WorkPackageId {
        self.id
    }

    fn hierarchy_code(&self) -> &HierarchyCode {
        &self.hierarchy_code
    }

    fn name(&self) -> &str {
        &self.abstract_text
    }

    fn description(&self) -> &str {
        &self.description
    }
}

#[cfg(test)]
mod tests {
    use super::{HierarchyCode, WorkPackageData, WorkPackageId};

    #[test]
    fn attributes_can_be_used_as_tree_node_content() {
        let root = WorkPackageData {
            id: WorkPackageId(uuid::Uuid::new_v4()),
            hierarchy_code: HierarchyCode::parse("1").unwrap(),
            abstract_text: "Project".to_owned(),
            description: "Project description".to_owned(),
        };
        let child = WorkPackageData {
            id: WorkPackageId(uuid::Uuid::new_v4()),
            hierarchy_code: HierarchyCode::parse("1.1").unwrap(),
            abstract_text: "Analysis".to_owned(),
            description: String::new(),
        };
        let tree = tree_struct::NodeBuilder::new(root.clone())
            .child(tree_struct::NodeBuilder::new(child.clone()))
            .build();
        assert_eq!(tree.root().content, root);
        let children = tree.root().children();
        assert_eq!(children[0].content, child);
        assert_eq!(children[0].parent().unwrap().content, root);
    }

    #[test]
    fn work_package_ids_compare_by_value() {
        let id = uuid::Uuid::new_v4();
        assert_eq!(WorkPackageId(id), WorkPackageId(id));
        assert_ne!(
            WorkPackageId(uuid::Uuid::new_v4()),
            WorkPackageId(uuid::Uuid::new_v4())
        );
    }
}
