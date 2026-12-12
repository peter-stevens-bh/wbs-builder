use crate::model::{
    HierarchyCode, WorkBreakdownStructure, WorkPackageData, WorkPackageId, WorkPackageNode,
    WorkPackageRef,
};
use calamine::{Data, Reader, Sheets, open_workbook_auto_from_rs};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::io::Cursor;
use std::rc::Rc;
use tree_struct::NodeBuilder;
use uuid::Uuid;

mod import_error;

pub use import_error::ImportError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageCandidate {
    pub hierarchy_code: HierarchyCode,
    pub abstract_text: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedWorkbook {
    pub worksheet_count: usize,
    pub rows: Vec<WorkPackageRef>,
    pub hierarchy_codes: Vec<HierarchyCode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HierarchyValidationError {
    EmptyList,
    /// The zero-based input index of an empty code.
    InvalidHierarchyCode {
        index: usize,
    },
    DuplicateHierarchyCode(HierarchyCode),
    DuplicateRoot(HierarchyCode),
    MissingParent {
        code: HierarchyCode,
        parent: HierarchyCode,
    },
}

impl fmt::Display for HierarchyValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyList => formatter.write_str("The hierarchy contains no codes."),
            Self::InvalidHierarchyCode { index } => {
                write!(formatter, "Hierarchy code at index {index} is empty.")
            }
            Self::DuplicateHierarchyCode(code) => {
                write!(formatter, "Hierarchy code '{code}' appears more than once.")
            }
            Self::DuplicateRoot(code) => {
                write!(
                    formatter,
                    "Hierarchy code '{code}' is one of multiple roots."
                )
            }
            Self::MissingParent { code, parent } => {
                write!(
                    formatter,
                    "Hierarchy code '{code}' is missing parent code '{parent}'."
                )
            }
        }
    }
}

pub fn parse_xls(bytes: &[u8]) -> Result<ImportedWorkbook, ImportError> {
    let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes))
        .map_err(|error| ImportError::UnreadableWorkbook(error.to_string()))?;
    if !matches!(workbook, Sheets::Xls(_) | Sheets::Xlsx(_)) {
        return Err(ImportError::UnsupportedFile);
    }
    let names = workbook.sheet_names();
    if names.len() != 1 {
        return Err(ImportError::WorksheetCount(names.len()));
    }
    let range = workbook
        .worksheet_range(&names[0])
        .map_err(|error| ImportError::UnreadableWorkbook(error.to_string()))?;

    if range.height() < 2 {
        return Err(ImportError::MissingRequiredColumn);
    }

    let mut candidates = Vec::new();
    for (row_index, row) in range.rows().enumerate().skip(1) {
        if row.len() < 3 {
            return Err(ImportError::MissingRequiredColumn);
        }

        let code_text = match &row[0] {
            Data::Float(value) if value.is_finite() => {
                let rounded = format!("{value:.14}");
                rounded
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_owned()
            }
            cell => cell_text(cell).trim().to_owned(),
        };
        if code_text.is_empty() {
            return Err(ImportError::EmptyRequiredCell(format!(
                "Hierarchy Code at row {}",
                row_index + 1
            )));
        }
        let hierarchy_code = HierarchyCode::parse(&code_text)
            .map_err(|error| ImportError::MalformedHierarchyCode(error.value().to_owned()))?;

        let abstract_text = cell_text(&row[1]).trim().to_owned();
        if abstract_text.is_empty() {
            return Err(ImportError::EmptyRequiredCell(format!(
                "Abstract at row {}",
                row_index + 1
            )));
        }

        let description = cell_text(&row[2]).trim().to_owned();
        candidates.push(WorkPackageCandidate {
            hierarchy_code,
            abstract_text,
            description,
        });
    }

    let wbs = build_work_packages(candidates).map_err(ImportError::InvalidHierarchy)?;
    let rows = legacy_work_packages(&wbs);
    let hierarchy_codes = rows
        .iter()
        .map(|row| row.borrow().hierarchy_code.clone())
        .collect();
    Ok(ImportedWorkbook {
        worksheet_count: names.len(),
        rows,
        hierarchy_codes,
    })
}

