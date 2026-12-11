use calamine::{Data, Reader, Sheets, open_workbook_auto_from_rs};
use std::collections::HashMap;
use std::fmt;
use std::io::Cursor;
use uuid::Uuid;

mod hierarchy_code;
pub use hierarchy_code::HierarchyCode;

pub trait WorkPackage {
    fn id(&self) -> WorkPackageId;
    fn hierarchy_code(&self) -> &HierarchyCode;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parent_id(&self) -> Option<WorkPackageId>;
    fn child_ids(&self) -> Vec<WorkPackageId>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkPackageId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkPackageData {
    pub id: WorkPackageId,
    pub hierarchy_code: HierarchyCode,
    pub abstract_text: String,
    pub description: String,
    pub parent_id: Option<WorkPackageId>,
    pub child_ids: Vec<WorkPackageId>,
}

impl WorkPackage for WorkPackageData {
    fn id(&self) -> WorkPackageId {
        self.id
    }

    fn hierarchy_code(&self) -> &HierarchyCode {
        &self.hierarchy_code
    }

    fn name(&self) -> &str {
        &self.abstract_text
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn parent_id(&self) -> Option<WorkPackageId> {
        self.parent_id
    }

    fn child_ids(&self) -> Vec<WorkPackageId> {
        self.child_ids.clone()
    }
}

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
                rounded.trim_end_matches('0').trim_end_matches('.').to_owned()
            }
            cell => cell_text(cell).trim().to_owned(),
        };
        if code_text.is_empty() {
            return Err(ImportError::EmptyRequiredCell(format!(
                "Hierarchy Code at row {}",
                row_index + 1
            )));
        }
        let hierarchy_code = HierarchyCode::parse(&code_text)?;
        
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

    let root = HierarchyCode::parse("1")?;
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

pub trait CFour {
    fn id(&self) -> C4Id;
    fn level(&self) -> &CFourLevel;
    fn picture(&self) -> &CFourPicture;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct C4Id(pub Uuid);

pub enum CFourLevel {
    Component,
    Container,
    Context,
    Code,
}

pub enum CFourPicture {
    Persona,
    System,
    External,
    Relationship,
    Deployment,
    Component,
    Container,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MenuId {
    File,
    Edit,
    View,
    Help,
}

impl MenuId {
    pub(crate) const ALL: [Self; 4] = [Self::File, Self::Edit, Self::View, Self::Help];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Edit => "Edit",
            Self::View => "View",
            Self::Help => "Help",
        }
    }

    pub(crate) fn index(self) -> usize {
        match self {
            Self::File => 0,
            Self::Edit => 1,
            Self::View => 2,
            Self::Help => 3,
        }
    }

    pub(crate) fn commands(self) -> &'static [CommandId] {
        use CommandId::*;
        match self {
            Self::File => &[New, Open, Import, Save],
            Self::Edit => &[Undo, Redo],
            Self::View => &[ResetView],
            Self::Help => &[About],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandId {
    New,
    Open,
    Import,
    Save,
    Undo,
    Redo,
    ResetView,
    About,
}

impl CommandId {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Open => "Open",
            Self::Import => "Import",
            Self::Save => "Save",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::ResetView => "Reset View",
            Self::About => "About",
        }
    }

    pub(crate) fn enabled(self) -> bool {
        matches!(self, Self::Import | Self::About)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusTarget {
    Menu(MenuId),
    Command(CommandId),
    AboutClose,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ShellState {
    pub(crate) open_menu: Option<MenuId>,
    pub(crate) focused_target: Option<FocusTarget>,
    pub(crate) about_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Toggle(MenuId),
    MoveMenu(bool),
    MoveCommand(bool),
    Activate,
    Execute(CommandId),
    Escape,
    Outside,
    CloseAbout,
    Tab(bool),
    FocusEntered(bool),
    FocusLeft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ImportStatus {
    #[default]
    Idle,
    Reading,
    Imported,
    Error,
}

#[cfg(test)]
mod tests {
    use super::{
        HierarchyCode, ImportError, WorkPackageCandidate, WorkPackageId, parse_xls,
        validate_hierarchy,
    };

    #[test]
    fn work_package_ids_compare_by_value() {
        let id = uuid::Uuid::new_v4();
        assert_eq!(WorkPackageId(id), WorkPackageId(id));
        assert_ne!(
            WorkPackageId(uuid::Uuid::new_v4()),
            WorkPackageId(uuid::Uuid::new_v4())
        );
    }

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
