//! Defines errors reported when importing a workbook.

use std::fmt;

use super::HierarchyValidationError;
use crate::model::AttributeValidationError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    UnsupportedFile,
    UnreadableWorkbook(String),
    WorksheetCount(usize),
    MissingRequiredColumn,
    BlankColumnHeader {
        column: usize,
    },
    DuplicateColumnHeader(String),
    SpreadsheetCellError {
        row: usize,
        column: usize,
        reason: String,
    },
    InvalidAttributes(AttributeValidationError),
    EmptyRequiredCell(String),
    MalformedHierarchyCode(String),
    InvalidHierarchy(Vec<HierarchyValidationError>),
}

impl fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFile => {
                formatter.write_str("Unsupported file. Select an .xls or .xlsx workbook.")
            }
            Self::UnreadableWorkbook(reason) => {
                write!(formatter, "The workbook could not be read: {reason}.")
            }
            Self::WorksheetCount(count) => write!(
                formatter,
                "The workbook has {count} worksheets. Select a workbook with exactly one worksheet."
            ),
            Self::MissingRequiredColumn => {
                formatter.write_str("The worksheet must contain a Hierarchy Code column (or Code).")
            }
            Self::BlankColumnHeader { column } => {
                write!(formatter, "Column {column} has an empty header.")
            }
            Self::DuplicateColumnHeader(name) => {
                write!(formatter, "Column header '{name}' appears more than once.")
            }
            Self::SpreadsheetCellError {
                row,
                column,
                reason,
            } => write!(
                formatter,
                "Cell at row {row}, column {column} contains a spreadsheet error: {reason}."
            ),
            Self::InvalidAttributes(error) => write!(formatter, "{error}"),
            Self::EmptyRequiredCell(column) => {
                write!(formatter, "{column} contains an empty required value.")
            }
            Self::MalformedHierarchyCode(code) => write!(
                formatter,
                "Hierarchy code '{code}' is malformed. Use positive dot-separated numbers such as 1.2."
            ),
            Self::InvalidHierarchy(errors) => {
                for (index, error) in errors.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(" ")?;
                    }
                    write!(formatter, "{error}")?;
                }
                Ok(())
            }
        }
    }
}
