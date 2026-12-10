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

    let root = HierarchyCode::parse("1")
        .map_err(|error| ImportError::MalformedHierarchyCode(error.value().to_owned()))?;
    if !by_code.contains_key(&root) {
        return Err(ImportError::MissingRoot);
    }

    let mut ids = HashMap::new();
    for candidate in &candidates {
        let id = WorkPackageId(Uuid::new_v4());
        ids.insert(candidate.hierarchy_code.clone(), id);
    }

    let mut work_packages = Vec::with_capacity(candidates.len());
    for candidate in &candidates {
        let parent_id = candidate
            .hierarchy_code
            .parent()
            .map(|parent_code| {
                ids.get(&parent_code)
                    .copied()
                    .ok_or_else(|| ImportError::MissingParent(parent_code.to_string()))
            })
            .transpose()?;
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
    use super::{HierarchyCode, ImportError, WorkPackageCandidate, parse_xls, validate_hierarchy};

    #[test]
    fn hierarchy_validation_accepts_complete_rooted_tree() {
        let candidates = ["1", "2.1", "2.1.1", "2.2"]
            .into_iter()
            .map(|code| WorkPackageCandidate {
                hierarchy_code: HierarchyCode::parse(code).unwrap(),
                abstract_text: format!("Package {code}"),
                description: String::new(),
            })
            .collect();
        let packages = validate_hierarchy(candidates).unwrap();
        assert_eq!(packages.len(), 4);
        assert_eq!(packages[0].hierarchy_code.to_string(), "1");
        assert_eq!(packages[0].children.len(), 2);
    }

    #[test]
    fn hierarchy_validation_rejects_missing_root() {
        let candidates = vec![WorkPackageCandidate {
            hierarchy_code: HierarchyCode::parse("1.1").unwrap(),
            abstract_text: "Child".to_owned(),
            description: String::new(),
        }];
        assert_eq!(
            validate_hierarchy(candidates).unwrap_err(),
            ImportError::MissingRoot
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
            ImportError::MissingParent("1.2".to_owned())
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

    #[test]
    fn parser_rejects_unreadable_workbook_bytes() {
        assert!(matches!(
            parse_xls(b"not an Excel workbook"),
            Err(ImportError::UnreadableWorkbook(_))
        ));
    }

    #[test]
    fn parser_imports_good_workbook() {
        let bytes = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/test_resources/WBS_input_good.xlsx"
        ));
        let workbook = parse_xls(bytes).expect("the sample workbook should import");
        let rows = &workbook.rows;
        assert_eq!(workbook.worksheet_count, 1);
        assert_eq!(rows.len(), 6);
        assert_eq!(
            rows.iter()
                .map(|row| row.hierarchy_code.to_string())
                .collect::<Vec<_>>(),
            ["1", "2.1", "2.1.1", "2.1.2", "2.1.3", "2.2"]
        );
        assert_eq!(rows[0].abstract_text, "My project");
        assert_eq!(rows[0].description, "A great project");
        assert_eq!(rows[1].parent_id, Some(rows[0].id));
        assert_eq!(rows[5].parent_id, Some(rows[0].id));
        for child in &rows[2..5] {
            assert_eq!(child.parent_id, Some(rows[1].id));
        }
        assert_eq!(rows[0].children, [rows[1].id, rows[5].id]);
        assert_eq!(rows[1].children, [rows[2].id, rows[3].id, rows[4].id]);
    }
}
