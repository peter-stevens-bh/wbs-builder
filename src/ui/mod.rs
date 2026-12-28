//! Defines shared shell state, menu identifiers, and user actions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MenuId {
    File,
    Edit,
    View,
    Help,
}

impl MenuId {
    pub(crate) const ALL: [Self; 4] = [Self::File, Self::Edit, Self::View, Self::Help];

    /// Returns the displayed menu label.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Edit => "Edit",
            Self::View => "View",
            Self::Help => "Help",
        }
    }

    /// Returns the menu's position in the menu bar.
    pub(crate) fn index(self) -> usize {
        match self {
            Self::File => 0,
            Self::Edit => 1,
            Self::View => 2,
            Self::Help => 3,
        }
    }

    /// Returns the commands belonging to this menu.
    pub(crate) fn commands(self) -> &'static [CommandId] {
        use CommandId::*;
        match self {
            Self::File => &[New, Open, Import, Save, SaveAs, Export, Close],
            Self::Edit => &[Undo, Redo, Attributes],
            #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
            Self::View => &[ToggleExpanded, ToggleTree],
            #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
            Self::View => &[ToggleTree],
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
    SaveAs,
    Export,
    ExportMarkdown,
    ExportTree,
    ExportMermaid,
    Close,
    Undo,
    Redo,
    Attributes,
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    ToggleExpanded,
    ToggleTree,
    About,
}

impl CommandId {
    /// Returns the displayed command label.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Open => "Open",
            Self::Import => "Import",
            Self::Save => "Save",
            Self::SaveAs => "Save As",
            Self::Export => "Export",
            Self::ExportMarkdown => "Markdown",
            Self::ExportTree => "Tree",
            Self::ExportMermaid => "Mermaid",
            Self::Close => "Close",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Attributes => "Attributes",
            #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
            Self::ToggleExpanded => "Expanded",
            Self::ToggleTree => "Tree view",
            Self::About => "About",
        }
    }

    /// Reports whether this command is implemented and available in general.
    pub(crate) fn enabled(self) -> bool {
        match self {
            Self::New
            | Self::Import
            | Self::About
            | Self::ToggleTree
            | Self::Undo
            | Self::Attributes
            | Self::Open
            | Self::Save
            | Self::SaveAs
            | Self::Export
            | Self::ExportMarkdown
            | Self::ExportTree
            | Self::ExportMermaid
            | Self::Close => true,
            #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
            Self::ToggleExpanded => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusTarget {
    Menu(MenuId),
    Command(CommandId),
    AboutClose,
    AttributesClose,
    AddAttribute,
    #[cfg(target_os = "windows")]
    Window(WindowControl),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ExportLevel {
    #[default]
    Root,
    Export,
    Markdown,
    Tree,
}

#[cfg(target_os = "windows")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowControl {
    Minimize,
    Maximize,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewMode {
    Grid,
    Tree,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ShellState {
    pub(crate) menu: components::stdwidget_menu_bar::State,
    pub(crate) about_open: bool,
    pub(crate) attributes_open: bool,
    pub(crate) view_mode: ViewMode,
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    pub(crate) expanded: bool,
}

impl Default for ShellState {
    fn default() -> Self {
        Self {
            menu: components::stdwidget_menu_bar::State::default(),
            about_open: false,
            attributes_open: false,
            view_mode: ViewMode::Grid,
            #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
            expanded: false,
        }
    }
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
    CloseAttributes,
    Tab(bool),
    FocusEntered(bool),
    FocusLeft,
    ExportBack,
}

pub(crate) const ATTRIBUTE_EDITOR_INPUT_ID: &str = "attribute-editor";

pub(crate) mod components;
pub(crate) mod date_input;
pub(crate) mod date_locale;
pub(crate) mod number_locale;
pub(crate) mod style;
