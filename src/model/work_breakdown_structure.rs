use super::{HierarchyCode, WorkPackageData};
use std::collections::HashSet;
use std::fmt;
use tree_struct::{IterDFS, Node, NodeBuilder, Tree};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeValidationError {
    EmptyName {
        index: usize,
    },
    DuplicateName(String),
    UnknownName(String),
    UnknownCode(HierarchyCode),
    ValueCount {
        code: HierarchyCode,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for AttributeValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName { index } => {
                write!(formatter, "Attribute name at index {index} is empty.")
            }
            Self::DuplicateName(name) => {
                write!(formatter, "Attribute name '{name}' appears more than once.")
            }
            Self::UnknownName(name) => write!(formatter, "Attribute '{name}' does not exist."),
            Self::UnknownCode(code) => write!(formatter, "Work package '{code}' does not exist."),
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
pub struct WorkBreakdownStructure {
    attribute_names: Vec<String>,
    tree: Tree<WorkPackageData>,
}

impl WorkBreakdownStructure {
    pub fn new(
        tree: Tree<WorkPackageData>,
        attribute_names: Vec<String>,
    ) -> Result<Self, AttributeValidationError> {
        Self::validate_attribute_names(&attribute_names)?;
        Self::validate_attribute_counts(&tree, attribute_names.len())?;
        Ok(Self {
            attribute_names,
            tree,
        })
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
        tree: &Tree<WorkPackageData>,
        expected: usize,
    ) -> Result<(), AttributeValidationError> {
        for node in tree.iter_dfs() {
            let actual = node.content.attributes().len();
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

    pub fn attribute_names(&self) -> &[String] {
        &self.attribute_names
    }

    pub fn add_attribute(&mut self, name: String) -> Result<(), AttributeValidationError> {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return Err(AttributeValidationError::EmptyName {
                index: self.attribute_names.len(),
            });
        }
        if self.attribute_names.contains(&name) {
            return Err(AttributeValidationError::DuplicateName(name));
        }
        self.update_packages(|package| package.attributes.push(String::new()));
        self.attribute_names.push(name);
        Ok(())
    }

    pub fn set_attribute(
        &mut self,
        code: &HierarchyCode,
        name: &str,
        value: String,
    ) -> Result<(), AttributeValidationError> {
        let index = self
            .attribute_names
            .iter()
            .position(|attribute| attribute == name)
            .ok_or_else(|| AttributeValidationError::UnknownName(name.to_owned()))?;
        if self.node(code).is_none() {
            return Err(AttributeValidationError::UnknownCode(code.clone()));
        }
        self.update_packages(|package| {
            if &package.hierarchy_code == code {
                package.attributes[index] = value.clone();
            }
        });
        Ok(())
    }

    pub fn set_attributes(
        &mut self,
        code: &HierarchyCode,
        values: Vec<String>,
    ) -> Result<(), AttributeValidationError> {
        if self.node(code).is_none() {
            return Err(AttributeValidationError::UnknownCode(code.clone()));
        }
        if values.len() != self.attribute_names.len() {
            return Err(AttributeValidationError::ValueCount {
                code: code.clone(),
                expected: self.attribute_names.len(),
                actual: values.len(),
            });
        }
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

    pub fn attribute(&self, code: &HierarchyCode, name: &str) -> Option<&str> {
        let index = self
            .attribute_names
            .iter()
            .position(|attribute| attribute == name)?;
        self.node(code)?
            .content
            .attributes()
            .get(index)
            .map(String::as_str)
    }

    pub fn root(&self) -> &Node<WorkPackageData> {
        self.tree.root()
    }

    /// Traverse in preorder, preserving the tree's sibling order.
    pub fn iter(&self) -> IterDFS<'_, WorkPackageData> {
        self.tree.iter_dfs()
    }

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

    pub fn parent_code(&self, code: &HierarchyCode) -> Option<&HierarchyCode> {
        self.parent(code)
            .map(|parent| &parent.content.hierarchy_code)
    }

    pub fn child_codes(&self, code: &HierarchyCode) -> Option<Vec<&HierarchyCode>> {
        Some(
            self.children(code)?
                .iter()
                .map(|child| &child.content.hierarchy_code)
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_struct::NodeBuilder;

    fn package(code: &str) -> WorkPackageData {
        WorkPackageData::new(
            HierarchyCode::parse(code).unwrap(),
            vec![format!("Package {code}"), String::new()],
        )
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
            wbs.node(&code).unwrap().content.attributes(),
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
        assert_eq!(wbs.root().content.attributes(), ["Package 1", "", ""]);
        assert_eq!(
            wbs.node(&child.hierarchy_code)
                .unwrap()
                .content
                .attributes(),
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
            NodeBuilder::new(WorkPackageData::new(root.hierarchy_code, vec![])).build(),
            vec![],
        )
        .unwrap();
        hierarchy_only.add_attribute("Cost".to_owned()).unwrap();
        assert_eq!(hierarchy_only.attribute_names(), ["Cost"]);
        assert_eq!(hierarchy_only.root().content.attributes(), [""]);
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
            wbs.node(&child.hierarchy_code)
                .unwrap()
                .content
                .attributes(),
            ["Package 1.1", "  Details  "]
        );
        assert_eq!(wbs.root().content, root);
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

        assert_eq!(wbs.root().content, root);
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
        let child = WorkPackageData::new(HierarchyCode::parse("1.1").unwrap(), vec![]);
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
