//! Maintains the work-package tree, attribute values, and structural edits.

use super::{
    AttributeDefinitions, AttributeId, AttributeType, DefinitionError, HierarchyCode,
    WorkPackageData, WorkPackageId, WorkPackageSeed,
};
use std::collections::{HashMap, HashSet};
use std::fmt;
use tree_struct::{IterDFS, Node, NodeBuilder, Tree};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeValidationError {
    InvalidDefinition(String),
    EmptyName {
        index: usize,
    },
    DuplicateName(String),
    UnknownName(String),
    UnknownId(AttributeId),
    UnknownCode(HierarchyCode),
    UnsupportedDateImport(String),
    UnsupportedHyperlinkImport(String),
    InvalidValue {
        name: String,
        codes: Vec<HierarchyCode>,
        reason: String,
    },
    ValueCount {
        code: HierarchyCode,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for AttributeValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDefinition(reason) => {
                write!(formatter, "Attribute definition is invalid: {reason}")
            }
            Self::EmptyName { index } => {
                write!(formatter, "Attribute name at index {index} is empty.")
            }
            Self::DuplicateName(name) => {
                write!(formatter, "Attribute name '{name}' appears more than once.")
            }
            Self::UnknownName(name) => write!(formatter, "Attribute '{name}' does not exist."),
            Self::UnknownId(id) => write!(formatter, "Attribute ID '{id}' does not exist."),
            Self::UnknownCode(code) => write!(formatter, "Work package '{code}' does not exist."),
            Self::UnsupportedDateImport(name) => write!(
                formatter,
                "Importing workbook column '{name}' into a Date attribute is not yet supported."
            ),
            Self::UnsupportedHyperlinkImport(name) => write!(
                formatter,
                "Importing workbook column '{name}' into a Hyperlink attribute is not supported."
            ),
            Self::InvalidValue {
                name,
                codes,
                reason,
            } => write!(
                formatter,
                "Attribute '{name}' is invalid for work packages {}: {reason}",
                codes
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::ValueCount {
                code,
                expected,
                actual,
            } => write!(
                formatter,
                "Work package '{code}' has {actual} attribute values; expected {expected}."
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InsertionError {
    UnknownCode(HierarchyCode),
    InvalidHierarchy(HierarchyCode),
    CodeOverflow(HierarchyCode),
}

impl fmt::Display for InsertionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCode(code) => write!(formatter, "Work package '{code}' does not exist."),
            Self::InvalidHierarchy(code) => write!(formatter, "Invalid hierarchy at '{code}'."),
            Self::CodeOverflow(code) => {
                write!(
                    formatter,
                    "Cannot assign another child code under '{code}'."
                )
            }
        }
    }
}

impl std::error::Error for InsertionError {}

/// Identifies why a stable-ID work-package move cannot be completed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReparentError {
    UnknownPackage(WorkPackageId),
    RootSource,
    SelfTarget,
    CurrentParent,
    DescendantTarget,
    NotSiblings,
    NoPreviousSibling,
    NoPromotionTarget,
    InvalidHierarchy(HierarchyCode),
    CodeOverflow(HierarchyCode),
}

impl fmt::Display for ReparentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPackage(id) => {
                write!(formatter, "Work package ID '{id}' does not exist.")
            }
            Self::RootSource => formatter.write_str("The root work package cannot be moved."),
            Self::SelfTarget => {
                formatter.write_str("A work package cannot be moved beneath itself.")
            }
            Self::CurrentParent => {
                formatter.write_str("The target is already the source's current parent.")
            }
            Self::DescendantTarget => {
                formatter.write_str("A work package cannot be moved beneath a descendant.")
            }
            Self::NotSiblings => formatter.write_str("The work packages are not siblings."),
            Self::NoPreviousSibling => {
                formatter.write_str("The work package has no previous sibling to demote beneath.")
            }
            Self::NoPromotionTarget => {
                formatter.write_str("The work package has no higher hierarchy position.")
            }
            Self::InvalidHierarchy(code) => write!(formatter, "Invalid hierarchy at '{code}'."),
            Self::CodeOverflow(code) => {
                write!(
                    formatter,
                    "Cannot assign another child code under '{code}'."
                )
            }
        }
    }
}

impl std::error::Error for ReparentError {}

/// The inserted package's position relative to a sibling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiblingPosition {
    Before,
    After,
}

/// The inserted node's code and mappings for existing nodes whose codes changed.
///
/// Apply each mapping once to a pre-insertion code; an absent code is unchanged.
/// A new code may also be another mapping's old code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsertionResult {
    pub inserted_code: HierarchyCode,
    pub changed_codes: HashMap<HierarchyCode, HierarchyCode>,
}

/// The moved package's new code and a single-lookup original-to-final remapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReparentResult {
    pub moved_code: HierarchyCode,
    pub changed_codes: HashMap<HierarchyCode, HierarchyCode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkBreakdownStructure {
    definitions: AttributeDefinitions,
    tree: Tree<WorkPackageData>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TreeRestorationError {
    EmptyTree,
    EmptyCode,
    DuplicatePackageId(WorkPackageId),
    DuplicateCode(HierarchyCode),
    MultipleRoots(HierarchyCode),
    MissingParent {
        code: HierarchyCode,
        parent: HierarchyCode,
    },
    NonPreorder {
        code: HierarchyCode,
        parent: HierarchyCode,
    },
    InvalidSiblingOrder(HierarchyCode),
    UnknownAttribute(AttributeId),
    MissingAttribute {
        code: HierarchyCode,
        id: AttributeId,
    },
    InvalidValue {
        code: HierarchyCode,
        id: AttributeId,
        reason: String,
    },
}

impl fmt::Display for TreeRestorationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTree => formatter.write_str("Persisted work breakdown has no root."),
            Self::EmptyCode => {
                formatter.write_str("Persisted work package hierarchy code is empty.")
            }
            Self::DuplicatePackageId(id) => {
                write!(formatter, "Work package ID '{id}' appears more than once.")
            }
            Self::DuplicateCode(code) => {
                write!(formatter, "Hierarchy code '{code}' appears more than once.")
            }
            Self::MultipleRoots(code) => {
                write!(formatter, "Hierarchy code '{code}' is an additional root.")
            }
            Self::MissingParent { code, parent } => write!(
                formatter,
                "Work package '{code}' references missing parent '{parent}'."
            ),
            Self::NonPreorder { code, parent } => write!(
                formatter,
                "Work package '{code}' is not in preorder below parent '{parent}'."
            ),
            Self::InvalidSiblingOrder(code) => {
                write!(formatter, "Work package '{code}' is out of sibling order.")
            }
            Self::UnknownAttribute(id) => {
                write!(formatter, "Attribute ID '{id}' is not defined.")
            }
            Self::MissingAttribute { code, id } => write!(
                formatter,
                "Work package '{code}' is missing value for attribute '{id}'."
            ),
            Self::InvalidValue { code, id, reason } => write!(
                formatter,
                "Work package '{code}' has invalid value for attribute '{id}': {reason}"
            ),
        }
    }
}

impl std::error::Error for TreeRestorationError {}

impl WorkBreakdownStructure {
    /// Restores a complete package tree from authoritative persisted preorder.
    pub(crate) fn from_persisted(
        definitions: AttributeDefinitions,
        packages: Vec<WorkPackageData>,
    ) -> Result<Self, TreeRestorationError> {
        let Some(root) = packages.first() else {
            return Err(TreeRestorationError::EmptyTree);
        };
        if root.hierarchy_code.is_empty() {
            return Err(TreeRestorationError::EmptyCode);
        }
        if let Some(parent) = root.hierarchy_code.parent() {
            return Err(TreeRestorationError::MissingParent {
                code: root.hierarchy_code.clone(),
                parent,
            });
        }

        let mut ids = HashSet::new();
        let mut codes = HashSet::new();
        for package in &packages {
            if !ids.insert(package.id()) {
                return Err(TreeRestorationError::DuplicatePackageId(package.id()));
            }
            if !codes.insert(package.hierarchy_code.clone()) {
                return Err(TreeRestorationError::DuplicateCode(
                    package.hierarchy_code.clone(),
                ));
            }
        }

        validate_persisted_preorder(&packages)?;
        let definition_ids = definitions
            .as_slice()
            .iter()
            .map(|definition| definition.id)
            .collect::<HashSet<_>>();
        let mut restored_packages = Vec::with_capacity(packages.len());
        for mut package in packages {
            for id in package.attributes.keys() {
                if !definition_ids.contains(id) {
                    return Err(TreeRestorationError::UnknownAttribute(*id));
                }
            }
            for definition in definitions.as_slice() {
                let value = package.attributes.get(&definition.id).ok_or(
                    TreeRestorationError::MissingAttribute {
                        code: package.hierarchy_code.clone(),
                        id: definition.id,
                    },
                )?;
                let normalized = definition.normalize_value(value).map_err(|reason| {
                    TreeRestorationError::InvalidValue {
                        code: package.hierarchy_code.clone(),
                        id: definition.id,
                        reason,
                    }
                })?;
                package.attributes.insert(definition.id, normalized);
            }
            restored_packages.push(package);
        }

        let mut next = 0;
        let tree = restore_subtree(&restored_packages, &mut next).build();
        debug_assert_eq!(next, restored_packages.len());
        Ok(Self { definitions, tree })
    }

    /// Validates an imported seed tree and constructs a WBS with the named attributes.
    pub fn new(
        tree: Tree<WorkPackageSeed>,
        attribute_names: Vec<String>,
    ) -> Result<Self, AttributeValidationError> {
        Self::validate_attribute_names(&attribute_names)?;
        Self::validate_attribute_counts(&tree, attribute_names.len())?;
        let mut definitions = AttributeDefinitions::default();
        for name in &attribute_names {
            definitions
                .insert_text(definitions.as_slice().len(), name)
                .map_err(|error| match error {
                    DefinitionError::EmptyName => AttributeValidationError::EmptyName {
                        index: definitions.as_slice().len(),
                    },
                    DefinitionError::DuplicateName(name) => {
                        AttributeValidationError::DuplicateName(name)
                    }
                    DefinitionError::InvalidSettings { .. }
                    | DefinitionError::InvalidIndex(_)
                    | DefinitionError::NameCount { .. } => {
                        unreachable!("appending uses valid data")
                    }
                })?;
        }
        fn convert(
            node: &Node<WorkPackageSeed>,
            definitions: &AttributeDefinitions,
        ) -> NodeBuilder<WorkPackageData> {
            NodeBuilder {
                content: WorkPackageData::new(
                    node.content.hierarchy_code.clone(),
                    definitions
                        .as_slice()
                        .iter()
                        .zip(&node.content.attributes)
                        .map(|(definition, value)| (definition.id, value.clone()))
                        .collect(),
                ),
                children: node
                    .children()
                    .iter()
                    .map(|child| convert(child, definitions))
                    .collect(),
            }
        }
        let tree = convert(tree.root(), &definitions).build();
        Ok(Self { definitions, tree })
    }

    fn validate_attribute_names(
        names_to_validate: &[String],
    ) -> Result<(), AttributeValidationError> {
        let mut names = HashSet::new();
        for (index, name) in names_to_validate.iter().enumerate() {
            if name.trim().is_empty() {
                return Err(AttributeValidationError::EmptyName { index });
            }
            if !names.insert(name) {
                return Err(AttributeValidationError::DuplicateName(name.clone()));
            }
        }
        Ok(())
    }

    fn validate_attribute_counts(
        tree: &Tree<WorkPackageSeed>,
        expected: usize,
    ) -> Result<(), AttributeValidationError> {
        for node in tree.iter_dfs() {
            let actual = node.content.attributes.len();
            if actual != expected {
                return Err(AttributeValidationError::ValueCount {
                    code: node.content.hierarchy_code.clone(),
                    expected,
                    actual,
                });
            }
        }
        Ok(())
    }

    /// Returns the attribute names in definition order.
    pub fn attribute_names(&self) -> Vec<String> {
        self.definitions
            .as_slice()
            .iter()
            .map(|definition| definition.name.clone())
            .collect()
    }

    /// Returns the definitions used by this work breakdown.
    pub fn definitions(&self) -> &AttributeDefinitions {
        &self.definitions
    }

