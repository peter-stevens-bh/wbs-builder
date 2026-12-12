use super::HierarchyCode;
use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::{Rc, Weak};
use uuid::Uuid;

pub type WorkPackageRef = Rc<RefCell<WorkPackageNode>>;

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

/// Temporary relationship storage until import and rendering use `tree_struct::Node`.
#[derive(Debug, Clone)]
pub struct WorkPackageNode {
    pub content: WorkPackageData,
    pub parent_id: Option<WorkPackageId>,
    pub child_ids: Vec<WorkPackageId>,
    pub parent: Option<Weak<RefCell<WorkPackageNode>>>,
    pub children: Vec<WorkPackageRef>,
}

// Preserve attribute access for existing consumers during the staged migration.
impl Deref for WorkPackageNode {
    type Target = WorkPackageData;

    fn deref(&self) -> &Self::Target {
        &self.content
    }
}

impl DerefMut for WorkPackageNode {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.content
    }
}

impl PartialEq for WorkPackageNode {
    fn eq(&self, other: &Self) -> bool {
        self.content == other.content
            && self.parent_id == other.parent_id
            && self.child_ids == other.child_ids
            && match (&self.parent, &other.parent) {
                (Some(left), Some(right)) => Weak::ptr_eq(left, right),
                (None, None) => true,
                _ => false,
            }
            && self.children.len() == other.children.len()
            && self
                .children
                .iter()
                .zip(&other.children)
                .all(|(left, right)| Rc::ptr_eq(left, right))
    }
}

impl Eq for WorkPackageNode {}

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