fn cell_text(cell: &Data) -> String {
    match cell {
        Data::String(value) | Data::DateTimeIso(value) => value.clone(),
        Data::Float(value) => value.to_string(),
        Data::Int(value) => value.to_string(),
        Data::Bool(value) => value.to_string(),
        Data::Error(_) | Data::Empty => String::new(),
        Data::DateTime(value) => value.to_string(),
        Data::DurationIso(value) => value.clone(),
    }
}
fn build_work_packages(
    candidates: Vec<WorkPackageCandidate>,
) -> Result<WorkBreakdownStructure, Vec<HierarchyValidationError>> {
    if candidates.is_empty() {
        return Err(vec![HierarchyValidationError::EmptyList]);
    }

    let mut candidates: Vec<_> = candidates.into_iter().enumerate().collect();
    candidates.sort_by(|(_, left), (_, right)| left.hierarchy_code.cmp(&right.hierarchy_code));
    let mut builders = Vec::with_capacity(candidates.len());
    let mut child_indices: Vec<Vec<usize>> = Vec::with_capacity(candidates.len());
    let mut by_code: HashMap<HierarchyCode, usize> = HashMap::new();
    let mut orphans = Vec::new();
    let mut errors = Vec::new();

    for (input_index, candidate) in candidates {
        let code = candidate.hierarchy_code;
        if code.is_empty() {
            errors.push(HierarchyValidationError::InvalidHierarchyCode { index: input_index });
            continue;
        }
        if by_code.contains_key(&code) {
            errors.push(HierarchyValidationError::DuplicateHierarchyCode(code));
            continue;
        }

        let parent = code.parent();
        let parent_index = parent
            .as_ref()
            .and_then(|parent_code| by_code.get(parent_code))
            .copied();
        if let Some(parent_index) = parent_index {
            child_indices[parent_index].push(builders.len());
        } else {
            orphans.push((code.clone(), parent));
        }
        by_code.insert(code.clone(), builders.len());
        builders.push(Some(NodeBuilder::new(WorkPackageData {
            id: WorkPackageId(Uuid::new_v4()),
            hierarchy_code: code,
            abstract_text: candidate.abstract_text,
            description: candidate.description,
        })));
        child_indices.push(Vec::new());
    }

    if orphans.len() > 1 {
        let root_depth = orphans
            .iter()
            .map(|(code, _)| code.segments().len())
            .min()
            .expect("multiple orphans have a minimum depth");
        let shortest_count = orphans
            .iter()
            .filter(|(code, _)| code.segments().len() == root_depth)
            .count();
        for (code, parent) in orphans {
            if code.segments().len() == root_depth {
                if shortest_count > 1 {
                    errors.push(HierarchyValidationError::DuplicateRoot(code));
                }
            } else {
                errors.push(HierarchyValidationError::MissingParent {
                    code,
                    parent: parent.expect("a longer orphan has a parent code"),
                });
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    // Children follow their parents in numeric preorder, so assemble builders bottom-up.
    for index in (0..builders.len()).rev() {
        let children = child_indices[index]
            .iter()
            .map(|&child| builders[child].take().expect("each child has one parent"))
            .collect();
        builders[index]
            .as_mut()
            .expect("parent builder is not yet attached")
            .children = children;
    }
    let root = builders[0].take().expect("a valid hierarchy has one root");
    Ok(WorkBreakdownStructure::new(root.build()))
}

// Keep existing import consumers working until application storage migrates to the WBS.
fn legacy_work_packages(wbs: &WorkBreakdownStructure) -> Vec<WorkPackageRef> {
    let mut rows: Vec<WorkPackageRef> = Vec::new();
    let mut by_id = HashMap::new();
    for node in wbs.iter() {
        let parent_id = node.parent().map(|parent| parent.content.id);
        let parent = parent_id
            .map(|id| Rc::clone(&rows[*by_id.get(&id).expect("preorder visits parents first")]));
        let row = Rc::new(RefCell::new(WorkPackageNode {
            content: node.content.clone(),
            parent_id,
            child_ids: node
                .children()
                .iter()
                .map(|child| child.content.id)
                .collect(),
            parent: parent.as_ref().map(Rc::downgrade),
            children: Vec::new(),
        }));
        if let Some(parent) = parent {
            parent.borrow_mut().children.push(Rc::clone(&row));
        }
        by_id.insert(node.content.id, rows.len());
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::{
        HierarchyCode, HierarchyValidationError, WorkPackageCandidate, build_work_packages,
        legacy_work_packages,
    };
    use std::rc::Rc;

    fn codes(values: &[&str]) -> Vec<HierarchyCode> {
        values
            .iter()
            .map(|value| HierarchyCode::parse(value).unwrap())
            .collect()
    }

    fn candidates(values: &[&str]) -> Vec<WorkPackageCandidate> {
        codes(values)
            .into_iter()
            .map(|hierarchy_code| WorkPackageCandidate {
                abstract_text: format!("Package {hierarchy_code}"),
                hierarchy_code,
                description: String::new(),
            })
            .collect()
    }

    #[test]
    fn hierarchy_validation_accepts_the_specified_tree() {
        // first test case: a simple hierarchy
        let input = codes(&[
            "1.2.3", "1.1.2", "1", "1.2.1", "1.1", "1.2", "1.1.1", "1.2.2",
        ]);

        let candidates = input
            .into_iter()
            .map(|code| WorkPackageCandidate {
                abstract_text: format!("Package {code}"),
                hierarchy_code: code,
                description: String::new(),
            })
            .collect();
        let wbs = build_work_packages(candidates).unwrap();
        let tree_nodes: Vec<_> = wbs.iter().collect();
        assert_eq!(
            tree_nodes
                .iter()
                .map(|node| node.content.hierarchy_code.to_string())
                .collect::<Vec<_>>(),
            [
                "1", "1.1", "1.1.1", "1.1.2", "1.2", "1.2.1", "1.2.2", "1.2.3"
            ]
        );
        assert!(std::ptr::eq(tree_nodes[2].parent().unwrap(), tree_nodes[1]));
        assert_eq!(
            wbs.child_ids(tree_nodes[4].content.id),
            Some(vec![
                tree_nodes[5].content.id,
                tree_nodes[6].content.id,
                tree_nodes[7].content.id
            ])
        );
        let nodes = legacy_work_packages(&wbs);
        let packages: Vec<_> = nodes.iter().map(|node| node.borrow()).collect();
        assert_eq!(
            packages
                .iter()
                .map(|package| package.hierarchy_code.to_string())
                .collect::<Vec<_>>(),
            [
                "1", "1.1", "1.1.1", "1.1.2", "1.2", "1.2.1", "1.2.2", "1.2.3"
            ]
        );
        assert_eq!(packages[0].parent_id, None);
        assert_eq!(packages[0].child_ids, [packages[1].id, packages[4].id]);
        assert_eq!(packages[1].parent_id, Some(packages[0].id));
        assert_eq!(packages[1].child_ids, [packages[2].id, packages[3].id]);
        assert_eq!(packages[4].parent_id, Some(packages[0].id));
        assert_eq!(
            packages[4].child_ids,
            [packages[5].id, packages[6].id, packages[7].id]
        );
        for index in [2, 3] {
            assert_eq!(packages[index].parent_id, Some(packages[1].id));
        }
        for index in [5, 6, 7] {
            assert_eq!(packages[index].parent_id, Some(packages[4].id));
        }
        assert!(packages[0].parent.is_none());
        assert!(Rc::ptr_eq(&packages[0].children[0], &nodes[1]));
        assert!(Rc::ptr_eq(&packages[0].children[1], &nodes[4]));
        assert!(Rc::ptr_eq(
            &packages[2].parent.as_ref().unwrap().upgrade().unwrap(),
            &nodes[1]
        ));
        assert!(Rc::ptr_eq(&packages[1].children[0], &nodes[2]));
    }

    #[test]
    fn hierarchy_validation_accepts_multisegment_root() {
        let input = codes(&["1.2.1.1", "1.2.2", "1.2", "1.2.1", "1.2.10"]);
        let candidates = input
            .into_iter()
            .map(|hierarchy_code| WorkPackageCandidate {
                hierarchy_code,
                abstract_text: String::new(),
                description: String::new(),
            })
            .collect();
        let wbs = build_work_packages(candidates).unwrap();
        assert!(wbs.root().parent().is_none());
        assert_eq!(wbs.root().children().len(), 3);
        let nodes = legacy_work_packages(&wbs);
        let packages: Vec<_> = nodes.iter().map(|node| node.borrow()).collect();
        assert_eq!(packages.len(), 5);
        assert_eq!(packages[0].hierarchy_code.to_string(), "1.2");
        assert_eq!(packages[0].parent_id, None);
        assert_eq!(
            packages[0].child_ids,
            [packages[1].id, packages[3].id, packages[4].id]
        );
        assert_eq!(packages[1].parent_id, Some(packages[0].id));
        assert_eq!(packages[2].parent_id, Some(packages[1].id));
        assert_eq!(packages[3].parent_id, Some(packages[0].id));
        assert_eq!(packages[4].parent_id, Some(packages[0].id));
        assert_eq!(
            packages
                .iter()
                .map(|package| package.hierarchy_code.to_string())
                .collect::<Vec<_>>(),
            ["1.2", "1.2.1", "1.2.1.1", "1.2.2", "1.2.10"]
        );
    }

    #[test]
    fn hierarchy_validation_accepts_single_node_at_any_depth() {
        let input = codes(&["1.1"]);

        let wbs = build_work_packages(vec![WorkPackageCandidate {
            hierarchy_code: input[0].clone(),
            abstract_text: String::new(),
            description: String::new(),
        }])
        .unwrap();
        assert_eq!(wbs.iter().count(), 1);
        assert!(wbs.root().children().is_empty());
        let packages = legacy_work_packages(&wbs);
        assert_eq!(packages.len(), 1);
        let package = packages[0].borrow();
        assert_eq!(package.parent_id, None);
        assert!(package.parent.is_none());
        assert!(package.child_ids.is_empty());
        assert!(package.children.is_empty());
    }

    #[test]
    fn parent_and_children_share_nodes_without_ownership_cycles() {
        let wbs = build_work_packages(candidates(&["1.1.1", "1", "1.1"])).unwrap();
        let nodes = legacy_work_packages(&wbs);
        let root = Rc::downgrade(&nodes[0]);
        let child = Rc::clone(&nodes[1]);
        child.borrow_mut().abstract_text = "Updated".to_owned();
        assert_eq!(
            nodes[0].borrow().children[0].borrow().abstract_text,
            "Updated"
        );
        assert!(Rc::ptr_eq(
            &child.borrow().parent.as_ref().unwrap().upgrade().unwrap(),
            &nodes[0]
        ));
        drop(nodes);
        assert!(root.upgrade().is_none());
        assert!(child.borrow().parent.as_ref().unwrap().upgrade().is_none());
        assert_eq!(
            child.borrow().children[0]
                .borrow()
                .hierarchy_code
                .to_string(),
            "1.1.1"
        );
    }

    #[test]
    fn build_rejects_empty_list_and_empty_codes() {
        assert_eq!(
            build_work_packages(vec![]),
            Err(vec![HierarchyValidationError::EmptyList])
        );
        let mut input = candidates(&["1"]);
        input.push(WorkPackageCandidate {
            hierarchy_code: HierarchyCode::default(),
            abstract_text: String::new(),
            description: String::new(),
        });
        assert_eq!(
            build_work_packages(input),
            Err(vec![HierarchyValidationError::InvalidHierarchyCode {
                index: 1
            }])
        );
    }

    #[test]
    fn build_reports_duplicates_and_missing_parents() {
        assert_eq!(
            build_work_packages(candidates(&["1.2.3", "2.1", "1", "1", "1.2.3"])),
            Err(vec![
                HierarchyValidationError::DuplicateHierarchyCode(codes(&["1"])[0].clone()),
                HierarchyValidationError::DuplicateHierarchyCode(codes(&["1.2.3"])[0].clone()),
                HierarchyValidationError::MissingParent {
                    code: codes(&["1.2.3"])[0].clone(),
                    parent: codes(&["1.2"])[0].clone(),
                },
                HierarchyValidationError::MissingParent {
                    code: codes(&["2.1"])[0].clone(),
                    parent: codes(&["2"])[0].clone(),
                },
            ])
        );
    }

    #[test]
    fn build_reports_duplicate_roots_and_other_orphans() {
        assert_eq!(
            build_work_packages(candidates(&["2.1.1", "1.3", "1.2.1", "1.2"])),
            Err(vec![
                HierarchyValidationError::DuplicateRoot(codes(&["1.2"])[0].clone()),
                HierarchyValidationError::DuplicateRoot(codes(&["1.3"])[0].clone()),
                HierarchyValidationError::MissingParent {
                    code: codes(&["2.1.1"])[0].clone(),
                    parent: codes(&["2.1"])[0].clone(),
                },
            ])
        );
    }
}