    /// Returns a package's values in the current definition order.
    pub fn ordered_values(&self, package: &WorkPackageData) -> Vec<String> {
        self.definitions
            .as_slice()
            .iter()
            .map(|definition| package.attributes[&definition.id].clone())
            .collect()
    }

    /// Applies updated definitions without removing existing attributes.
    pub fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
    ) -> Result<(), AttributeValidationError> {
        self.apply_definitions_with_removals(definitions, &[])
    }

    /// Atomically applies definitions and explicitly permitted removals.
    pub fn apply_definitions_with_removals(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), AttributeValidationError> {
        self.definitions
            .validate_hyperlink_conversions(&definitions)
            .map_err(AttributeValidationError::InvalidDefinition)?;
        let mut mapping = HashMap::new();
        for old in self.definitions.as_slice() {
            if definitions.as_slice().iter().any(|new| new.id == old.id) {
                mapping.insert(old.id, old.id);
            } else if !removed.contains(&old.id) {
                return Err(AttributeValidationError::UnknownId(old.id));
            }
        }
        for definition in definitions.as_slice() {
            if !mapping.contains_key(&definition.id) {
                continue;
            }
            let mut violations = Vec::new();
            let mut reason = String::new();
            let converting_to_emoticon = matches!(definition.kind, AttributeType::Emoticon { .. })
                && self.definitions.as_slice().iter().any(|old| {
                    old.id == definition.id && !matches!(old.kind, AttributeType::Emoticon { .. })
                });
            let converting_to_date = matches!(definition.kind, AttributeType::Date { .. })
                && self.definitions.as_slice().iter().any(|old| {
                    old.id == definition.id && !matches!(old.kind, AttributeType::Date { .. })
                });
            let converting_from_hyperlink = !matches!(definition.kind, AttributeType::Hyperlink)
                && self.definitions.as_slice().iter().any(|old| {
                    old.id == definition.id && matches!(old.kind, AttributeType::Hyperlink)
                });
            for node in self.iter() {
                if let Some(value) = node.content.attributes.get(&definition.id) {
                    let error = if converting_to_emoticon && !value.is_empty() {
                        Some("converting nonempty values to Emoticon is not supported.".to_owned())
                    } else if converting_to_date && !value.is_empty() {
                        Some("converting nonempty values to Date is not yet supported.".to_owned())
                    } else if converting_from_hyperlink && !value.is_empty() {
                        Some("converting nonempty Hyperlink values is not supported.".to_owned())
                    } else {
                        definition.validate_value(value).err()
                    };
                    if let Some(error) = error {
                        violations.push(node.content.hierarchy_code.clone());
                        reason = error;
                    }
                }
            }
            if !violations.is_empty() {
                return Err(AttributeValidationError::InvalidValue {
                    name: definition.name.clone(),
                    codes: violations,
                    reason,
                });
            }
        }
        self.replace_definitions(definitions, mapping, false);
        Ok(())
    }

    /// Reconciles imported attributes with project definitions by name.
    pub fn reconcile_definitions(
        &mut self,
        definitions: AttributeDefinitions,
    ) -> Result<(), AttributeValidationError> {
        let mut mapping = HashMap::new();
        for old in self.definitions.as_slice() {
            let new = definitions
                .as_slice()
                .iter()
                .find(|new| new.name == old.name)
                .ok_or_else(|| AttributeValidationError::UnknownName(old.name.clone()))?;
            if matches!(new.kind, AttributeType::Date { .. }) {
                return Err(AttributeValidationError::UnsupportedDateImport(
                    new.name.clone(),
                ));
            }
            if matches!(new.kind, AttributeType::Hyperlink) {
                return Err(AttributeValidationError::UnsupportedHyperlinkImport(
                    new.name.clone(),
                ));
            }
            if matches!(new.kind, AttributeType::Emoticon { .. }) {
                let mut violations = Vec::new();
                let mut reason = String::new();
                for node in self.iter() {
                    if let Some(value) = node.content.attributes.get(&old.id)
                        && let Err(error) = new.normalize_import_value(value)
                    {
                        violations.push(node.content.hierarchy_code.clone());
                        reason = error;
                    }
                }
                if !violations.is_empty() {
                    return Err(AttributeValidationError::InvalidValue {
                        name: new.name.clone(),
                        codes: violations,
                        reason,
                    });
                }
            }
            mapping.insert(old.id, new.id);
        }
        self.replace_definitions(definitions, mapping, true);
        Ok(())
    }

    fn replace_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        mapping: HashMap<AttributeId, AttributeId>,
        use_default_for_invalid: bool,
    ) {
        self.update_packages(|package| {
            let mut values: HashMap<_, _> = definitions
                .as_slice()
                .iter()
                .map(|definition| {
                    let value = if !use_default_for_invalid
                        && matches!(definition.kind, AttributeType::Emoticon { .. })
                    {
                        String::new()
                    } else {
                        definition.default_value.clone()
                    };
                    (definition.id, value)
                })
                .collect();
            for (old, value) in &package.attributes {
                if let Some(new) = mapping.get(old)
                    && let Some(definition) = definitions
                        .as_slice()
                        .iter()
                        .find(|definition| definition.id == *new)
                {
                    let normalized = if use_default_for_invalid {
                        definition.normalize_import_value(value)
                    } else {
                        definition.normalize_value(value)
                    };
                    match normalized {
                        Ok(value) => {
                            values.insert(*new, value);
                        }
                        Err(_) if use_default_for_invalid => {}
                        Err(error) => unreachable!("previously validated value: {error}"),
                    }
                }
            }
            package.attributes = values;
        });
        self.definitions = definitions;
    }

    /// Appends a text attribute to every package in the work breakdown.
    pub fn add_attribute(&mut self, name: String) -> Result<(), AttributeValidationError> {
        let name = name.trim().to_owned();
        let mut definitions = self.definitions.clone();
        definitions
            .insert_text(definitions.as_slice().len(), &name)
            .map_err(|error| match error {
                DefinitionError::EmptyName => AttributeValidationError::EmptyName {
                    index: definitions.as_slice().len(),
                },
                DefinitionError::DuplicateName(name) => {
                    AttributeValidationError::DuplicateName(name)
                }
                DefinitionError::InvalidSettings { .. }
                | DefinitionError::InvalidIndex(_)
                | DefinitionError::NameCount { .. } => unreachable!("appending uses valid data"),
            })?;
        self.apply_definitions(definitions)
    }

    /// Insert a new parent around the selected node, preserving its subtree and siblings.
    pub fn insert_parent(
        &mut self,
        code: &HierarchyCode,
    ) -> Result<InsertionResult, InsertionError> {
        self.insert(code, InsertionKind::Parent)
    }

    /// Insert a new first child, shifting existing child codes only where necessary.
    pub fn insert_first_child(
        &mut self,
        code: &HierarchyCode,
    ) -> Result<InsertionResult, InsertionError> {
        self.insert(code, InsertionKind::FirstChild)
    }

    /// Insert a new sibling immediately before or after the selected package.
    pub fn insert_sibling(
        &mut self,
        code: &HierarchyCode,
        position: SiblingPosition,
    ) -> Result<InsertionResult, InsertionError> {
        self.insert(code, InsertionKind::Sibling(position))
    }

    fn insert(
        &mut self,
        code: &HierarchyCode,
        kind: InsertionKind,
    ) -> Result<InsertionResult, InsertionError> {
        validate_hierarchy(self.root())?;
        if self.node(code).is_none() {
            return Err(InsertionError::UnknownCode(code.clone()));
        }
        let mut candidate = copy_builder(self.root());
        let mut result = InsertionResult {
            inserted_code: code.clone(),
            changed_codes: HashMap::new(),
        };
        let defaults: HashMap<_, _> = self
            .definitions
            .as_slice()
            .iter()
            .map(|definition| (definition.id, definition.default_value.clone()))
            .collect();
        match kind {
            InsertionKind::Parent => {
                let target = find_builder(&mut candidate, code)
                    .expect("validated target must be present in copied tree");
                insert_parent(target, &defaults, &mut result);
            }
            InsertionKind::FirstChild => {
                let target = find_builder(&mut candidate, code)
                    .expect("validated target must be present in copied tree");
                insert_first_child(target, &defaults, &mut result)?;
            }
            InsertionKind::Sibling(position) => {
                insert_sibling(&mut candidate, code, position, &defaults, &mut result)?;
            }
        }
        self.tree = candidate.build();
        Ok(result)
    }

    /// Validates whether `source` can become the final child of `target`.
    pub fn validate_reparent(
        &self,
        source: WorkPackageId,
        target: WorkPackageId,
    ) -> Result<(), ReparentError> {
        validate_hierarchy(self.root()).map_err(map_reparent_hierarchy_error)?;
        let source_node = self
            .iter()
            .find(|node| node.content.id() == source)
            .ok_or(ReparentError::UnknownPackage(source))?;
        let target_node = self
            .iter()
            .find(|node| node.content.id() == target)
            .ok_or(ReparentError::UnknownPackage(target))?;
        if source_node.parent().is_none() {
            return Err(ReparentError::RootSource);
        }
        if source == target {
            return Err(ReparentError::SelfTarget);
        }
        if source_node
            .parent()
            .is_some_and(|parent| parent.content.id() == target)
        {
            return Err(ReparentError::CurrentParent);
        }
        if node_contains_id(source_node, target) {
            return Err(ReparentError::DescendantTarget);
        }
        let destination_count = target_node.children().len().checked_add(1).ok_or_else(|| {
            ReparentError::CodeOverflow(target_node.content.hierarchy_code.clone())
        })?;
        check_move_child_count(destination_count, &target_node.content.hierarchy_code)?;
        Ok(())
    }

    /// Atomically moves a complete package subtree beneath `target`.
    pub fn reparent(
        &mut self,
        source: WorkPackageId,
        target: WorkPackageId,
    ) -> Result<ReparentResult, ReparentError> {
        self.validate_reparent(source, target)?;
        let source_parent = self
            .iter()
            .find(|node| node.content.id() == source)
            .and_then(|node| node.parent())
            .expect("validated source has a parent")
            .content
            .id();
        let mut candidate = copy_builder(self.root());
        let moved = take_builder(&mut candidate, source)
            .expect("validated non-root source must exist in copied tree");
        let new_parent = find_builder_by_id(&mut candidate, target)
            .expect("validated non-descendant target must remain in copied tree");
        new_parent.children.push(moved);
        self.finish_move(candidate, source, &[source_parent, target])
    }

    /// Moves a package immediately before or after a sibling at the same level.
    pub fn reorder_sibling(
        &mut self,
        source: WorkPackageId,
        target: WorkPackageId,
        position: SiblingPosition,
    ) -> Result<ReparentResult, ReparentError> {
        validate_hierarchy(self.root()).map_err(map_reparent_hierarchy_error)?;
        let source_node = self
            .iter()
            .find(|node| node.content.id() == source)
            .ok_or(ReparentError::UnknownPackage(source))?;
        let target_node = self
            .iter()
            .find(|node| node.content.id() == target)
            .ok_or(ReparentError::UnknownPackage(target))?;
        if source_node.parent().is_none() {
            return Err(ReparentError::RootSource);
        }
        if source == target {
            return Err(ReparentError::SelfTarget);
        }
        let source_parent = source_node
            .parent()
            .expect("validated non-root source has a parent");
        let target_parent = target_node.parent().ok_or(ReparentError::RootSource)?;
        if source_parent.content.id() != target_parent.content.id() {
            return Err(ReparentError::NotSiblings);
        }

        let parent_id = source_parent.content.id();
        let mut candidate = copy_builder(self.root());
        let moved =
            take_builder(&mut candidate, source).expect("validated source exists in copied tree");
        {
            let parent = find_parent_builder_by_id(&mut candidate, target)
                .expect("validated sibling target has a copied parent");
            let target_index = parent
                .children
                .iter()
                .position(|child| child.content.id() == target)
                .expect("validated sibling target is in copied parent");
            let insert_index = match position {
                SiblingPosition::Before => target_index,
                SiblingPosition::After => target_index + 1,
            };
            parent.children.insert(insert_index, moved);
        }
        self.finish_move(candidate, source, &[parent_id])
    }

    /// Moves a package after its current parent at the grandparent level.
    pub fn promote(&mut self, source: WorkPackageId) -> Result<ReparentResult, ReparentError> {
        validate_hierarchy(self.root()).map_err(map_reparent_hierarchy_error)?;
        let source_node = self
            .iter()
            .find(|node| node.content.id() == source)
            .ok_or(ReparentError::UnknownPackage(source))?;
        let parent_node = source_node.parent().ok_or(ReparentError::RootSource)?;
        let grandparent_node = parent_node
            .parent()
            .ok_or(ReparentError::NoPromotionTarget)?;

        let parent_id = parent_node.content.id();
        let grandparent_id = grandparent_node.content.id();
        let mut candidate = copy_builder(self.root());
        let moved =
            take_builder(&mut candidate, source).expect("validated source exists in copied tree");
        {
            let grandparent = find_builder_by_id(&mut candidate, grandparent_id)
                .expect("validated grandparent remains in copied tree");
            let parent_index = grandparent
                .children
                .iter()
                .position(|child| child.content.id() == parent_id)
                .expect("validated parent is in grandparent");
            let insert_index = parent_index + 1;
            grandparent.children.insert(insert_index, moved);
        }
        self.finish_move(candidate, source, &[parent_id, grandparent_id])
    }

    /// Moves a package under its previous sibling as that sibling's last child.
    pub fn demote(&mut self, source: WorkPackageId) -> Result<ReparentResult, ReparentError> {
        validate_hierarchy(self.root()).map_err(map_reparent_hierarchy_error)?;
        let source_node = self
            .iter()
            .find(|node| node.content.id() == source)
            .ok_or(ReparentError::UnknownPackage(source))?;
        let parent_node = source_node.parent().ok_or(ReparentError::RootSource)?;
        let source_index = parent_node
            .children()
            .iter()
            .position(|child| child.content.id() == source)
            .expect("source is a child of its parent");
        if source_index == 0 {
            return Err(ReparentError::NoPreviousSibling);
        }
        let previous_sibling = &parent_node.children()[source_index - 1];
        let previous_id = previous_sibling.content.id();
        let parent_id = parent_node.content.id();

        let mut candidate = copy_builder(self.root());
        let moved =
            take_builder(&mut candidate, source).expect("validated source exists in copied tree");
        {
            let previous = find_builder_by_id(&mut candidate, previous_id)
                .expect("validated previous sibling remains in copied tree");
            previous.children.push(moved);
        }
        self.finish_move(candidate, source, &[parent_id, previous_id])
    }

    fn finish_move(
        &mut self,
        mut candidate: NodeBuilder<WorkPackageData>,
        source: WorkPackageId,
        affected_parents: &[WorkPackageId],
    ) -> Result<ReparentResult, ReparentError> {
        let root_code = candidate.content.hierarchy_code.clone();
        let mut changed_codes = HashMap::new();
        renumber_move(
            &mut candidate,
            root_code,
            affected_parents,
            &mut changed_codes,
        )?;
        let moved_code = find_builder_by_id(&mut candidate, source)
            .expect("moved package remains in copied tree")
            .content
            .hierarchy_code
            .clone();
        self.tree = candidate.build();
        debug_assert!(validate_hierarchy(self.root()).is_ok());
        Ok(ReparentResult {
            moved_code,
            changed_codes,
        })
    }

    /// Validates and updates a package attribute identified by name.
    pub fn set_attribute(
        &mut self,
        code: &HierarchyCode,
        name: &str,
        value: String,
    ) -> Result<(), AttributeValidationError> {
        let id = self
            .definitions
            .as_slice()
            .iter()
            .find(|attribute| attribute.name == name)
            .map(|attribute| attribute.id)
            .ok_or_else(|| AttributeValidationError::UnknownName(name.to_owned()))?;
        self.set_attribute_by_id(code, id, value)
    }

    /// Validates and updates a package attribute identified by stable ID.
    pub fn set_attribute_by_id(
        &mut self,
        code: &HierarchyCode,
        id: AttributeId,
        value: String,
    ) -> Result<(), AttributeValidationError> {
        let Some(definition) = self
            .definitions
            .as_slice()
            .iter()
            .find(|definition| definition.id == id)
        else {
            return Err(AttributeValidationError::UnknownId(id));
        };
        if self.node(code).is_none() {
            return Err(AttributeValidationError::UnknownCode(code.clone()));
        }
        let value = definition.normalize_value(&value).map_err(|reason| {
            AttributeValidationError::InvalidValue {
                name: definition.name.clone(),
                codes: vec![code.clone()],
                reason,
            }
        })?;
        self.update_packages(|package| {
            if &package.hierarchy_code == code {
                package.attributes.insert(id, value.clone());
            }
        });
        Ok(())
    }

    /// Validates and atomically updates all package values in definition order.
    pub fn set_attributes(
        &mut self,
        code: &HierarchyCode,
        values: Vec<String>,
    ) -> Result<(), AttributeValidationError> {
        if self.node(code).is_none() {
            return Err(AttributeValidationError::UnknownCode(code.clone()));
        }
        if values.len() != self.definitions.as_slice().len() {
            return Err(AttributeValidationError::ValueCount {
                code: code.clone(),
                expected: self.definitions.as_slice().len(),
                actual: values.len(),
            });
        }
        let values: HashMap<_, _> = self
            .definitions
            .as_slice()
            .iter()
            .zip(values)
            .map(|(definition, value)| {
                definition
                    .normalize_value(&value)
                    .map(|value| (definition.id, value))
                    .map_err(|reason| AttributeValidationError::InvalidValue {
                        name: definition.name.clone(),
                        codes: vec![code.clone()],
                        reason,
                    })
            })
            .collect::<Result<_, _>>()?;
        self.update_packages(|package| {
            if &package.hierarchy_code == code {
                package.attributes.clone_from(&values);
            }
        });
        Ok(())
    }

    fn update_packages(&mut self, mut update: impl FnMut(&mut WorkPackageData)) {
        // tree_struct exposes pinned nodes but no safe mutable access to their content.
        fn builder(
            node: &Node<WorkPackageData>,
            update: &mut impl FnMut(&mut WorkPackageData),
        ) -> NodeBuilder<WorkPackageData> {
            let mut content = node.content.clone();
            update(&mut content);
            NodeBuilder {
                content,
                children: node
                    .children()
                    .iter()
                    .map(|child| builder(child, update))
                    .collect(),
            }
        }
        self.tree = builder(self.tree.root(), &mut update).build();
    }

    /// Returns a package attribute by name, or none if either is unavailable.
    pub fn attribute(&self, code: &HierarchyCode, name: &str) -> Option<&str> {
        let id = self
            .definitions
            .as_slice()
            .iter()
            .find(|attribute| attribute.name == name)?
            .id;
        self.attribute_by_id(code, id)
    }

    /// Returns a package attribute by ID, or none if either is unavailable.
    pub fn attribute_by_id(&self, code: &HierarchyCode, id: AttributeId) -> Option<&str> {
        self.node(code)?
            .content
            .attributes()
            .get(&id)
            .map(String::as_str)
    }

    /// Returns the root work-package node.
    pub fn root(&self) -> &Node<WorkPackageData> {
        self.tree.root()
    }

    /// Traverse in preorder, preserving the tree's sibling order.
    pub fn iter(&self) -> IterDFS<'_, WorkPackageData> {
        self.tree.iter_dfs()
    }

    /// Finds a work-package node by its current hierarchy code.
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

    /// Returns the parent code, or none for the root or an unknown code.
    pub fn parent_code(&self, code: &HierarchyCode) -> Option<&HierarchyCode> {
        self.parent(code)
            .map(|parent| &parent.content.hierarchy_code)
    }

    /// Returns child codes, or none if the hierarchy code is unknown.
    pub fn child_codes(&self, code: &HierarchyCode) -> Option<Vec<&HierarchyCode>> {
        Some(
            self.children(code)?
                .iter()
                .map(|child| &child.content.hierarchy_code)
                .collect(),
        )
    }
}

