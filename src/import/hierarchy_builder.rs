//! Builds a validated work-package tree from imported hierarchy codes.

use super::{HierarchyValidationError, WorkPackageCandidate};
use crate::model::{HierarchyCode, WorkPackageSeed};
use std::collections::HashMap;
use tree_struct::{NodeBuilder, Tree};

/// Validates imported hierarchy codes and builds their work-package tree.
pub(super) fn build_work_packages(
    candidates: Vec<WorkPackageCandidate>,
) -> Result<Tree<WorkPackageSeed>, Vec<HierarchyValidationError>> {
    if candidates.is_empty() {
        return Err(vec![HierarchyValidationError::EmptyList]);
    }

    let mut candidates: Vec<_> = candidates.into_iter().enumerate().collect();
    candidates.sort_by(|(_, left), (_, right)| left.hierarchy_code.cmp(&right.hierarchy_code));
    let mut builder = HierarchyBuilder::new(candidates.len());
    for (input_index, candidate) in candidates {
        builder.add(input_index, candidate);
    }
    builder.finish()
}

struct HierarchyBuilder {
    builders: Vec<Option<NodeBuilder<WorkPackageSeed>>>,
    child_indices: Vec<Vec<usize>>,
    by_code: HashMap<HierarchyCode, usize>,
    orphans: Vec<(HierarchyCode, Option<HierarchyCode>)>,
    errors: Vec<HierarchyValidationError>,
}

impl HierarchyBuilder {
    fn new(capacity: usize) -> Self {
        Self {
            builders: Vec::with_capacity(capacity),
            child_indices: Vec::with_capacity(capacity),
            by_code: HashMap::new(),
            orphans: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn add(&mut self, input_index: usize, candidate: WorkPackageCandidate) {
        let code = candidate.hierarchy_code;
        if code.is_empty() {
            self.errors
                .push(HierarchyValidationError::InvalidHierarchyCode { index: input_index });
            return;
        }
        if self.by_code.contains_key(&code) {
            self.errors
                .push(HierarchyValidationError::DuplicateHierarchyCode(code));
            return;
        }

        let parent = code.parent();
        let parent_index = parent
            .as_ref()
            .and_then(|parent_code| self.by_code.get(parent_code))
            .copied();
        if let Some(parent_index) = parent_index {
            self.child_indices[parent_index].push(self.builders.len());
        } else {
            self.orphans.push((code.clone(), parent));
        }
        self.by_code.insert(code.clone(), self.builders.len());
        self.builders
            .push(Some(NodeBuilder::new(WorkPackageSeed::new(
                code,
                candidate.attributes,
            ))));
        self.child_indices.push(Vec::new());
    }

    fn finish(mut self) -> Result<Tree<WorkPackageSeed>, Vec<HierarchyValidationError>> {
        self.validate_orphans();
        if !self.errors.is_empty() {
            return Err(self.errors);
        }
        Ok(self.build_tree())
    }

    fn validate_orphans(&mut self) {
        if self.orphans.len() <= 1 {
            return;
        }
        let root_depth = self
            .orphans
            .iter()
            .map(|(code, _)| code.segments().len())
            .min()
            .expect("multiple orphans have a minimum depth");
        let shortest_count = self
            .orphans
            .iter()
            .filter(|(code, _)| code.segments().len() == root_depth)
            .count();
        for (code, parent) in self.orphans.drain(..) {
            if let Some(error) = orphan_error(code, parent, root_depth, shortest_count > 1) {
                self.errors.push(error);
            }
        }
    }

    fn build_tree(mut self) -> Tree<WorkPackageSeed> {
        // Children follow their parents in numeric preorder, so assemble builders bottom-up.
        for index in (0..self.builders.len()).rev() {
            self.attach_children(index);
        }
        let root = self.builders[0]
            .take()
            .expect("a valid hierarchy has one root");
        root.build()
    }

    fn attach_children(&mut self, index: usize) {
        let children = self.child_indices[index]
            .iter()
            .map(|&child| {
                self.builders[child]
                    .take()
                    .expect("each child has one parent")
            })
            .collect();
        self.builders[index]
            .as_mut()
            .expect("parent builder is not yet attached")
            .children = children;
    }
}

fn orphan_error(
    code: HierarchyCode,
    parent: Option<HierarchyCode>,
    root_depth: usize,
    multiple_roots: bool,
) -> Option<HierarchyValidationError> {
    if code.segments().len() == root_depth {
        multiple_roots.then_some(HierarchyValidationError::DuplicateRoot(code))
    } else {
        Some(HierarchyValidationError::MissingParent {
            code,
            parent: parent.expect("a longer orphan has a parent code"),
        })
    }
}
