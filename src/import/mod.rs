use crate::model::{HierarchyCode, WorkBreakdownStructure, WorkPackageData};
use calamine::{Data, Range, Reader, Sheets, open_workbook_auto_from_rs};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::Cursor;
use tree_struct::{NodeBuilder, Tree};

mod import_error;

pub use import_error::ImportError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageCandidate {
    pub hierarchy_code: HierarchyCode,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedWorkbook {
    pub worksheet_count: usize,
    pub wbs: WorkBreakdownStructure,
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

    let wbs = parse_worksheet(&range)?;
    let hierarchy_codes = wbs
        .iter()
        .map(|node| node.content.hierarchy_code.clone())
        .collect();
    Ok(ImportedWorkbook {
        worksheet_count: names.len(),
        wbs,
        hierarchy_codes,
    })
}

fn parse_worksheet(range: &Range<Data>) -> Result<WorkBreakdownStructure, ImportError> {
    let mut rows = range.rows();
    let header = rows.next().ok_or(ImportError::MissingRequiredColumn)?;
    let (start_row, start_column) = range.start().ok_or(ImportError::MissingRequiredColumn)?;
    let mut seen = HashSet::new();
    let mut code_column = None;
    let mut attribute_columns = Vec::new();
    let mut attribute_names = Vec::new();
    for (index, cell) in header.iter().enumerate() {
        let name = checked_cell_text(
            cell,
            start_row as usize + 1,
            start_column as usize + index + 1,
        )?
        .trim()
        .to_owned();
        if name.is_empty() {
            return Err(ImportError::BlankColumnHeader {
                column: start_column as usize + index + 1,
            });
        }
        if !seen.insert(name.clone()) {
            return Err(ImportError::DuplicateColumnHeader(name));
        }
        if matches!(name.as_str(), "Hierarchy Code" | "Code") {
            if code_column.replace(index).is_some() {
                return Err(ImportError::DuplicateColumnHeader(
                    "Hierarchy Code".to_owned(),
                ));
            }
        } else {
            attribute_columns.push(index);
            attribute_names.push(name);
        }
    }
    let code_column = code_column.ok_or(ImportError::MissingRequiredColumn)?;
    let mut candidates = Vec::new();
    for (row_index, row) in rows.enumerate() {
        let row_number = start_row as usize + row_index + 2;
        let code_cell = &row[code_column];
        let code_text = match code_cell {
            Data::Float(value) if value.is_finite() => {
                let rounded = format!("{value:.14}");
                rounded
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_owned()
            }
            cell => checked_cell_text(cell, row_number, start_column as usize + code_column + 1)?
                .trim()
                .to_owned(),
        };
        if code_text.is_empty() {
            return Err(ImportError::EmptyRequiredCell(format!(
                "Hierarchy Code at row {}",
                row_number
            )));
        }
        let hierarchy_code = HierarchyCode::parse(&code_text)
            .map_err(|error| ImportError::MalformedHierarchyCode(error.value().to_owned()))?;

        let attributes = attribute_columns
            .iter()
            .map(|&column| {
                checked_cell_text(&row[column], row_number, start_column as usize + column + 1)
                    .map(|text| text.trim().to_owned())
            })
            .collect::<Result<Vec<_>, _>>()?;
        candidates.push(WorkPackageCandidate {
            hierarchy_code,
            attributes,
        });
    }

    let tree = build_work_packages(candidates).map_err(ImportError::InvalidHierarchy)?;
    WorkBreakdownStructure::new(tree, attribute_names).map_err(ImportError::InvalidAttributes)
}

fn checked_cell_text(cell: &Data, row: usize, column: usize) -> Result<String, ImportError> {
    Ok(match cell {
        Data::String(value) | Data::DateTimeIso(value) => value.clone(),
        Data::Float(value) => value.to_string(),
        Data::Int(value) => value.to_string(),
        Data::Bool(value) => value.to_string(),
        Data::Error(error) => {
            return Err(ImportError::SpreadsheetCellError {
                row,
                column,
                reason: error.to_string(),
            });
        }
        Data::Empty => String::new(),
        Data::DateTime(value) => value.to_string(),
        Data::DurationIso(value) => value.clone(),
    })
}
fn build_work_packages(
    candidates: Vec<WorkPackageCandidate>,
) -> Result<Tree<WorkPackageData>, Vec<HierarchyValidationError>> {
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
        builders.push(Some(NodeBuilder::new(WorkPackageData::new(
            code,
            candidate.attributes,
        ))));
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
    Ok(root.build())
}

#[cfg(test)]
mod tests {
    use super::{
        HierarchyCode, HierarchyValidationError, ImportError, WorkBreakdownStructure,
        WorkPackageCandidate, parse_worksheet,
    };
    use calamine::{CellErrorType, Data, Range};

    fn worksheet(rows: &[&[Data]]) -> Range<Data> {
        let width = rows.iter().map(|row| row.len()).max().unwrap();
        let mut range = Range::new((0, 0), (rows.len() as u32 - 1, width as u32 - 1));
        for (row_index, row) in rows.iter().enumerate() {
            for (column_index, cell) in row.iter().enumerate() {
                range.set_value((row_index as u32, column_index as u32), cell.clone());
            }
        }
        range
    }

    fn text(value: &str) -> Data {
        Data::String(value.to_owned())
    }

    #[test]
    fn worksheet_import_preserves_custom_columns_and_values_after_sorting() {
        let range = worksheet(&[
            &[
                text(" Owner "),
                text("Hierarchy Code"),
                text("Estimate"),
                text("Approved"),
                text("Abstract"),
            ],
            &[
                text("Child"),
                text("1.1"),
                Data::Float(2.5),
                Data::Bool(true),
                Data::Empty,
            ],
            &[text("Root"), Data::Int(1), Data::Int(10), Data::Bool(false)],
        ]);
        let wbs = parse_worksheet(&range).unwrap();
        assert_eq!(
            wbs.attribute_names(),
            ["Owner", "Estimate", "Approved", "Abstract"]
        );
        let nodes: Vec<_> = wbs.iter().collect();
        assert_eq!(nodes[0].content.hierarchy_code.to_string(), "1");
        assert_eq!(nodes[0].content.attributes(), ["Root", "10", "false", ""]);
        assert_eq!(nodes[1].content.attributes(), ["Child", "2.5", "true", ""]);
        assert_eq!(
            wbs.attribute(&nodes[1].content.hierarchy_code, "Owner"),
            Some("Child")
        );
        assert_eq!(
            wbs.attribute(&nodes[0].content.hierarchy_code, "Abstract"),
            Some("")
        );
        assert!(std::ptr::eq(nodes[1].parent().unwrap(), nodes[0]));
    }

    #[test]
    fn worksheet_import_accepts_only_hierarchy_codes_and_the_legacy_header() {
        for header in ["Hierarchy Code", "Code"] {
            let wbs = parse_worksheet(&worksheet(&[
                &[text(header)],
                &[Data::Float(1.1)],
                &[Data::Int(1)],
            ]))
            .unwrap();
            assert!(wbs.attribute_names().is_empty());
            assert_eq!(wbs.iter().count(), 2);
            assert!(wbs.iter().all(|node| node.content.attributes().is_empty()));
            assert_eq!(wbs.root().content.hierarchy_code.to_string(), "1");
            assert_eq!(
                wbs.root().children()[0].content.hierarchy_code.to_string(),
                "1.1"
            );
        }
    }

    #[test]
    fn worksheet_import_rejects_missing_blank_and_duplicate_headers() {
        for (headers, error) in [
            (vec![text("Owner")], ImportError::MissingRequiredColumn),
            (
                vec![text("Hierarchy Code"), text(" ")],
                ImportError::BlankColumnHeader { column: 2 },
            ),
            (
                vec![text("Hierarchy Code"), text("Owner"), text(" Owner ")],
                ImportError::DuplicateColumnHeader("Owner".to_owned()),
            ),
            (
                vec![text("Code"), text("Code")],
                ImportError::DuplicateColumnHeader("Code".to_owned()),
            ),
            (
                vec![text("Code"), text("Hierarchy Code")],
                ImportError::DuplicateColumnHeader("Hierarchy Code".to_owned()),
            ),
        ] {
            assert_eq!(parse_worksheet(&worksheet(&[&headers])), Err(error));
        }
        assert_eq!(
            parse_worksheet(&Range::empty()),
            Err(ImportError::MissingRequiredColumn)
        );
    }

    #[test]
    fn worksheet_import_still_requires_valid_hierarchy_codes_and_a_root() {
        assert_eq!(
            parse_worksheet(&worksheet(&[&[text("Hierarchy Code")]])),
            Err(ImportError::InvalidHierarchy(vec![
                HierarchyValidationError::EmptyList
            ]))
        );
        assert_eq!(
            parse_worksheet(&worksheet(&[&[text("Hierarchy Code")], &[Data::Empty]])),
            Err(ImportError::EmptyRequiredCell(
                "Hierarchy Code at row 2".to_owned()
            ))
        );
        assert_eq!(
            parse_worksheet(&worksheet(&[&[text("Hierarchy Code")], &[text("invalid")]])),
            Err(ImportError::MalformedHierarchyCode("invalid".to_owned()))
        );
        assert_eq!(
            parse_worksheet(&worksheet(&[
                &[text("Hierarchy Code")],
                &[text("1")],
                &[text("2")]
            ])),
            Err(ImportError::InvalidHierarchy(vec![
                HierarchyValidationError::DuplicateRoot(HierarchyCode::parse("1").unwrap()),
                HierarchyValidationError::DuplicateRoot(HierarchyCode::parse("2").unwrap()),
            ]))
        );
    }

    #[test]
    fn worksheet_import_reports_spreadsheet_errors_instead_of_empty_values() {
        let error_cell = Data::Error(CellErrorType::Div0);
        for (range, row, column) in [
            (
                worksheet(&[&[text("Hierarchy Code"), error_cell.clone()]]),
                1,
                2,
            ),
            (
                worksheet(&[&[text("Hierarchy Code")], &[error_cell.clone()]]),
                2,
                1,
            ),
            (
                worksheet(&[
                    &[text("Hierarchy Code"), text("Cost")],
                    &[text("1"), error_cell],
                ]),
                2,
                2,
            ),
        ] {
            assert!(matches!(
                parse_worksheet(&range),
                Err(ImportError::SpreadsheetCellError { row: actual_row, column: actual_column, .. })
                    if actual_row == row && actual_column == column
            ));
        }
    }

    #[test]
    fn worksheet_errors_use_actual_workbook_coordinates() {
        let mut range = Range::new((3, 2), (4, 3));
        range.set_value((3, 2), text("Owner"));
        range.set_value((3, 3), text("Hierarchy Code"));
        range.set_value((4, 2), text("Root"));
        assert_eq!(
            parse_worksheet(&range),
            Err(ImportError::EmptyRequiredCell(
                "Hierarchy Code at row 5".to_owned()
            ))
        );
    }

    fn build_work_packages(
        candidates: Vec<WorkPackageCandidate>,
    ) -> Result<WorkBreakdownStructure, Vec<HierarchyValidationError>> {
        super::build_work_packages(candidates).map(|tree| {
            WorkBreakdownStructure::new(tree, vec!["Abstract".to_owned(), "Description".to_owned()])
                .unwrap()
        })
    }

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
                attributes: vec![format!("Package {hierarchy_code}"), String::new()],
                hierarchy_code,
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
                attributes: vec![format!("Package {code}"), String::new()],
                hierarchy_code: code,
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
            wbs.child_codes(&tree_nodes[4].content.hierarchy_code),
            Some(vec![
                &tree_nodes[5].content.hierarchy_code,
                &tree_nodes[6].content.hierarchy_code,
                &tree_nodes[7].content.hierarchy_code
            ])
        );
        let codes: Vec<_> = tree_nodes
            .iter()
            .map(|node| &node.content.hierarchy_code)
            .collect();
        assert_eq!(wbs.parent_code(codes[0]), None);
        assert_eq!(wbs.child_codes(codes[0]), Some(vec![codes[1], codes[4]]));
        assert_eq!(wbs.parent_code(codes[1]), Some(codes[0]));
        assert_eq!(wbs.child_codes(codes[1]), Some(vec![codes[2], codes[3]]));
        assert_eq!(wbs.parent_code(codes[4]), Some(codes[0]));
        for index in [2, 3] {
            assert_eq!(wbs.parent_code(codes[index]), Some(codes[1]));
        }
        for index in [5, 6, 7] {
            assert_eq!(wbs.parent_code(codes[index]), Some(codes[4]));
        }
    }

    #[test]
    fn hierarchy_validation_accepts_multisegment_root() {
        let input = codes(&["1.2.1.1", "1.2.2", "1.2", "1.2.1", "1.2.10"]);
        let candidates = input
            .into_iter()
            .map(|hierarchy_code| WorkPackageCandidate {
                hierarchy_code,
                attributes: vec![String::new(), String::new()],
            })
            .collect();
        let wbs = build_work_packages(candidates).unwrap();
        assert!(wbs.root().parent().is_none());
        assert_eq!(wbs.root().children().len(), 3);
        let packages: Vec<_> = wbs.iter().map(|node| &node.content).collect();
        assert_eq!(packages.len(), 5);
        assert_eq!(packages[0].hierarchy_code.to_string(), "1.2");
        assert_eq!(wbs.parent_code(&packages[0].hierarchy_code), None);
        assert_eq!(
            wbs.child_codes(&packages[0].hierarchy_code),
            Some(vec![
                &packages[1].hierarchy_code,
                &packages[3].hierarchy_code,
                &packages[4].hierarchy_code
            ])
        );
        assert_eq!(
            wbs.parent_code(&packages[1].hierarchy_code),
            Some(&packages[0].hierarchy_code)
        );
        assert_eq!(
            wbs.parent_code(&packages[2].hierarchy_code),
            Some(&packages[1].hierarchy_code)
        );
        assert_eq!(
            wbs.parent_code(&packages[3].hierarchy_code),
            Some(&packages[0].hierarchy_code)
        );
        assert_eq!(
            wbs.parent_code(&packages[4].hierarchy_code),
            Some(&packages[0].hierarchy_code)
        );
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
            attributes: vec![String::new(), String::new()],
        }])
        .unwrap();
        assert_eq!(wbs.iter().count(), 1);
        assert!(wbs.root().children().is_empty());
        assert_eq!(wbs.parent_code(&wbs.root().content.hierarchy_code), None);
        assert_eq!(
            wbs.child_codes(&wbs.root().content.hierarchy_code),
            Some(vec![])
        );
    }

    #[test]
    fn parent_and_children_refer_to_the_same_tree_nodes() {
        let wbs = build_work_packages(candidates(&["1.1.1", "1", "1.1"])).unwrap();
        let nodes: Vec<_> = wbs.iter().collect();
        assert!(std::ptr::eq(nodes[1].parent().unwrap(), nodes[0]));
        assert!(std::ptr::eq(nodes[0].children()[0], nodes[1]));
        assert!(std::ptr::eq(nodes[1].children()[0], nodes[2]));
        assert_eq!(
            nodes[1].children()[0].content.hierarchy_code.to_string(),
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
            attributes: vec![String::new(), String::new()],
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
