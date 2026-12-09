use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    UnsupportedFile,
    UnreadableWorkbook(String),
    WorksheetCount(usize),
    MissingRequiredColumn,
    EmptyRequiredCell(String),
    MalformedHierarchyCode(String),
    MissingRoot,
    MissingParent(String),
    DuplicateHierarchyCode(String),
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
            Self::MissingRequiredColumn => formatter.write_str(
                "The worksheet must contain Hierarchy Code, Abstract, and Description columns.",
            ),
            Self::EmptyRequiredCell(column) => {
                write!(formatter, "{column} contains an empty required value.")
            }
            Self::MalformedHierarchyCode(code) => write!(
                formatter,
                "Hierarchy code '{code}' is malformed. Use positive dot-separated numbers such as 1.2."
            ),
            Self::MissingRoot => formatter.write_str("The hierarchy is missing root code 1."),
            Self::MissingParent(code) => write!(
                formatter,
                "Hierarchy code '{code}' has a missing parent code."
            ),
            Self::DuplicateHierarchyCode(code) => {
                write!(formatter, "Hierarchy code '{code}' appears more than once.")
            }
        }
    }
}
