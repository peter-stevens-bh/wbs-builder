//! Defines stable work-package identities, data, and import seeds.

use super::{AttributeId, HierarchyCode};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkPackageId(Uuid);

impl WorkPackageId {
    /// Creates a new UUID-backed work-package identity.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for WorkPackageId {
    fn default() -> Self {
        Self::new()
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

impl WorkPackageData {
    /// Creates a package with a new identity, hierarchy code, and attributes.
    pub fn new(hierarchy_code: HierarchyCode, attributes: HashMap<AttributeId, String>) -> Self {
        Self {
            id: WorkPackageId::new(),
            hierarchy_code,
            attributes,
        }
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
