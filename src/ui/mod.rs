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
