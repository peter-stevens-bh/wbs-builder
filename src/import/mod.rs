use crate::model::{HierarchyCode, WorkPackageData, WorkPackageId};
use calamine::{Data, Reader, Sheets, open_workbook_auto_from_rs};
use std::collections::HashMap;
use std::fmt;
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

    let codes: Vec<_> = candidates
        .iter()
        .map(|candidate| candidate.hierarchy_code.clone())
        .collect();
    let reversed_codes = validate_hierarchy(&codes).map_err(ImportError::InvalidHierarchy)?;
    let rows = build_work_packages(candidates, reversed_codes);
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

/// Validate the codes and return reverse preorder, using numeric segment order for siblings.
pub fn validate_hierarchy(
    codes: &[HierarchyCode],
) -> Result<Vec<HierarchyCode>, Vec<HierarchyValidationError>> {
    if codes.is_empty() {
        return Err(vec![HierarchyValidationError::EmptyList]);
    }

    let mut errors = Vec::new();
    let mut by_code = HashMap::new();
    let mut unique = Vec::new();
    for (index, code) in codes.iter().enumerate() {
        if code.is_empty() {
            errors.push(HierarchyValidationError::InvalidHierarchyCode { index });
        } else if by_code.insert(code.clone(), ()).is_some() {
            errors.push(HierarchyValidationError::DuplicateHierarchyCode(
                code.clone(),
            ));
        } else {
            unique.push(code);
        }
    }

    let orphans: Vec<_> = unique
        .iter()
        .filter(|code| {
            code.parent()
                .is_none_or(|parent| !by_code.contains_key(&parent))
        })
        .copied()
        .collect();
    let root_depth = orphans.iter().map(|code| code.segments().len()).min();
    let shortest_count = orphans
        .iter()
        .filter(|code| Some(code.segments().len()) == root_depth)
        .count();
    if orphans.len() > 1 {
        for code in orphans {
            if Some(code.segments().len()) == root_depth {
                if shortest_count > 1 {
                    errors.push(HierarchyValidationError::DuplicateRoot(code.clone()));
                }
            } else {
                errors.push(HierarchyValidationError::MissingParent {
                    code: code.clone(),
                    parent: code.parent().expect("a longer orphan has a parent code"),
                });
            }
        }
    }

    if errors.is_empty() {
        let mut reversed: Vec<_> = unique.into_iter().cloned().collect();
        reversed.sort_unstable_by(|left, right| right.cmp(left));
        Ok(reversed)
    } else {
        Err(errors)
    }
}

fn build_work_packages(
    candidates: Vec<WorkPackageCandidate>,
    reversed_codes: Vec<HierarchyCode>,
) -> Vec<WorkPackageData> {
    let root = reversed_codes
        .last()
        .expect("a validated hierarchy has a root")
        .clone();
    let mut candidates: HashMap<_, _> = candidates
        .into_iter()
        .map(|candidate| {
            (
                candidate.hierarchy_code.clone(),
                (WorkPackageId(Uuid::new_v4()), candidate),
            )
        })
        .collect();
    let mut children_by_parent: HashMap<HierarchyCode, Vec<WorkPackageId>> = HashMap::new();
    let mut work_packages = Vec::with_capacity(reversed_codes.len());

    for code in reversed_codes {
        let (id, candidate) = candidates
            .remove(&code)
            .expect("each validated code has a candidate");
        let parent_id = if code == root {
            None
        } else {
            let parent_code = code
                .parent()
                .expect("a non-root code has more than one segment");
            let parent_id = candidates
                .get(&parent_code)
                .expect("a validated parent follows its children")
                .0;
            children_by_parent.entry(parent_code).or_default().push(id);
            Some(parent_id)
        };
        let mut children = children_by_parent.remove(&code).unwrap_or_default();
        children.reverse();
        work_packages.push(WorkPackageData {
            id,
            hierarchy_code: code,
            abstract_text: candidate.abstract_text,
            description: candidate.description,
            parent_id,
            children,
        });
    }
    work_packages.reverse();
    work_packages
}

#[cfg(test)]
mod tests {
    use super::{
        HierarchyCode, HierarchyValidationError, ImportError, WorkPackageCandidate,
        build_work_packages, validate_hierarchy,
    };

    fn codes(values: &[&str]) -> Vec<HierarchyCode> {
        values
            .iter()
            .map(|value| HierarchyCode::parse(value).unwrap())
            .collect()
    }

