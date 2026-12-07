use serde::{Deserialize, Serialize};
use uuid::Uuid;
pub trait WorkPackage {
    fn id(&self) -> WorkPackageId;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parent_id(&self) -> Option<u32>;
    fn children(&self) -> Vec<u32>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq,Hash)]
pub struct WorkPackageId(pub Uuid);


#[cfg(test)]
mod tests {
    use super::WorkPackageId;

    #[test]
    fn work_package_ids_compare_by_value() {
        let id = uuid::Uuid::new_v4();
        assert_eq!(WorkPackageId(id), WorkPackageId(id));
        assert_ne!(WorkPackageId(uuid::Uuid::new_v4()), WorkPackageId(uuid::Uuid::new_v4()));
    }
}