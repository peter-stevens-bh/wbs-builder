use crate::model::{HierarchyCode, WorkPackageData, WorkPackageId};
use calamine::{Data, Reader, Sheets, open_workbook_auto_from_rs};
use std::collections::HashMap;
use std::io::Cursor;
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
    pub rows: Vec<WorkPackageData>,
    pub hierarchy_codes: Vec<HierarchyCode>,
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

    let rows = validate_hierarchy(candidates)?;
    let hierarchy_codes = rows.iter().map(|row| row.hierarchy_code.clone()).collect();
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

pub fn validate_hierarchy(
    mut candidates: Vec<WorkPackageCandidate>,
) -> Result<Vec<WorkPackageData>, ImportError> {
    if candidates.is_empty() {
        return Err(ImportError::MissingRequiredColumn);
    }
    candidates.sort_by(|left, right| left.hierarchy_code.cmp(&right.hierarchy_code));

    let mut by_code = HashMap::new();
    for candidate in &candidates {
        if by_code
            .insert(candidate.hierarchy_code.clone(), candidate)
            .is_some()
        {
            return Err(ImportError::DuplicateHierarchyCode(
                candidate.hierarchy_code.to_string(),
            ));
        }
    }

    let root_depth = candidates
        .iter()
        .map(|candidate| candidate.hierarchy_code.segments().len())
        .min()
        .expect("non-empty candidates have a minimum depth");
    let roots: Vec<_> = candidates
        .iter()
        .filter(|candidate| candidate.hierarchy_code.segments().len() == root_depth)
        .collect();
    if roots.len() != 1 {
        return Err(ImportError::MultipleRoots(
            roots
                .iter()
                .map(|root| root.hierarchy_code.to_string())
                .collect(),
        ));
    }
    let root = &roots[0].hierarchy_code;

    let mut ids = HashMap::new();
    for candidate in &candidates {
        let id = WorkPackageId(Uuid::new_v4());
        ids.insert(candidate.hierarchy_code.clone(), id);
    }

    let mut work_packages = Vec::with_capacity(candidates.len());
    for candidate in &candidates {
        let parent_id = if &candidate.hierarchy_code == root {
            None
        } else {
            let parent_code = candidate
                .hierarchy_code
                .parent()
                .expect("a non-root code has more than one segment");
            Some(
                ids.get(&parent_code)
                    .copied()
                    .ok_or_else(|| ImportError::MissingParent {
                        code: candidate.hierarchy_code.to_string(),
                        parent: parent_code.to_string(),
                    })?,
            )
        };
        work_packages.push(WorkPackageData {
            id: ids[&candidate.hierarchy_code],
            hierarchy_code: candidate.hierarchy_code.clone(),
            abstract_text: candidate.abstract_text.clone(),
            description: candidate.description.clone(),
            parent_id,
            children: Vec::new(),
        });
    }

    for index in 0..work_packages.len() {
        let parent_id = work_packages[index].parent_id;
        if let Some(parent_id) = parent_id {
            let child_id = work_packages[index].id;
            if let Some(parent) = work_packages
                .iter_mut()
                .find(|package| package.id == parent_id)
            {
                parent.children.push(child_id);
            }
        }
    }

    Ok(work_packages)
}

#[cfg(test)]
mod tests {
    use super::{HierarchyCode, ImportError, WorkPackageCandidate, validate_hierarchy};

    #[test]
    fn hierarchy_validation_accepts_the_specified_tree() {
        let candidates = [
            "1.2.3", "1.1.2", "1", "1.2.1", "1.1", "1.2", "1.1.1", "1.2.2",
        ]
        .into_iter()
        .map(|code| WorkPackageCandidate {
            hierarchy_code: HierarchyCode::parse(code).unwrap(),
            abstract_text: format!("Package {code}"),
            description: String::new(),
        })
        .collect();
        let packages = validate_hierarchy(candidates).unwrap();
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
        assert_eq!(packages[0].children, [packages[1].id, packages[4].id]);
        assert_eq!(packages[1].parent_id, Some(packages[0].id));
        assert_eq!(packages[1].children, [packages[2].id, packages[3].id]);
        assert_eq!(packages[4].parent_id, Some(packages[0].id));
        assert_eq!(
            packages[4].children,
            [packages[5].id, packages[6].id, packages[7].id]
        );
        for index in [2, 3] {
            assert_eq!(packages[index].parent_id, Some(packages[1].id));
        }
        for index in [5, 6, 7] {
            assert_eq!(packages[index].parent_id, Some(packages[4].id));
        }
    }