enum InsertionKind {
    Parent,
    FirstChild,
    Sibling(SiblingPosition),
}

fn validate_persisted_preorder(packages: &[WorkPackageData]) -> Result<(), TreeRestorationError> {
    let root = &packages[0].hierarchy_code;
    let mut active = vec![root];
    let mut last_sibling: HashMap<HierarchyCode, u32> = HashMap::new();
    for package in &packages[1..] {
        let code = &package.hierarchy_code;
        let Some(parent) = code.parent() else {
            return Err(TreeRestorationError::MultipleRoots(code.clone()));
        };
        while active
            .last()
            .is_some_and(|active_code| active_code.segments().len() >= code.segments().len())
        {
            active.pop();
        }
        let active_parent = active.last().copied();
        if active_parent != Some(&parent) {
            let error = if packages
                .iter()
                .any(|candidate| candidate.hierarchy_code == parent)
            {
                TreeRestorationError::NonPreorder {
                    code: code.clone(),
                    parent,
                }
            } else {
                TreeRestorationError::MissingParent {
                    code: code.clone(),
                    parent,
                }
            };
            return Err(error);
        }
        let segment = *code
            .segments()
            .last()
            .expect("restored work packages cannot have an empty hierarchy code");
        if last_sibling
            .get(&parent)
            .is_some_and(|previous| segment <= *previous)
        {
            return Err(TreeRestorationError::InvalidSiblingOrder(code.clone()));
        }
        last_sibling.insert(parent, segment);
        active.push(code);
    }
    Ok(())
}

fn restore_subtree(packages: &[WorkPackageData], next: &mut usize) -> NodeBuilder<WorkPackageData> {
    let content = packages[*next].clone();
    *next += 1;
    let mut children = Vec::new();
    while *next < packages.len()
        && packages[*next].hierarchy_code.parent().as_ref() == Some(&content.hierarchy_code)
    {
        children.push(restore_subtree(packages, next));
    }
    NodeBuilder { content, children }
}

fn validate_hierarchy(node: &Node<WorkPackageData>) -> Result<(), InsertionError> {
    let code = &node.content.hierarchy_code;
    if code.is_empty() {
        return Err(InsertionError::InvalidHierarchy(code.clone()));
    }
    let mut previous = 0;
    for child in node.children().iter() {
        let child_code = &child.content.hierarchy_code;
        let segment = child_code.segments().last().copied().unwrap_or(0);
        if child_code.parent().as_ref() != Some(code) || segment <= previous {
            return Err(InsertionError::InvalidHierarchy(child_code.clone()));
        }
        previous = segment;
        validate_hierarchy(child)?;
    }
    Ok(())
}

fn map_reparent_hierarchy_error(error: InsertionError) -> ReparentError {
    match error {
        InsertionError::InvalidHierarchy(code) => ReparentError::InvalidHierarchy(code),
        InsertionError::CodeOverflow(code) => ReparentError::CodeOverflow(code),
        InsertionError::UnknownCode(_) => unreachable!("hierarchy validation does not look up IDs"),
    }
}

fn node_contains_id(node: &Node<WorkPackageData>, id: WorkPackageId) -> bool {
    node.content.id() == id
        || node
            .children()
            .iter()
            .any(|child| node_contains_id(child, id))
}

fn copy_builder(node: &Node<WorkPackageData>) -> NodeBuilder<WorkPackageData> {
    NodeBuilder {
        content: node.content.clone(),
        children: node
            .children()
            .iter()
            .map(|child| copy_builder(child))
            .collect(),
    }
}

fn find_builder<'a>(
    node: &'a mut NodeBuilder<WorkPackageData>,
    code: &HierarchyCode,
) -> Option<&'a mut NodeBuilder<WorkPackageData>> {
    if &node.content.hierarchy_code == code {
        return Some(node);
    }
    node.children
        .iter_mut()
        .find_map(|child| find_builder(child, code))
}

fn find_builder_by_id(
    node: &mut NodeBuilder<WorkPackageData>,
    id: WorkPackageId,
) -> Option<&mut NodeBuilder<WorkPackageData>> {
    if node.content.id() == id {
        return Some(node);
    }
    node.children
        .iter_mut()
        .find_map(|child| find_builder_by_id(child, id))
}

fn find_parent_builder_by_id(
    node: &mut NodeBuilder<WorkPackageData>,
    id: WorkPackageId,
) -> Option<&mut NodeBuilder<WorkPackageData>> {
    if node.children.iter().any(|child| child.content.id() == id) {
        return Some(node);
    }
    node.children
        .iter_mut()
        .find_map(|child| find_parent_builder_by_id(child, id))
}

