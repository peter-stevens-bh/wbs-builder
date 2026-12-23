//! Defines stable work-package identities, data, and import seeds.

use super::{AttributeId, HierarchyCode};
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkPackageId(Uuid);

impl WorkPackageId {
    /// Creates a new UUID-backed work-package identity.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Restores a work-package identity from its persisted UUID.
    pub fn from_persisted(value: &str) -> Result<Self, uuid::Error> {
        value.parse()
    }
}

impl Default for WorkPackageId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for WorkPackageId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for WorkPackageId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(value).map(Self)
    }
}

/// Provides stable identity and attribute access for a work package.
pub trait WorkPackage {
    /// Returns the stable identity of the package.
    fn id(&self) -> WorkPackageId;
    /// Returns attribute values indexed by their stable identities.
    fn attributes(&self) -> &HashMap<AttributeId, String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageData {
    id: WorkPackageId,
    pub hierarchy_code: HierarchyCode,
    pub(super) attributes: HashMap<AttributeId, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WorkPackageRestorationError {
    EmptyHierarchy,
}

impl fmt::Display for WorkPackageRestorationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHierarchy => formatter.write_str("Work package hierarchy code is empty."),
        }
    }
}

impl std::error::Error for WorkPackageRestorationError {}

impl WorkPackageData {
    /// Creates a package with a new identity, hierarchy code, and attributes.
    pub fn new(hierarchy_code: HierarchyCode, attributes: HashMap<AttributeId, String>) -> Self {
        Self {
            id: WorkPackageId::new(),
            hierarchy_code,
            attributes,
        }
    }

    /// Restores a package with its persisted identity and complete typed values.
    pub(crate) fn from_persisted(
        id: WorkPackageId,
        hierarchy_code: HierarchyCode,
        attributes: HashMap<AttributeId, String>,
    ) -> Result<Self, WorkPackageRestorationError> {
        if hierarchy_code.is_empty() {
            return Err(WorkPackageRestorationError::EmptyHierarchy);
        }
        Ok(Self {
            id,
            hierarchy_code,
            attributes,
        })
    }

    /// Returns the package's values keyed by attribute identity.
    pub fn attributes(&self) -> &HashMap<AttributeId, String> {
        &self.attributes
    }

    /// Returns the package's stable identity.
    pub fn id(&self) -> WorkPackageId {
        self.id
    }

    /// Returns the package's current hierarchy code.
    pub fn hierarchy_code(&self) -> &HierarchyCode {
        &self.hierarchy_code
    }
}

impl WorkPackage for WorkPackageData {
    fn id(&self) -> WorkPackageId {
        self.id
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
    /// Creates an import seed with ordered values and a hierarchy code.
    pub fn new(hierarchy_code: HierarchyCode, attributes: Vec<String>) -> Self {
        Self {
            hierarchy_code,
            attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AttributeId, HierarchyCode, WorkPackageData, WorkPackageId};
    use std::collections::HashMap;

    const PERSISTED_WORK_PACKAGE_ID: &str = "f47ac10b-58cc-4372-a567-0e02b2c3d479";

    #[test]
    fn work_package_id_parses_canonical_persisted_uuid() {
        let id = WorkPackageId::from_persisted(PERSISTED_WORK_PACKAGE_ID).unwrap();

        assert_eq!(id.to_string(), PERSISTED_WORK_PACKAGE_ID);
    }

    #[test]
    fn work_package_id_display_round_trips() {
        let id = PERSISTED_WORK_PACKAGE_ID.parse::<WorkPackageId>().unwrap();

        assert_eq!(id.to_string().parse::<WorkPackageId>().unwrap(), id);
    }

    #[test]
    fn work_package_id_rejects_invalid_uuid() {
        assert!(WorkPackageId::from_persisted("not-a-uuid").is_err());
        assert!("not-a-uuid".parse::<WorkPackageId>().is_err());
    }

    #[test]
    fn work_package_id_persistence_does_not_reassign_identity() {
        let first = WorkPackageId::from_persisted(PERSISTED_WORK_PACKAGE_ID).unwrap();
        let second = WorkPackageId::from_persisted(PERSISTED_WORK_PACKAGE_ID).unwrap();

        assert_eq!(first, second);
    }

    #[test]
    fn persisted_work_package_restores_typed_identity_code_and_id_keyed_values() {
        let id = WorkPackageId::from_persisted(PERSISTED_WORK_PACKAGE_ID).unwrap();
        let owner = AttributeId::new();
        let cost = AttributeId::new();
        let code = HierarchyCode::parse("1.2.3").unwrap();
        let attributes = HashMap::from([(owner, "Ada".to_owned()), (cost, "12.50".to_owned())]);

        let package =
            WorkPackageData::from_persisted(id, code.clone(), attributes.clone()).unwrap();

        assert_eq!(package.id(), id);
        assert_eq!(package.hierarchy_code(), &code);
        assert_eq!(package.attributes(), &attributes);
    }

    #[test]
    fn persisted_work_package_rejects_an_empty_hierarchy_code() {
        let id = WorkPackageId::from_persisted(PERSISTED_WORK_PACKAGE_ID).unwrap();

        assert!(
            WorkPackageData::from_persisted(id, HierarchyCode::default(), HashMap::new()).is_err()
        );
    }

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