    #[test]
    fn hierarchy_validation_accepts_the_specified_tree() {
        // first test case: a simple hierarchy
        let input = codes(&[
            "1.2.3", "1.1.2", "1", "1.2.1", "1.1", "1.2", "1.1.1", "1.2.2",
        ]);
        let reversed = validate_hierarchy(&input).unwrap();
        assert_eq!(
            reversed,
            codes(&[
                "1.2.3", "1.2.2", "1.2.1", "1.2", "1.1.2", "1.1.1", "1.1", "1"
            ])
        );

        let candidates = input
            .into_iter()
            .map(|code| WorkPackageCandidate {
                abstract_text: format!("Package {code}"),
                hierarchy_code: code,
                description: String::new(),
            })
            .collect();
        let packages = build_work_packages(candidates, reversed);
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
        let input = codes(&["1.2.10", "1.2.1.1", "1.2.2", "1.2", "1.2.1"]);
        let reversed = validate_hierarchy(&input).unwrap();
        assert_eq!(
            reversed,
            codes(&["1.2.10", "1.2.2", "1.2.1.1", "1.2.1", "1.2"])
        );
        let candidates = input
            .into_iter()
            .map(|hierarchy_code| WorkPackageCandidate {
                hierarchy_code,
                abstract_text: String::new(),
                description: String::new(),
            })
            .collect();
        let packages = build_work_packages(candidates, reversed);
        assert_eq!(packages.len(), 5);
        assert_eq!(packages[0].hierarchy_code.to_string(), "1.2");
        assert_eq!(packages[0].parent_id, None);
        assert_eq!(
            packages[0].children,
            [packages[1].id, packages[3].id, packages[4].id]
        );
        assert_eq!(packages[1].parent_id, Some(packages[0].id));
        assert_eq!(packages[2].parent_id, Some(packages[1].id));
        assert_eq!(packages[3].parent_id, Some(packages[0].id));
        assert_eq!(packages[4].parent_id, Some(packages[0].id));
    }

    #[test]
    fn hierarchy_validation_accepts_single_node_at_any_depth() {
        let input = codes(&["1.1"]);
        let reversed = validate_hierarchy(&input).unwrap();
        assert_eq!(reversed, input);
        let packages = build_work_packages(
            vec![WorkPackageCandidate {
                hierarchy_code: input[0].clone(),
                abstract_text: String::new(),
                description: String::new(),
            }],
            reversed,
        );
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].parent_id, None);
        assert!(packages[0].children.is_empty());
    }

    #[test]
    fn hierarchy_validation_rejects_empty_list_and_empty_codes() {
        assert_eq!(
            validate_hierarchy(&[]),
            Err(vec![HierarchyValidationError::EmptyList])
        );
        let input = [
            HierarchyCode::default(),
            codes(&["1"])[0].clone(),
            HierarchyCode::default(),
        ];
        assert_eq!(
            validate_hierarchy(&input),
            Err(vec![
                HierarchyValidationError::InvalidHierarchyCode { index: 0 },
                HierarchyValidationError::InvalidHierarchyCode { index: 2 },
            ])
        );
    }

    #[test]
    fn hierarchy_validation_reports_multiple_shortest_roots_and_other_orphans() {
        let input = codes(&["1.2", "1.3", "1.2.1", "2.1.1"]);
        assert_eq!(
            validate_hierarchy(&input),
            Err(vec![
                HierarchyValidationError::DuplicateRoot(input[0].clone()),
                HierarchyValidationError::DuplicateRoot(input[1].clone()),
                HierarchyValidationError::MissingParent {
                    code: input[3].clone(),
                    parent: HierarchyCode::parse("2.1").unwrap(),
                },
            ])
        );
    }

    #[test]
    fn hierarchy_validation_reports_all_duplicates_and_missing_parents() {
        let mut input = codes(&["1", "1", "1.2.3", "2.1", "1.2.3"]);
        input.push(HierarchyCode::default());
        assert_eq!(
            validate_hierarchy(&input),
            Err(vec![
                HierarchyValidationError::DuplicateHierarchyCode(input[1].clone()),
                HierarchyValidationError::DuplicateHierarchyCode(input[4].clone()),
                HierarchyValidationError::InvalidHierarchyCode { index: 5 },
                HierarchyValidationError::MissingParent {
                    code: input[2].clone(),
                    parent: HierarchyCode::parse("1.2").unwrap(),
                },
                HierarchyValidationError::MissingParent {
                    code: input[3].clone(),
                    parent: HierarchyCode::parse("2").unwrap(),
                },
            ])
        );
    }

    #[test]
    fn hierarchy_validation_keeps_the_single_shortest_root() {
        let input = codes(&["1", "1.2.3"]);
        assert_eq!(
            validate_hierarchy(&input),
            Err(vec![HierarchyValidationError::MissingParent {
                code: input[1].clone(),
                parent: HierarchyCode::parse("1.2").unwrap(),
            }])
        );
    }

    #[test]
    fn import_error_displays_each_hierarchy_error() {
        let input = codes(&["1", "1", "1.2.3"]);
        let error = ImportError::InvalidHierarchy(validate_hierarchy(&input).unwrap_err());
        let message = error.to_string();
        assert!(message.contains("Hierarchy code '1' appears more than once."));
        assert!(message.contains("Hierarchy code '1.2.3' is missing parent code '1.2'."));
    }
}
