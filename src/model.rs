use serde::{Deserialize, Serialize};
use uuid::Uuid;
pub trait WorkPackage {
    fn id(&self) -> WorkPackageId;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parent_id(&self) -> Option<WorkPackageId>;
    fn children(&self) -> Vec<WorkPackageId>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkPackageId(pub Uuid);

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
            Self::File => &[New, Open, Save],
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
            Self::Save => "Save",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::ResetView => "Reset View",
            Self::About => "About",
        }
    }

    pub(crate) fn enabled(self) -> bool {
        self == Self::About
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

#[derive(Debug, Clone, Copy)]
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

#[cfg(test)]
mod tests {
    use super::WorkPackageId;

    #[test]
    fn work_package_ids_compare_by_value() {
        let id = uuid::Uuid::new_v4();
        assert_eq!(WorkPackageId(id), WorkPackageId(id));
        assert_ne!(
            WorkPackageId(uuid::Uuid::new_v4()),
            WorkPackageId(uuid::Uuid::new_v4())
        );
    }
}