fn take_builder(
    node: &mut NodeBuilder<WorkPackageData>,
    id: WorkPackageId,
) -> Option<NodeBuilder<WorkPackageData>> {
    if let Some(index) = node
        .children
        .iter()
        .position(|child| child.content.id() == id)
    {
        return Some(node.children.remove(index));
    }
    node.children
        .iter_mut()
        .find_map(|child| take_builder(child, id))
}

fn empty_package(code: HierarchyCode, defaults: &HashMap<AttributeId, String>) -> WorkPackageData {
    WorkPackageData::new(code, defaults.clone())
}

fn insert_parent(
    target: &mut NodeBuilder<WorkPackageData>,
    ids: &HashMap<AttributeId, String>,
    result: &mut InsertionResult,
) {
    let parent = NodeBuilder::new(empty_package(result.inserted_code.clone(), ids));
    let mut child = std::mem::replace(target, parent);
    let child_code = result.inserted_code.child(1);
    rebase_subtree(&mut child, child_code, &mut result.changed_codes);
    target.children.push(child);
}

fn insert_first_child(
    target: &mut NodeBuilder<WorkPackageData>,
    ids: &HashMap<AttributeId, String>,
    result: &mut InsertionResult,
) -> Result<(), InsertionError> {
    let parent_code = target.content.hierarchy_code.clone();
    let mut previous = 1;
    for child in &mut target.children {
        let segment = *child
            .content
            .hierarchy_code
            .segments()
            .last()
            .expect("validated child code is not empty");
        previous = next_segment(segment, previous, &parent_code)?;
        rebase_subtree(
            child,
            parent_code.child(previous),
            &mut result.changed_codes,
        );
    }
    result.inserted_code = parent_code.child(1);
    target.children.insert(
        0,
        NodeBuilder::new(empty_package(result.inserted_code.clone(), ids)),
    );
    Ok(())
}

fn insert_sibling(
    root: &mut NodeBuilder<WorkPackageData>,
    target_code: &HierarchyCode,
    position: SiblingPosition,
    ids: &HashMap<AttributeId, String>,
    result: &mut InsertionResult,
) -> Result<(), InsertionError> {
    if &root.content.hierarchy_code == target_code {
        return Err(InsertionError::InvalidHierarchy(target_code.clone()));
    }
    let parent_code = target_code
        .parent()
        .expect("a non-root hierarchy code has a parent");
    let parent = find_builder(root, &parent_code)
        .expect("validated target must have a parent in copied tree");
    let parent_code = parent.content.hierarchy_code.clone();
    let target_index = parent
        .children
        .iter()
        .position(|child| &child.content.hierarchy_code == target_code)
        .expect("validated target must be a child of its parent");
    let insertion_index = match position {
        SiblingPosition::Before => target_index,
        SiblingPosition::After => target_index + 1,
    };
    let preceding_segment = if position == SiblingPosition::Before {
        insertion_index
            .checked_sub(1)
            .map(|index| {
                *parent.children[index]
                    .content
                    .hierarchy_code
                    .segments()
                    .last()
                    .expect("validated child code is not empty")
            })
            .unwrap_or(0)
    } else {
        *parent.children[target_index]
            .content
            .hierarchy_code
            .segments()
            .last()
            .expect("validated child code is not empty")
    };
    let inserted_segment = preceding_segment
        .checked_add(1)
        .ok_or_else(|| InsertionError::CodeOverflow(parent_code.clone()))?;
    let mut previous = inserted_segment;
    for child in &mut parent.children[insertion_index..] {
        let segment = *child
            .content
            .hierarchy_code
            .segments()
            .last()
            .expect("validated child code is not empty");
        previous = next_segment(segment, previous, &parent_code)?;
        rebase_subtree(
            child,
            parent_code.child(previous),
            &mut result.changed_codes,
        );
    }
    result.inserted_code = parent_code.child(inserted_segment);
    parent.children.insert(
        insertion_index,
        NodeBuilder::new(empty_package(result.inserted_code.clone(), ids)),
    );
    Ok(())
}

fn next_segment(
    segment: u32,
    previous: u32,
    parent: &HierarchyCode,
) -> Result<u32, InsertionError> {
    if segment > previous {
        Ok(segment)
    } else {
        previous
            .checked_add(1)
            .ok_or_else(|| InsertionError::CodeOverflow(parent.clone()))
    }
}

fn rebase_subtree(
    node: &mut NodeBuilder<WorkPackageData>,
    new_code: HierarchyCode,
    changed_codes: &mut HashMap<HierarchyCode, HierarchyCode>,
) {
    let old_code = std::mem::replace(&mut node.content.hierarchy_code, new_code.clone());
    if old_code != new_code {
        changed_codes.insert(old_code, new_code.clone());
    }
    for child in &mut node.children {
        let segment = *child
            .content
            .hierarchy_code
            .segments()
            .last()
            .expect("validated child code is not empty");
        rebase_subtree(child, new_code.child(segment), changed_codes);
    }
}

// Codes in the candidate are still the original codes when this traversal starts.
// Assign each node only once, so overlapping paths cannot produce intermediate mappings.
fn check_move_child_count(count: usize, parent: &HierarchyCode) -> Result<(), ReparentError> {
    u32::try_from(count)
        .map(|_| ())
        .map_err(|_| ReparentError::CodeOverflow(parent.clone()))
}

