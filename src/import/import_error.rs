use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    UnsupportedFile,
    UnreadableWorkbook(String),
    WorksheetCount(usize),
    MissingRequiredColumn,
    EmptyRequiredCell(String),
    MalformedHierarchyCode(String),
    MultipleRoots(Vec<String>),
    MissingParent { code: String, parent: String },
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
            Self::MultipleRoots(codes) => write!(
                formatter,
                "The hierarchy must have one shortest root code; found: {}.",
                codes.join(", ")
            ),
            Self::MissingParent { code, parent } => write!(
                formatter,
                "Hierarchy code '{code}' is missing parent code '{parent}'."
            ),
            Self::DuplicateHierarchyCode(code) => {
                write!(formatter, "Hierarchy code '{code}' appears more than once.")
            }
        }
    }
}