    #[test]
    fn hierarchy_validation_accepts_multisegment_root() {
        let candidates = ["1.2.1.1", "1.2.2", "1.2", "1.2.1"]
            .into_iter()
            .map(|code| WorkPackageCandidate {
                hierarchy_code: HierarchyCode::parse(code).unwrap(),
                abstract_text: format!("Package {code}"),
                description: String::new(),
            })
            .collect();
        let packages = validate_hierarchy(candidates).unwrap();
        assert_eq!(packages.len(), 4);
        assert_eq!(packages[0].hierarchy_code.to_string(), "1.2");
        assert_eq!(packages[0].parent_id, None);
        assert_eq!(packages[0].children.len(), 2);
        assert_eq!(packages[1].parent_id, Some(packages[0].id));
        assert_eq!(packages[2].parent_id, Some(packages[1].id));
        assert_eq!(packages[3].parent_id, Some(packages[0].id));
    }

    #[test]
    fn hierarchy_validation_accepts_single_node_at_any_depth() {
        let candidates = vec![WorkPackageCandidate {
            hierarchy_code: HierarchyCode::parse("1.1").unwrap(),
            abstract_text: "Child".to_owned(),
            description: String::new(),
        }];
        let packages = validate_hierarchy(candidates).unwrap();
        assert_eq!(packages[0].parent_id, None);
    }

    #[test]
    fn hierarchy_validation_rejects_multiple_shortest_roots() {
        let candidates = ["1.2", "1.3", "1.2.1"]
            .into_iter()
            .map(|code| WorkPackageCandidate {
                hierarchy_code: HierarchyCode::parse(code).unwrap(),
                abstract_text: code.to_owned(),
                description: String::new(),
            })
            .collect();
        assert_eq!(
            validate_hierarchy(candidates).unwrap_err(),
            ImportError::MultipleRoots(vec!["1.2".to_owned(), "1.3".to_owned()])
        );
    }

    #[test]
    fn hierarchy_validation_rejects_missing_parent() {
        let candidates = ["1", "1.2.3"]
            .into_iter()
            .map(|code| WorkPackageCandidate {
                hierarchy_code: HierarchyCode::parse(code).unwrap(),
                abstract_text: format!("Package {code}"),
                description: String::new(),
            })
            .collect();
        assert_eq!(
            validate_hierarchy(candidates).unwrap_err(),
            ImportError::MissingParent {
                code: "1.2.3".to_owned(),
                parent: "1.2".to_owned(),
            }
        );
    }

    #[test]
    fn hierarchy_validation_rejects_disconnected_branch() {
        let candidates = ["1", "2.1"]
            .into_iter()
            .map(|code| WorkPackageCandidate {
                hierarchy_code: HierarchyCode::parse(code).unwrap(),
                abstract_text: code.to_owned(),
                description: String::new(),
            })
            .collect();
        assert_eq!(
            validate_hierarchy(candidates).unwrap_err(),
            ImportError::MissingParent {
                code: "2.1".to_owned(),
                parent: "2".to_owned(),
            }
        );
    }

    #[test]
    fn hierarchy_validation_rejects_duplicate_codes() {
        let candidate = || WorkPackageCandidate {
            hierarchy_code: HierarchyCode::parse("1").unwrap(),
            abstract_text: "Duplicate".to_owned(),
            description: String::new(),
        };
        assert_eq!(
            validate_hierarchy(vec![candidate(), candidate()]).unwrap_err(),
            ImportError::DuplicateHierarchyCode("1".to_owned())
        );
    }
}