fn renumber_move(
    node: &mut NodeBuilder<WorkPackageData>,
    new_code: HierarchyCode,
    affected_parents: &[WorkPackageId],
    changed_codes: &mut HashMap<HierarchyCode, HierarchyCode>,
) -> Result<(), ReparentError> {
    let old_code = std::mem::replace(&mut node.content.hierarchy_code, new_code.clone());
    if old_code != new_code {
        changed_codes.insert(old_code, new_code.clone());
    }
    let compact = affected_parents.contains(&node.content.id());
    if compact {
        check_move_child_count(node.children.len(), &new_code)?;
    }
    for (index, child) in node.children.iter_mut().enumerate() {
        let segment = if compact {
            index
                .checked_add(1)
                .and_then(|value| u32::try_from(value).ok())
                .ok_or_else(|| ReparentError::CodeOverflow(new_code.clone()))?
        } else {
            *child
                .content
                .hierarchy_code
                .segments()
                .last()
                .expect("validated child code is not empty")
        };
        renumber_move(
            child,
            new_code.child(segment),
            affected_parents,
            changed_codes,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        AttributeDefinition, EmoticonOption, EmoticonOptionId, WorkPackageId, WorkPackageSeed,
    };
    use std::collections::HashMap;
    use tree_struct::NodeBuilder;

    fn package(code: &str) -> WorkPackageSeed {
        WorkPackageSeed::new(
            HierarchyCode::parse(code).unwrap(),
            vec![format!("Package {code}"), String::new()],
        )
    }

    fn code(value: &str) -> HierarchyCode {
        HierarchyCode::parse(value).unwrap()
    }

    fn option(id: &str, emoticon: &str, description: &str) -> EmoticonOption {
        EmoticonOption {
            id: EmoticonOptionId::from_persisted(id).unwrap(),
            emoticon: emoticon.into(),
            description: description.into(),
        }
    }

    fn emoticon_definitions(
        name: &str,
        options: Vec<EmoticonOption>,
        default_option_id: Option<EmoticonOptionId>,
    ) -> AttributeDefinitions {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, name).unwrap();
        definitions
            .set_emoticon_settings(0, options, default_option_id)
            .unwrap();
        definitions
    }

    fn sample_wbs() -> WorkBreakdownStructure {
        let tree = NodeBuilder::new(package("1"))
            .child(NodeBuilder::new(package("1.1")))
            .child(NodeBuilder::new(package("1.2")).child(NodeBuilder::new(package("1.2.3"))))
            .child(NodeBuilder::new(package("1.4")))
            .build();
        WorkBreakdownStructure::new(tree, vec!["Name".to_owned(), "Details".to_owned()]).unwrap()
    }

    #[test]
    fn emoticon_defaults_apply_only_to_new_packages_not_existing_packages() {
        let default_id =
            EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000201").unwrap();
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["Root".into()])).build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut definitions = wbs.definitions().clone();
        definitions.insert_text(1, "Status").unwrap();
        definitions
            .set_emoticon_settings(
                1,
                vec![option(
                    "00000000-0000-4000-8000-000000000201",
                    "✅",
                    "Ready",
                )],
                Some(default_id),
            )
            .unwrap();

        wbs.apply_definitions(definitions).unwrap();
        assert_eq!(wbs.attribute(&code("1"), "Status"), Some(""));
        let inserted = wbs.insert_first_child(&code("1")).unwrap();
        assert_eq!(
            wbs.attribute(&inserted.inserted_code, "Status"),
            Some(default_id.to_string().as_str())
        );
    }

    #[test]
    fn emoticon_conversion_requires_empty_values_and_option_removal_is_atomic() {
        let ready_id =
            EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000201").unwrap();
        let blocked_id =
            EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000202").unwrap();
        let mut populated = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["legacy".into()])).build(),
            vec!["Status".into()],
        )
        .unwrap();
        let mut candidate = populated.definitions().clone();
        candidate
            .set_emoticon_settings(
                0,
                vec![
                    option("00000000-0000-4000-8000-000000000201", "✅", "Ready"),
                    option("00000000-0000-4000-8000-000000000202", "🛑", "Blocked"),
                ],
                Some(ready_id),
            )
            .unwrap();
        let before = populated.clone();
        assert!(populated.apply_definitions(candidate).is_err());
        assert_eq!(populated, before);

        let mut empty = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code("1"), vec![String::new()])).build(),
            vec!["Status".into()],
        )
        .unwrap();
        let mut candidate = empty.definitions().clone();
        candidate
            .set_emoticon_settings(
                0,
                vec![
                    option("00000000-0000-4000-8000-000000000201", "✅", "Ready"),
                    option("00000000-0000-4000-8000-000000000202", "🛑", "Blocked"),
                ],
                Some(ready_id),
            )
            .unwrap();
        empty.apply_definitions(candidate.clone()).unwrap();
        empty
            .set_attribute(&code("1"), "Status", blocked_id.to_string())
            .unwrap();

        let mut removed_in_use = candidate.clone();
        removed_in_use
            .set_emoticon_settings(
                0,
                vec![option(
                    "00000000-0000-4000-8000-000000000201",
                    "✅",
                    "Ready",
                )],
                Some(ready_id),
            )
            .unwrap();
        let before = empty.clone();
        assert!(empty.apply_definitions(removed_in_use).is_err());
        assert_eq!(empty, before);

        let mut attempt_to_remove_default = candidate;
        let before = attempt_to_remove_default.clone();
        assert!(
            attempt_to_remove_default
                .set_emoticon_settings(
                    0,
                    vec![option(
                        "00000000-0000-4000-8000-000000000202",
                        "🛑",
                        "Blocked",
                    )],
                    Some(ready_id),
                )
                .is_err()
        );
        assert_eq!(attempt_to_remove_default, before);
    }

    #[test]
    fn emoticon_workbook_import_matches_descriptions_and_rejects_unmatched_values_atomically() {
        let ready_id =
            EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000201").unwrap();
        let blocked_id =
            EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000202").unwrap();
        let definitions = emoticon_definitions(
            "Status",
            vec![
                option("00000000-0000-4000-8000-000000000201", "✅", "Ready"),
                option("00000000-0000-4000-8000-000000000202", "🛑", "Blocked"),
            ],
            Some(ready_id),
        );

        let mut imported = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["rEaDy".into()]))
                .child(NodeBuilder::new(WorkPackageSeed::new(
                    code("1.1"),
                    vec!["BLOCKED".into()],
                )))
                .child(NodeBuilder::new(WorkPackageSeed::new(
                    code("1.2"),
                    vec![String::new()],
                )))
                .build(),
            vec!["Status".into()],
        )
        .unwrap();
        imported.reconcile_definitions(definitions.clone()).unwrap();
        assert_eq!(
            imported.attribute(&code("1"), "Status"),
            Some(ready_id.to_string().as_str())
        );
        assert_eq!(
            imported.attribute(&code("1.1"), "Status"),
            Some(blocked_id.to_string().as_str())
        );
        assert_eq!(imported.attribute(&code("1.2"), "Status"), Some(""));

        let mut invalid = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["unknown".into()])).build(),
            vec!["Status".into()],
        )
        .unwrap();
        let before = invalid.clone();
        assert!(invalid.reconcile_definitions(definitions).is_err());
        assert_eq!(invalid, before);
    }

    fn package_id(wbs: &WorkBreakdownStructure, value: &str) -> WorkPackageId {
        wbs.node(&code(value)).unwrap().content.id()
    }

    #[test]
    fn reorder_sibling_moves_before_or_after_and_remaps_subtree() {
        let mut wbs = sample_wbs();
        let source = package_id(&wbs, "1.4");
        let target = package_id(&wbs, "1.1");

        let result = wbs
            .reorder_sibling(source, target, SiblingPosition::Before)
            .unwrap();

        assert_eq!(result.moved_code, code("1.1"));
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.3", "1.3.3"]);
        assert_eq!(wbs.node(&code("1.1")).unwrap().content.id(), source);
    }

    #[test]
    fn promote_moves_package_after_current_parent() {
        let mut wbs = sample_wbs();
        let source = package_id(&wbs, "1.2.3");
        let result = wbs.promote(source).unwrap();

        assert_eq!(result.moved_code, code("1.3"));
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.3", "1.4"]);
        assert_eq!(wbs.node(&code("1.3")).unwrap().content.id(), source);
    }

    #[test]
    fn demote_moves_package_under_previous_sibling_as_last_child() {
        let mut wbs = sample_wbs();
        let source = package_id(&wbs, "1.4");
        let result = wbs.demote(source).unwrap();

        assert_eq!(result.moved_code, code("1.2.2"));
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.2.1", "1.2.2"]);
        assert_eq!(wbs.node(&code("1.2.2")).unwrap().content.id(), source);
    }

    #[test]
    fn reparent_appends_complete_subtree_to_root_and_preserves_ids_and_values() {
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(NodeBuilder::new(package("1.2")).child(
                    NodeBuilder::new(package("1.2.3")).child(NodeBuilder::new(package("1.2.3.7"))),
                ))
                .child(NodeBuilder::new(package("1.4")))
                .build(),
            vec!["Name".into(), "Details".into()],
        )
        .unwrap();
        let original: HashMap<_, _> = wbs
            .iter()
            .map(|node| {
                (
                    node.content.id(),
                    (
                        node.content.hierarchy_code.clone(),
                        node.content.attributes().clone(),
                    ),
                )
            })
            .collect();
        let source = package_id(&wbs, "1.2.3");
        let target = package_id(&wbs, "1");

        let result = wbs.reparent(source, target).unwrap();

        assert_eq!(result.moved_code, code("1.3"));
        assert_eq!(
            result.changed_codes,
            HashMap::from([
                (code("1.2"), code("1.1")),
                (code("1.4"), code("1.2")),
                (code("1.2.3"), code("1.3")),
                (code("1.2.3.7"), code("1.3.7")),
            ])
        );
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.3", "1.3.7"]);
        assert_eq!(wbs.parent_code(&code("1.3")), Some(&code("1")));
        assert_eq!(wbs.parent_code(&code("1.3.7")), Some(&code("1.3")));
        for (id, (old_code, values)) in original {
            let mapped_code = result
                .changed_codes
                .get(&old_code)
                .cloned()
                .unwrap_or(old_code);
            let node = wbs.node(&mapped_code).unwrap();
            assert_eq!(node.content.id(), id);
            assert_eq!(node.content.attributes(), &values);
        }
    }

    #[test]
    fn reparent_compacts_old_and_new_parent() {
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(NodeBuilder::new(package("1.2")))
                .child(NodeBuilder::new(package("1.5")).child(NodeBuilder::new(package("1.5.8"))))
                .child(NodeBuilder::new(package("1.9")))
                .build(),
            vec!["Name".into(), "Details".into()],
        )
        .unwrap();
        let source = package_id(&wbs, "1.5");
        let target = package_id(&wbs, "1.2");

        let result = wbs.reparent(source, target).unwrap();

        assert_eq!(result.moved_code, code("1.1.1"));
        assert_eq!(
            result.changed_codes,
            HashMap::from([
                (code("1.2"), code("1.1")),
                (code("1.5"), code("1.1.1")),
                (code("1.5.8"), code("1.1.1.8")),
                (code("1.9"), code("1.2")),
            ])
        );
        assert_eq!(codes(&wbs), ["1", "1.1", "1.1.1", "1.1.1.8", "1.2"]);
        assert_eq!(wbs.child_codes(&code("1")).unwrap().len(), 2);
        assert_eq!(wbs.child_codes(&code("1")).unwrap()[1], &code("1.2"));
    }

    #[test]
    fn reparent_validation_rejects_invalid_relationships_atomically() {
        let mut wbs = sample_wbs();
        let before = wbs.clone();
        let root = package_id(&wbs, "1");
        let first = package_id(&wbs, "1.1");
        let source = package_id(&wbs, "1.2");
        let descendant = package_id(&wbs, "1.2.3");
        let unknown =
            WorkPackageId::from_persisted("00000000-0000-4000-8000-000000000999").unwrap();

        for (source, target, expected) in [
            (root, first, ReparentError::RootSource),
            (source, source, ReparentError::SelfTarget),
            (source, root, ReparentError::CurrentParent),
            (source, descendant, ReparentError::DescendantTarget),
            (unknown, root, ReparentError::UnknownPackage(unknown)),
            (first, unknown, ReparentError::UnknownPackage(unknown)),
        ] {
            assert_eq!(wbs.validate_reparent(source, target), Err(expected.clone()));
            assert_eq!(wbs.reparent(source, target), Err(expected));
            assert_eq!(wbs, before);
        }
    }

    #[test]
    fn reparent_rejects_invalid_hierarchy_atomically() {
        let invalid = NodeBuilder::new(package("1"))
            .child(NodeBuilder::new(package("1.1")))
            .child(NodeBuilder::new(package("1.1")))
            .build();
        let mut wbs =
            WorkBreakdownStructure::new(invalid, vec!["Name".into(), "Details".into()]).unwrap();
        let before = wbs.clone();
        let source = wbs.root().children()[0].content.id();
        let target = wbs.root().content.id();

        assert_eq!(
            wbs.validate_reparent(source, target),
            Err(ReparentError::InvalidHierarchy(code("1.1")))
        );
        assert_eq!(
            wbs.reparent(source, target),
            Err(ReparentError::InvalidHierarchy(code("1.1")))
        );
        assert_eq!(wbs, before);
    }

    #[test]
    fn reparent_compacts_destination_with_maximum_sparse_segment() {
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(NodeBuilder::new(package("1.1")))
                .child(
                    NodeBuilder::new(package("1.2"))
                        .child(NodeBuilder::new(package("1.2.4294967295"))),
                )
                .build(),
            vec!["Name".into(), "Details".into()],
        )
        .unwrap();
        let source = package_id(&wbs, "1.1");
        let target = package_id(&wbs, "1.2");

        assert_eq!(wbs.validate_reparent(source, target), Ok(()));
        let result = wbs.reparent(source, target).unwrap();
        assert_eq!(result.moved_code, code("1.1.2"));
        assert_eq!(codes(&wbs), ["1", "1.1", "1.1.1", "1.1.2"]);
    }

    #[test]
    fn reparent_to_nested_destination_maps_original_codes_once() {
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(NodeBuilder::new(package("1.1")).child(NodeBuilder::new(package("1.1.7"))))
                .child(NodeBuilder::new(package("1.4")).child(
                    NodeBuilder::new(package("1.4.3")).child(NodeBuilder::new(package("1.4.3.8"))),
                ))
                .child(NodeBuilder::new(package("1.9")).child(NodeBuilder::new(package("1.9.6"))))
                .build(),
            vec!["Name".into(), "Details".into()],
        )
        .unwrap();
        let originals: Vec<_> = wbs
            .iter()
            .map(|node| {
                (
                    node.content.id(),
                    node.content.hierarchy_code.clone(),
                    node.content.attributes().clone(),
                )
            })
            .collect();
        let result = wbs
            .reparent(package_id(&wbs, "1.1"), package_id(&wbs, "1.4.3"))
            .unwrap();
        assert_eq!(result.moved_code, code("1.1.3.2"));
        assert_eq!(
            result.changed_codes,
            HashMap::from([
                (code("1.1"), code("1.1.3.2")),
                (code("1.1.7"), code("1.1.3.2.7")),
                (code("1.4"), code("1.1")),
                (code("1.4.3"), code("1.1.3")),
                (code("1.4.3.8"), code("1.1.3.1")),
                (code("1.9"), code("1.2")),
                (code("1.9.6"), code("1.2.6")),
            ])
        );
        for (id, original, values) in originals {
            let final_code = result.changed_codes.get(&original).unwrap_or(&original);
            let node = wbs.node(final_code).unwrap();
            assert_eq!(node.content.id(), id);
            assert_eq!(node.content.attributes(), &values);
        }
    }

    #[test]
    fn demote_compacts_nested_destination_after_parent_prefix_changes() {
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(NodeBuilder::new(package("1.4")).child(NodeBuilder::new(package("1.4.9"))))
                .child(NodeBuilder::new(package("1.8")).child(NodeBuilder::new(package("1.8.6"))))
                .build(),
            vec!["Name".into(), "Details".into()],
        )
        .unwrap();
        let result = wbs.demote(package_id(&wbs, "1.8")).unwrap();
        assert_eq!(result.moved_code, code("1.1.2"));
        assert_eq!(
            result.changed_codes,
            HashMap::from([
                (code("1.4"), code("1.1")),
                (code("1.4.9"), code("1.1.1")),
                (code("1.8"), code("1.1.2")),
                (code("1.8.6"), code("1.1.2.6")),
            ])
        );
    }

    #[test]
    fn reparent_leaves_unrelated_sparse_branch_unchanged() {
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(
                    NodeBuilder::new(package("1.2"))
                        .child(NodeBuilder::new(package("1.2.3")))
                        .child(NodeBuilder::new(package("1.2.8"))),
                )
                .child(NodeBuilder::new(package("1.4")).child(NodeBuilder::new(package("1.4.7"))))
                .child(NodeBuilder::new(package("1.9")).child(NodeBuilder::new(package("1.9.8"))))
                .build(),
            vec!["Name".into(), "Details".into()],
        )
        .unwrap();
        let untouched = package_id(&wbs, "1.9.8");
        let result = wbs
            .reparent(package_id(&wbs, "1.2.3"), package_id(&wbs, "1.4"))
            .unwrap();
        assert_eq!(result.moved_code, code("1.4.2"));
        assert_eq!(
            result.changed_codes.get(&code("1.2.8")),
            Some(&code("1.2.1"))
        );
        assert_eq!(
            result.changed_codes.get(&code("1.4.7")),
            Some(&code("1.4.1"))
        );
        assert!(!result.changed_codes.contains_key(&code("1.9")));
        assert!(!result.changed_codes.contains_key(&code("1.9.8")));
        assert_eq!(package_id(&wbs, "1.9.8"), untouched);
    }

    #[test]
    fn move_child_count_overflow_is_reported() {
        let parent = code("1.2");
        assert_eq!(check_move_child_count(1, &parent), Ok(()));
        if let Ok(maximum) = usize::try_from(u32::MAX) {
            assert_eq!(check_move_child_count(maximum, &parent), Ok(()));
            if let Some(overflow) = maximum.checked_add(1) {
                assert_eq!(
                    check_move_child_count(overflow, &parent),
                    Err(ReparentError::CodeOverflow(parent))
                );
            }
        }
    }

    fn persisted_definitions() -> (AttributeDefinitions, AttributeId) {
        let id = AttributeId::from_persisted("550e8400-e29b-41d4-a716-446655440000").unwrap();
        let definitions = AttributeDefinitions::from_persisted(vec![AttributeDefinition {
            id,
            name: "Complete".into(),
            kind: AttributeType::yes_no(),
            visible: true,
            default_value: "No".into(),
        }])
        .unwrap();
        (definitions, id)
    }

    fn persisted_package(
        id: &str,
        hierarchy_code: &str,
        definition: AttributeId,
        value: &str,
    ) -> WorkPackageData {
        WorkPackageData::from_persisted(
            WorkPackageId::from_persisted(id).unwrap(),
            code(hierarchy_code),
            HashMap::from([(definition, value.to_owned())]),
        )
        .unwrap()
    }

    #[test]
    fn persisted_tree_restores_authoritative_preorder_and_canonical_values() {
        let (definitions, definition_id) = persisted_definitions();
        let root_id = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        let child_id = "f47ac10b-58cc-4372-a567-0e02b2c3d47a";
        let grandchild_id = "f47ac10b-58cc-4372-a567-0e02b2c3d47b";
        let wbs = WorkBreakdownStructure::from_persisted(
            definitions,
            vec![
                persisted_package(root_id, "1", definition_id, "false"),
                persisted_package(child_id, "1.2", definition_id, "true"),
                persisted_package(grandchild_id, "1.2.3", definition_id, ""),
            ],
        )
        .unwrap();

        assert_eq!(
            wbs.iter().map(|node| node.content.id()).collect::<Vec<_>>(),
            [
                WorkPackageId::from_persisted(root_id).unwrap(),
                WorkPackageId::from_persisted(child_id).unwrap(),
                WorkPackageId::from_persisted(grandchild_id).unwrap(),
            ]
        );
        assert_eq!(codes(&wbs), ["1", "1.2", "1.2.3"]);
        assert_eq!(wbs.parent_code(&code("1.2.3")), Some(&code("1.2")));
        assert_eq!(
            wbs.child_codes(&code("1"))
                .unwrap()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            ["1.2"]
        );
        assert_eq!(wbs.attribute(&code("1.2"), "Complete"), Some("Yes"));
        assert_eq!(
            wbs.node(&code("1.2.3")).unwrap().content.attributes(),
            &HashMap::from([(definition_id, String::new())])
        );
    }

    #[test]
    fn persisted_tree_reports_invalid_structure_and_package_identities() {
        let (definitions, definition_id) = persisted_definitions();
        let root_id = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        let child_id = "f47ac10b-58cc-4372-a567-0e02b2c3d47a";
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(definitions.clone(), vec![]),
            Err(TreeRestorationError::EmptyTree)
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(
                definitions.clone(),
                vec![
                    persisted_package(root_id, "1", definition_id, "No"),
                    persisted_package(root_id, "1.1", definition_id, "No"),
                ],
            ),
            Err(TreeRestorationError::DuplicatePackageId(_))
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(
                definitions.clone(),
                vec![
                    persisted_package(root_id, "1", definition_id, "No"),
                    persisted_package(child_id, "1", definition_id, "No"),
                ],
            ),
            Err(TreeRestorationError::DuplicateCode(_))
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(
                definitions.clone(),
                vec![persisted_package(root_id, "1.1", definition_id, "No")],
            ),
            Err(TreeRestorationError::MissingParent { .. })
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(
                definitions.clone(),
                vec![
                    persisted_package(root_id, "1", definition_id, "No"),
                    persisted_package(child_id, "2", definition_id, "No"),
                ],
            ),
            Err(TreeRestorationError::MultipleRoots(_))
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(
                definitions.clone(),
                vec![
                    persisted_package(root_id, "1", definition_id, "No"),
                    persisted_package(child_id, "1.1.1", definition_id, "No"),
                ],
            ),
            Err(TreeRestorationError::MissingParent { .. })
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(
                definitions.clone(),
                vec![
                    persisted_package(root_id, "1", definition_id, "No"),
                    persisted_package(child_id, "1.2", definition_id, "No"),
                    persisted_package(
                        "f47ac10b-58cc-4372-a567-0e02b2c3d47b",
                        "1.1",
                        definition_id,
                        "No",
                    ),
                ],
            ),
            Err(TreeRestorationError::InvalidSiblingOrder(_))
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(
                definitions,
                vec![
                    persisted_package(root_id, "1", definition_id, "No"),
                    persisted_package(child_id, "1.1", definition_id, "No"),
                    persisted_package(
                        "f47ac10b-58cc-4372-a567-0e02b2c3d47b",
                        "1.2",
                        definition_id,
                        "No",
                    ),
                    persisted_package(
                        "f47ac10b-58cc-4372-a567-0e02b2c3d47c",
                        "1.1.1",
                        definition_id,
                        "No",
                    ),
                ],
            ),
            Err(TreeRestorationError::NonPreorder { .. })
        ));
    }

    #[test]
    fn persisted_tree_rejects_an_empty_package_code() {
        let (definitions, definition_id) = persisted_definitions();
        let package = WorkPackageData::new(
            HierarchyCode::default(),
            HashMap::from([(definition_id, "No".into())]),
        );

        assert!(matches!(
            WorkBreakdownStructure::from_persisted(definitions, vec![package]),
            Err(TreeRestorationError::EmptyCode)
        ));
    }

    #[test]
    fn persisted_tree_requires_exact_valid_definition_values() {
        let (definitions, definition_id) = persisted_definitions();
        let root_id = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        let unknown_id =
            AttributeId::from_persisted("550e8400-e29b-41d4-a716-446655440001").unwrap();
        let valid = persisted_package(root_id, "1", definition_id, "No");
        let mut missing = valid.clone();
        missing.attributes.clear();
        let mut unknown = valid.clone();
        unknown.attributes.remove(&definition_id);
        unknown.attributes.insert(unknown_id, "No".into());
        let mut extra = valid.clone();
        extra.attributes.insert(unknown_id, "No".into());
        let invalid_value = persisted_package(root_id, "1", definition_id, "Maybe");

        assert!(matches!(
            WorkBreakdownStructure::from_persisted(definitions.clone(), vec![missing]),
            Err(TreeRestorationError::MissingAttribute { .. })
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(definitions.clone(), vec![unknown]),
            Err(TreeRestorationError::UnknownAttribute(_))
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(definitions.clone(), vec![extra]),
            Err(TreeRestorationError::UnknownAttribute(_))
        ));
        assert!(matches!(
            WorkBreakdownStructure::from_persisted(definitions, vec![invalid_value]),
            Err(TreeRestorationError::InvalidValue { .. })
        ));
    }

    fn codes(wbs: &WorkBreakdownStructure) -> Vec<String> {
        wbs.iter()
            .map(|node| node.content.hierarchy_code.to_string())
            .collect()
    }

    #[test]
    fn text_constraints_reject_invalid_settings_and_values_atomically() {
        let mut wbs = sample_wbs();
        let before = wbs.clone();
        let mut definitions = wbs.definitions().clone();
        assert!(definitions.set_text_settings(0, Some(4), Some(3)).is_err());
        definitions.set_text_settings(0, Some(2), Some(4)).unwrap();
        let error = wbs.apply_definitions(definitions).unwrap_err();
        let AttributeValidationError::InvalidValue { codes, .. } = error else {
            panic!("expected invalid value");
        };
        assert_eq!(
            codes,
            vec![
                code("1"),
                code("1.1"),
                code("1.2"),
                code("1.2.3"),
                code("1.4")
            ]
        );
        assert_eq!(wbs, before);

        let mut definitions = wbs.definitions().clone();
        definitions.set_text_settings(1, Some(2), Some(4)).unwrap();
        wbs.apply_definitions(definitions).unwrap();
        assert!(
            wbs.set_attribute(&code("1"), "Details", "x".into())
                .is_err()
        );
        assert_eq!(wbs.attribute(&code("1"), "Details"), Some(""));
        wbs.set_attribute(&code("1"), "Details", "éé".into())
            .unwrap();
        assert!(
            wbs.set_attributes(&code("1"), vec!["Changed".into(), "Too long".into()])
                .is_err()
        );
        assert_eq!(wbs.attribute(&code("1"), "Name"), Some("Package 1"));
        assert_eq!(wbs.attribute(&code("1"), "Details"), Some("éé"));
        wbs.insert_first_child(&code("1")).unwrap();
        assert_eq!(wbs.attribute(&code("1"), "Details"), Some("éé"));
        assert_eq!(wbs.attribute(&code("1.1"), "Details"), Some(""));
    }

    #[test]
    fn workbook_values_outside_text_constraints_fall_back_to_blank() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Name").unwrap();
        definitions.set_text_settings(0, Some(2), Some(4)).unwrap();
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["x".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["Ok".into()],
            )))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.2"),
                vec!["".into()],
            )))
            .build();
        let mut imported = WorkBreakdownStructure::new(tree, vec!["Name".into()]).unwrap();
        imported.reconcile_definitions(definitions).unwrap();
        assert_eq!(imported.attribute(&code("1"), "Name"), Some(""));
        assert_eq!(imported.attribute(&code("1.1"), "Name"), Some("Ok"));
        assert_eq!(imported.attribute(&code("1.2"), "Name"), Some(""));
    }

    #[test]
    fn yes_no_conversion_and_workbook_fallback_preserve_atomicity() {
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["1".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["0".into()],
            )))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.2"),
                vec!["true".into()],
            )))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.3"),
                vec!["false".into()],
            )))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.4"),
                vec!["bad".into()],
            )))
            .build();
        let mut wbs = WorkBreakdownStructure::new(tree, vec!["Flag".into()]).unwrap();
        let mut definitions = wbs.definitions().clone();
        definitions.set_yes_no_settings(0, "No".into()).unwrap();
        let before = wbs.clone();
        let error = wbs.apply_definitions(definitions.clone()).unwrap_err();
        assert!(error.to_string().contains("1.4"));
        assert_eq!(wbs, before);
        wbs.set_attribute(&code("1.4"), "Flag", "".into()).unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        assert_eq!(
            wbs.iter()
                .map(|node| wbs.attribute(&node.content.hierarchy_code, "Flag").unwrap())
                .collect::<Vec<_>>(),
            ["Yes", "No", "Yes", "No", ""]
        );
        wbs.insert_first_child(&code("1")).unwrap();
        assert_eq!(wbs.attribute(&code("1.1"), "Flag"), Some("No"));
        let imported_tree =
            NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["invalid".into()])).build();
        let mut imported = WorkBreakdownStructure::new(imported_tree, vec!["Flag".into()]).unwrap();
        imported.reconcile_definitions(definitions).unwrap();
        assert_eq!(imported.attribute(&code("1"), "Flag"), Some("No"));
    }

    #[test]
    fn integer_bounds_and_default_apply_to_edits_and_imports() {
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["-2".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["3".into()],
            )))
            .build();
        let mut wbs = WorkBreakdownStructure::new(tree, vec!["Count".into()]).unwrap();
        let mut definitions = wbs.definitions().clone();
        assert!(
            definitions
                .set_integer_settings(0, Some(4), Some(3), "".into())
                .is_err()
        );
        assert!(
            definitions
                .set_integer_settings(0, Some(-2), Some(3), "4".into())
                .is_err()
        );
        definitions
            .set_integer_settings(0, Some(-2), Some(3), "0".into())
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        assert_eq!(wbs.attribute(&code("1"), "Count"), Some("-2"));
        assert!(wbs.set_attribute(&code("1"), "Count", "4".into()).is_err());
        assert!(
            wbs.set_attribute(&code("1"), "Count", "1.5".into())
                .is_err()
        );
        wbs.set_attribute(&code("1"), "Count", "+03".into())
            .unwrap();
        assert_eq!(wbs.attribute(&code("1"), "Count"), Some("3"));
        wbs.set_attribute(&code("1"), "Count", "".into()).unwrap();
        let mut narrowed = definitions.clone();
        narrowed
            .set_integer_settings(0, Some(0), Some(2), "0".into())
            .unwrap();
        let before = wbs.clone();
        assert!(
            wbs.apply_definitions(narrowed)
                .unwrap_err()
                .to_string()
                .contains("1.1")
        );
        assert_eq!(wbs, before);
        let imported_tree =
            NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["20".into()])).build();
        let mut imported =
            WorkBreakdownStructure::new(imported_tree, vec!["Count".into()]).unwrap();
        imported.reconcile_definitions(definitions).unwrap();
        assert_eq!(imported.attribute(&code("1"), "Count"), Some("0"));
    }

    #[test]
    fn choice_changes_validate_existing_values_and_workbook_defaults() {
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["open".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["other".into()],
            )))
            .build();
        let mut wbs = WorkBreakdownStructure::new(tree, vec!["Status".into()]).unwrap();
        let mut definitions = wbs.definitions().clone();
        definitions
            .set_choice_settings(0, vec!["Open".into(), "Done".into()], "done".into())
            .unwrap();
        let before = wbs.clone();
        assert!(
            wbs.apply_definitions(definitions.clone())
                .unwrap_err()
                .to_string()
                .contains("1.1")
        );
        assert_eq!(wbs, before);
        wbs.set_attribute(&code("1.1"), "Status", " DONE ".into())
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        assert_eq!(wbs.attribute(&code("1"), "Status"), Some("Open"));
        assert_eq!(wbs.attribute(&code("1.1"), "Status"), Some("Done"));
        let mut narrowed = definitions.clone();
        narrowed
            .set_choice_settings(0, vec!["Open".into()], "".into())
            .unwrap();
        let before = wbs.clone();
        assert!(
            wbs.apply_definitions(narrowed)
                .unwrap_err()
                .to_string()
                .contains("1.1")
        );
        assert_eq!(wbs, before);
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["invalid".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["OPEN".into()],
            )))
            .build();
        let mut imported = WorkBreakdownStructure::new(tree, vec!["Status".into()]).unwrap();
        imported.reconcile_definitions(definitions).unwrap();
        assert_eq!(imported.attribute(&code("1"), "Status"), Some("Done"));
        assert_eq!(imported.attribute(&code("1.1"), "Status"), Some("Open"));
    }

    #[test]
    fn currency_conversion_and_workbook_defaults_are_atomic() {
        let tree =
            NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["invalid".into()])).build();
        let mut invalid = WorkBreakdownStructure::new(tree, vec!["Cost".into()]).unwrap();
        let mut rejected = invalid.definitions().clone();
        rejected
            .set_currency_settings(
                0,
                iso_currency::Currency::USD,
                crate::model::CurrencyFormat::Symbol,
                2,
                "".into(),
            )
            .unwrap();
        let before = invalid.clone();
        assert!(
            invalid
                .apply_definitions(rejected)
                .unwrap_err()
                .to_string()
                .contains("1")
        );
        assert_eq!(invalid, before);
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["2".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["4".into()],
            )))
            .build();
        let mut wbs = WorkBreakdownStructure::new(tree, vec!["Cost".into()]).unwrap();
        let mut definitions = wbs.definitions().clone();
        definitions
            .set_integer_settings(0, None, None, "".into())
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        definitions
            .set_currency_settings(
                0,
                iso_currency::Currency::USD,
                crate::model::CurrencyFormat::Symbol,
                2,
                "1.25".into(),
            )
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        assert_eq!(wbs.attribute(&code("1"), "Cost"), Some("2.00"));
        let before = wbs.clone();
        assert!(
            wbs.set_attribute(&code("1"), "Cost", "invalid".into())
                .is_err()
        );
        assert_eq!(wbs, before);
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["invalid".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["2.345".into()],
            )))
            .build();
        let mut imported = WorkBreakdownStructure::new(tree, vec!["Cost".into()]).unwrap();
        imported.reconcile_definitions(definitions).unwrap();
        assert_eq!(imported.attribute(&code("1"), "Cost"), Some("1.25"));
        assert_eq!(imported.attribute(&code("1.1"), "Cost"), Some("2.35"));
    }

    #[test]
    fn number_conversion_range_changes_and_import_are_atomic() {
        use rust_decimal::Decimal;
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["2".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["4".into()],
            )))
            .build();
        let mut wbs = WorkBreakdownStructure::new(tree, vec!["Amount".into()]).unwrap();
        let mut definitions = wbs.definitions().clone();
        definitions
            .set_integer_settings(0, None, None, "".into())
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        definitions
            .set_number_settings(
                0,
                2,
                Some(Decimal::ZERO),
                Some(Decimal::from(5)),
                "1.25".into(),
            )
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        assert_eq!(wbs.attribute(&code("1"), "Amount"), Some("2.00"));
        wbs.set_attribute(&code("1"), "Amount", "-0.001".into())
            .unwrap_err();
        wbs.set_attribute(&code("1"), "Amount", "2.345".into())
            .unwrap();
        assert_eq!(wbs.attribute(&code("1"), "Amount"), Some("2.35"));
        let mut narrowed = definitions.clone();
        narrowed
            .set_number_settings(
                0,
                2,
                Some(Decimal::ZERO),
                Some(Decimal::from(3)),
                "1.25".into(),
            )
            .unwrap();
        let before = wbs.clone();
        assert!(
            wbs.apply_definitions(narrowed)
                .unwrap_err()
                .to_string()
                .contains("1.1")
        );
        assert_eq!(wbs, before);
        let tree = NodeBuilder::new(WorkPackageSeed::new(code("1"), vec!["9".into()]))
            .child(NodeBuilder::new(WorkPackageSeed::new(
                code("1.1"),
                vec!["2.345".into()],
            )))
            .build();
        let mut imported = WorkBreakdownStructure::new(tree, vec!["Amount".into()]).unwrap();
        imported.reconcile_definitions(definitions).unwrap();
        assert_eq!(imported.attribute(&code("1"), "Amount"), Some("1.25"));
        assert_eq!(imported.attribute(&code("1.1"), "Amount"), Some("2.35"));
    }

    #[test]
    fn package_ids_survive_cloning_and_hierarchy_changes() {
        let mut wbs = sample_wbs();
        let original: HashMap<_, _> = wbs
            .iter()
            .map(|node| (node.content.hierarchy_code.clone(), node.content.id()))
            .collect();
        let unique: HashSet<_> = original.values().copied().collect();
        assert_eq!(unique.len(), original.len());
        assert_eq!(wbs.clone(), wbs);

        let parent = wbs.insert_parent(&code("1.2")).unwrap();
        for (old_code, id) in &original {
            let current = parent.changed_codes.get(old_code).unwrap_or(old_code);
            assert_eq!(wbs.node(current).unwrap().content.id(), *id);
        }
        let inserted_parent = wbs.node(&parent.inserted_code).unwrap().content.id();
        assert!(!unique.contains(&inserted_parent));

        let before_child = wbs.clone();
        let child = wbs.insert_first_child(&code("1")).unwrap();
        for node in before_child.iter() {
            let current = child
                .changed_codes
                .get(&node.content.hierarchy_code)
                .unwrap_or(&node.content.hierarchy_code);
            assert_eq!(wbs.node(current).unwrap().content.id(), node.content.id());
        }
        let inserted_child = wbs.node(&child.inserted_code).unwrap().content.id();
        assert!(!unique.contains(&inserted_child));
        assert_ne!(inserted_child, inserted_parent);
        let before_failure = wbs.clone();
        assert!(wbs.insert_parent(&code("9")).is_err());
        assert_eq!(wbs, before_failure);
    }

    #[test]
    fn inserting_parent_preserves_siblings_and_moves_selected_subtree() {
        let mut wbs = sample_wbs();
        let result = wbs.insert_parent(&code("1.2")).unwrap();
        assert_eq!(result.inserted_code, code("1.2"));
        assert_eq!(
            result.changed_codes,
            HashMap::from([
                (code("1.2"), code("1.2.1")),
                (code("1.2.3"), code("1.2.1.3"))
            ])
        );
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.2.1", "1.2.1.3", "1.4"]);
        assert_eq!(
            wbs.ordered_values(&wbs.node(&code("1.2")).unwrap().content),
            ["", ""]
        );
        assert_eq!(wbs.attribute(&code("1.2.1"), "Name"), Some("Package 1.2"));
        assert_eq!(
            wbs.attribute(&code("1.2.1.3"), "Name"),
            Some("Package 1.2.3")
        );
        assert_eq!(wbs.parent_code(&code("1.2.1")), Some(&code("1.2")));
        assert_eq!(wbs.parent_code(&code("1.4")), Some(&code("1")));
    }

    #[test]
    fn inserting_parent_above_multisegment_root_preserves_tree() {
        let tree = NodeBuilder::new(package("4.8"))
            .child(NodeBuilder::new(package("4.8.2")))
            .build();
        let mut wbs =
            WorkBreakdownStructure::new(tree, vec!["Name".into(), "Details".into()]).unwrap();
        let result = wbs.insert_parent(&code("4.8")).unwrap();
        assert_eq!(result.inserted_code, code("4.8"));
        assert_eq!(result.changed_codes.get(&code("4.8")), Some(&code("4.8.1")));
        assert_eq!(
            result.changed_codes.get(&code("4.8.2")),
            Some(&code("4.8.1.2"))
        );
        assert_eq!(codes(&wbs), ["4.8", "4.8.1", "4.8.1.2"]);
        assert_eq!(wbs.attribute(&code("4.8.1"), "Name"), Some("Package 4.8"));
        assert_eq!(wbs.parent_code(&code("4.8")), None);
    }

    #[test]
    fn inserting_first_child_resolves_collisions_and_preserves_gaps() {
        let mut wbs = sample_wbs();
        let result = wbs.insert_first_child(&code("1")).unwrap();
        assert_eq!(result.inserted_code, code("1.1"));
        assert_eq!(
            result.changed_codes,
            HashMap::from([
                (code("1.1"), code("1.2")),
                (code("1.2"), code("1.3")),
                (code("1.2.3"), code("1.3.3")),
            ])
        );
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.3", "1.3.3", "1.4"]);
        assert_eq!(
            wbs.ordered_values(&wbs.node(&code("1.1")).unwrap().content),
            ["", ""]
        );
        assert_eq!(wbs.attribute(&code("1.2"), "Name"), Some("Package 1.1"));
        assert_eq!(wbs.attribute(&code("1.3.3"), "Name"), Some("Package 1.2.3"));
        assert_eq!(wbs.attribute(&code("1.4"), "Name"), Some("Package 1.4"));
    }

    #[test]
    fn inserting_first_child_handles_leaf_and_sparse_maximum_code() {
        let tree = NodeBuilder::new(package("1"))
            .child(NodeBuilder::new(package("1.4294967295")))
            .build();
        let mut wbs =
            WorkBreakdownStructure::new(tree, vec!["Name".into(), "Details".into()]).unwrap();
        let result = wbs.insert_first_child(&code("1")).unwrap();
        assert!(result.changed_codes.is_empty());
        assert_eq!(codes(&wbs), ["1", "1.1", "1.4294967295"]);
        let result = wbs.insert_first_child(&code("1.4294967295")).unwrap();
        assert_eq!(result.inserted_code, code("1.4294967295.1"));
        assert!(result.changed_codes.is_empty());
    }

    #[test]
    fn inserting_sibling_before_places_package_immediately_before_target() {
        let mut wbs = sample_wbs();

        let result = wbs
            .insert_sibling(&code("1.2"), SiblingPosition::Before)
            .unwrap();

        assert_eq!(result.inserted_code, code("1.2"));
        assert_eq!(
            result.changed_codes,
            HashMap::from([(code("1.2"), code("1.3")), (code("1.2.3"), code("1.3.3")),])
        );
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.3", "1.3.3", "1.4"]);
        assert_eq!(wbs.parent_code(&code("1.2")), Some(&code("1")));
        assert_eq!(wbs.parent_code(&code("1.3")), Some(&code("1")));
        assert_eq!(wbs.parent_code(&code("1.3.3")), Some(&code("1.3")));
    }

    #[test]
    fn inserting_sibling_after_places_package_after_entire_target_subtree() {
        let mut wbs = sample_wbs();

        let result = wbs
            .insert_sibling(&code("1.2"), SiblingPosition::After)
            .unwrap();

        assert_eq!(result.inserted_code, code("1.3"));
        assert!(result.changed_codes.is_empty());
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.2.3", "1.3", "1.4"]);
        assert_eq!(
            wbs.child_codes(&code("1"))
                .unwrap()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            ["1.1", "1.2", "1.3", "1.4"]
        );
        assert_eq!(wbs.parent_code(&code("1.2.3")), Some(&code("1.2")));
        assert_eq!(wbs.parent_code(&code("1.3")), Some(&code("1")));
    }

    #[test]
    fn inserting_sibling_uses_defaults_and_preserves_existing_ids_and_values() {
        let mut wbs = sample_wbs();
        let mut definitions = wbs.definitions().clone();
        definitions.set_yes_no_settings(1, "Yes".into()).unwrap();
        wbs.apply_definitions(definitions).unwrap();
        let original: HashMap<_, _> = wbs
            .iter()
            .map(|node| {
                (
                    node.content.hierarchy_code.clone(),
                    (node.content.id(), node.content.attributes().clone()),
                )
            })
            .collect();

        let result = wbs
            .insert_sibling(&code("1.1"), SiblingPosition::After)
            .unwrap();

        assert_eq!(
            wbs.ordered_values(&wbs.node(&result.inserted_code).unwrap().content),
            ["", "Yes"]
        );
        for (old_code, (id, values)) in &original {
            let current = result.changed_codes.get(old_code).unwrap_or(old_code);
            let node = wbs.node(current).unwrap();
            assert_eq!(node.content.id(), *id);
            assert_eq!(node.content.attributes(), values);
        }
        assert!(
            !original
                .values()
                .any(|(id, _)| *id == wbs.node(&result.inserted_code).unwrap().content.id())
        );
    }

    #[test]
    fn inserting_sibling_uses_sparse_gaps_without_remapping() {
        let sparse = || {
            WorkBreakdownStructure::new(
                NodeBuilder::new(package("1"))
                    .child(NodeBuilder::new(package("1.2")))
                    .child(NodeBuilder::new(package("1.5")))
                    .child(NodeBuilder::new(package("1.9")))
                    .build(),
                vec!["Name".into(), "Details".into()],
            )
            .unwrap()
        };

        let mut before = sparse();
        let result = before
            .insert_sibling(&code("1.5"), SiblingPosition::Before)
            .unwrap();
        assert_eq!(result.inserted_code, code("1.3"));
        assert!(result.changed_codes.is_empty());
        assert_eq!(codes(&before), ["1", "1.2", "1.3", "1.5", "1.9"]);

        let mut after = sparse();
        let result = after
            .insert_sibling(&code("1.5"), SiblingPosition::After)
            .unwrap();
        assert_eq!(result.inserted_code, code("1.6"));
        assert!(result.changed_codes.is_empty());
        assert_eq!(codes(&after), ["1", "1.2", "1.5", "1.6", "1.9"]);
    }

    #[test]
    fn inserting_sibling_remaps_colliding_successor_and_its_descendants() {
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(NodeBuilder::new(package("1.1")))
                .child(NodeBuilder::new(package("1.2")).child(NodeBuilder::new(package("1.2.3"))))
                .child(NodeBuilder::new(package("1.4")))
                .build(),
            vec!["Name".into(), "Details".into()],
        )
        .unwrap();

        let result = wbs
            .insert_sibling(&code("1.1"), SiblingPosition::After)
            .unwrap();

        assert_eq!(result.inserted_code, code("1.2"));
        assert_eq!(
            result.changed_codes,
            HashMap::from([(code("1.2"), code("1.3")), (code("1.2.3"), code("1.3.3")),])
        );
        assert_eq!(codes(&wbs), ["1", "1.1", "1.2", "1.3", "1.3.3", "1.4"]);
        assert_eq!(wbs.attribute(&code("1.3"), "Name"), Some("Package 1.2"));
        assert_eq!(wbs.attribute(&code("1.3.3"), "Name"), Some("Package 1.2.3"));
    }

    #[test]
    fn sibling_root_and_unknown_code_errors_are_atomic() {
        let mut wbs = sample_wbs();
        let before = wbs.clone();

        for position in [SiblingPosition::Before, SiblingPosition::After] {
            assert_eq!(
                wbs.insert_sibling(&code("1"), position),
                Err(InsertionError::InvalidHierarchy(code("1")))
            );
            assert_eq!(wbs, before);
            assert_eq!(
                wbs.insert_sibling(&code("9"), position),
                Err(InsertionError::UnknownCode(code("9")))
            );
            assert_eq!(wbs, before);
        }
    }

    #[test]
    fn sibling_segment_overflow_is_atomic() {
        let tree = NodeBuilder::new(package("1"))
            .child(NodeBuilder::new(package("1.4294967294")))
            .child(NodeBuilder::new(package("1.4294967295")))
            .build();
        let mut wbs =
            WorkBreakdownStructure::new(tree, vec!["Name".into(), "Details".into()]).unwrap();
        let before = wbs.clone();

        assert_eq!(
            wbs.insert_sibling(&code("1.4294967294"), SiblingPosition::After),
            Err(InsertionError::CodeOverflow(code("1")))
        );
        assert_eq!(wbs, before);
        assert_eq!(
            wbs.insert_sibling(&code("1.4294967295"), SiblingPosition::After),
            Err(InsertionError::CodeOverflow(code("1")))
        );
        assert_eq!(wbs, before);
        assert_eq!(
            wbs.insert_sibling(&code("1.4294967295"), SiblingPosition::Before),
            Err(InsertionError::CodeOverflow(code("1")))
        );
        assert_eq!(wbs, before);
    }

    #[test]
    fn insertion_errors_leave_tree_unchanged() {
        let mut wbs = sample_wbs();
        let before = wbs.clone();
        for insert in [
            WorkBreakdownStructure::insert_parent,
            WorkBreakdownStructure::insert_first_child,
        ] {
            assert_eq!(
                insert(&mut wbs, &code("9")),
                Err(InsertionError::UnknownCode(code("9")))
            );
            assert_eq!(wbs, before);
        }
        let invalid = NodeBuilder::new(package("1"))
            .child(NodeBuilder::new(package("1.1")))
            .child(NodeBuilder::new(package("1.1")))
            .build();
        let mut wbs =
            WorkBreakdownStructure::new(invalid, vec!["Name".into(), "Details".into()]).unwrap();
        let before = wbs.clone();
        assert_eq!(
            wbs.insert_first_child(&code("1")),
            Err(InsertionError::InvalidHierarchy(code("1.1")))
        );
        assert_eq!(wbs, before);
    }

    #[test]
    fn child_segment_overflow_is_reported() {
        assert_eq!(
            next_segment(u32::MAX, u32::MAX, &code("1")),
            Err(InsertionError::CodeOverflow(code("1")))
        );
    }

    #[test]
    fn batch_edits_validate_before_mutating_and_preserve_relationships() {
        let code = HierarchyCode::parse("1.1").unwrap();
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1"))
                .child(NodeBuilder::new(package("1.1")))
                .build(),
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();
        let before = wbs.clone();
        for values in [vec![], vec!["A".to_owned()], vec![String::new(); 3]] {
            assert!(matches!(
                wbs.set_attributes(&code, values),
                Err(AttributeValidationError::ValueCount { .. })
            ));
            assert_eq!(wbs, before);
        }
        assert!(matches!(
            wbs.set_attributes(&HierarchyCode::parse("9").unwrap(), vec![String::new(); 2]),
            Err(AttributeValidationError::UnknownCode(_))
        ));
        assert_eq!(wbs, before);
        wbs.set_attributes(&code, vec![String::new(), "  Value  ".to_owned()])
            .unwrap();
        assert_eq!(
            wbs.ordered_values(&wbs.node(&code).unwrap().content),
            ["", "  Value  "]
        );
        assert_eq!(wbs.root().content, before.root().content);
        assert_eq!(wbs.parent_code(&code), before.parent_code(&code));
        assert!(std::ptr::eq(wbs.parent(&code).unwrap(), wbs.root()));
    }

    #[test]
    fn adding_attributes_preserves_values_order_and_tree_relationships() {
        let root = package("1");
        let child = package("1.1");
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(root.clone())
                .child(NodeBuilder::new(child.clone()))
                .build(),
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();
        wbs.add_attribute(" Owner ".to_owned()).unwrap();
        assert_eq!(wbs.attribute_names(), ["Abstract", "Description", "Owner"]);
        assert_eq!(
            wbs.ordered_values(&wbs.root().content),
            ["Package 1", "", ""]
        );
        assert_eq!(
            wbs.ordered_values(&wbs.node(&child.hierarchy_code).unwrap().content),
            ["Package 1.1", "", ""]
        );
        assert_eq!(
            wbs.parent_code(&child.hierarchy_code),
            Some(&root.hierarchy_code)
        );
        assert!(std::ptr::eq(
            wbs.parent(&child.hierarchy_code).unwrap(),
            wbs.root()
        ));
        assert_eq!(
            wbs.child_codes(&root.hierarchy_code),
            Some(vec![&child.hierarchy_code])
        );

        let mut hierarchy_only = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(root.hierarchy_code, vec![])).build(),
            vec![],
        )
        .unwrap();
        hierarchy_only.add_attribute("Cost".to_owned()).unwrap();
        assert_eq!(hierarchy_only.attribute_names(), ["Cost"]);
        assert_eq!(
            hierarchy_only.ordered_values(&hierarchy_only.root().content),
            [""]
        );
    }

    #[test]
    fn editing_attributes_updates_only_the_requested_value_and_allows_clearing() {
        let root = package("1");
        let child = package("1.1");
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(root.clone())
                .child(NodeBuilder::new(child.clone()))
                .build(),
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();
        wbs.set_attribute(
            &child.hierarchy_code,
            "Description",
            "  Details  ".to_owned(),
        )
        .unwrap();
        assert_eq!(
            wbs.ordered_values(&wbs.node(&child.hierarchy_code).unwrap().content),
            ["Package 1.1", "  Details  "]
        );
        assert_eq!(wbs.root().content.hierarchy_code, root.hierarchy_code);
        assert_eq!(wbs.ordered_values(&wbs.root().content), root.attributes);
        assert!(std::ptr::eq(
            wbs.parent(&child.hierarchy_code).unwrap(),
            wbs.root()
        ));
        wbs.set_attribute(&root.hierarchy_code, "Abstract", String::new())
            .unwrap();
        assert_eq!(wbs.attribute(&root.hierarchy_code, "Abstract"), Some(""));
        assert_eq!(
            wbs.attribute(&child.hierarchy_code, "Description"),
            Some("  Details  ")
        );
    }

    #[test]
    fn invalid_attribute_changes_leave_the_wbs_unchanged() {
        let root = package("1");
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(root.clone()).build(),
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();
        let before = wbs.clone();
        assert_eq!(
            wbs.add_attribute(" ".to_owned()),
            Err(AttributeValidationError::EmptyName { index: 2 })
        );
        assert_eq!(wbs, before);
        assert_eq!(
            wbs.add_attribute(" Abstract ".to_owned()),
            Err(AttributeValidationError::DuplicateName(
                "Abstract".to_owned()
            ))
        );
        assert_eq!(wbs, before);
        assert_eq!(
            wbs.set_attribute(&root.hierarchy_code, "Unknown", "value".to_owned()),
            Err(AttributeValidationError::UnknownName("Unknown".to_owned()))
        );
        assert_eq!(wbs, before);
        let unknown = HierarchyCode::parse("9").unwrap();
        assert_eq!(
            wbs.set_attribute(&unknown, "Abstract", "value".to_owned()),
            Err(AttributeValidationError::UnknownCode(unknown))
        );
        assert_eq!(wbs, before);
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
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();

        assert_eq!(wbs.root().content.hierarchy_code, root.hierarchy_code);
        assert_eq!(wbs.ordered_values(&wbs.root().content), root.attributes);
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
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(root.clone()).build(),
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();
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
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();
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

    #[test]
    fn construction_rejects_invalid_names_and_misaligned_child_values() {
        let root = package("1");
        for (names, error) in [
            (
                vec!["".to_owned(), "Description".to_owned()],
                AttributeValidationError::EmptyName { index: 0 },
            ),
            (
                vec!["Owner".to_owned(), "Owner".to_owned()],
                AttributeValidationError::DuplicateName("Owner".to_owned()),
            ),
        ] {
            assert_eq!(
                WorkBreakdownStructure::new(NodeBuilder::new(root.clone()).build(), names),
                Err(error)
            );
        }
        assert_eq!(
            WorkBreakdownStructure::new(
                NodeBuilder::new(root.clone()).build(),
                vec!["Owner".to_owned(), "Owner".to_owned(), String::new()],
            ),
            Err(AttributeValidationError::DuplicateName("Owner".to_owned()))
        );
        let child = WorkPackageSeed::new(HierarchyCode::parse("1.1").unwrap(), vec![]);
        assert_eq!(
            WorkBreakdownStructure::new(
                NodeBuilder::new(root)
                    .child(NodeBuilder::new(child.clone()))
                    .build(),
                vec!["Owner".to_owned(), "Cost".to_owned()],
            ),
            Err(AttributeValidationError::ValueCount {
                code: child.hierarchy_code,
                expected: 2,
                actual: 0,
            })
        );
    }
}
