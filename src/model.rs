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


pub trait CFour {
    fn id(&self) -> C4Id;
    fn level(&self) -> &CFourLevel;
    fn picture(&self) -> &CFourPicture;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq,Hash)]
pub struct C4Id(pub Uuid);

pub enum CFourLevel {
    Component,
    Container,
    Context,
    Code,
}

pub enum CFourPicture {
    Persona,
    System,
    External,
    Relationship,
    Deployment,
    Component,
    Container,
}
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