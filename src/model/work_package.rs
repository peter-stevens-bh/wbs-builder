use super::HierarchyCode;
use uuid::Uuid;

pub trait WorkPackage {
    fn id(&self) -> WorkPackageId;
    fn hierarchy_code(&self) -> &HierarchyCode;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parent_id(&self) -> Option<WorkPackageId>;
    fn child_ids(&self) -> Vec<WorkPackageId>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkPackageId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageData {
    pub id: WorkPackageId,
    pub hierarchy_code: HierarchyCode,
    pub abstract_text: String,
    pub description: String,
    pub parent_id: Option<WorkPackageId>,
    pub child_ids: Vec<WorkPackageId>,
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

    fn parent_id(&self) -> Option<WorkPackageId> {
        self.parent_id
    }

    fn child_ids(&self) -> Vec<WorkPackageId> {
        self.child_ids.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::WorkPackageId;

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
