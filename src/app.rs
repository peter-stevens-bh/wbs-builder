use crate::model::{AttributeDefinitions, EditHistory, HierarchyCode, WorkBreakdownStructure};
use crate::ui::components::stdwidget_attribute_editor as definitions_editor;
use crate::ui::{ImportStatus, ShellState};
use crate::view::wbs_table;
use iced::{Event, Task, window};

mod definitions;
mod editor;
mod events;
mod platform;
mod shell;
mod table;
mod view;
#[cfg(test)]
use shell::reduce;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use shell::tab_exits;

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Event(Event, window::Id),
    View(crate::view::Event),
    FirstFrame,
    OpenImport,
    #[cfg(not(target_arch = "wasm32"))]
    ImportSelected(Result<Vec<u8>, String>),
    PollImport,
    Undo,
    #[cfg(target_os = "windows")]
    MaximizedChanged(bool),
    #[cfg(target_os = "windows")]
    WindowIdentified(Option<window::Id>),
}

#[derive(Debug, Clone)]
pub(crate) enum AttributeTarget {
    Existing {
        code: HierarchyCode,
        name: String,
    },
    Package {
        code: HierarchyCode,
        values: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct AttributeEditor {
    pub(crate) target: AttributeTarget,
    pub(crate) value: String,
}

pub(crate) struct App {
    pub(crate) shell: ShellState,
    frame_seen: bool,
    on_ready: fn(),
    sync_focus: fn(ShellState),
    pub(crate) wbs: Option<WorkBreakdownStructure>,
    pub(crate) definitions: AttributeDefinitions,
    pub(crate) definitions_draft: Option<definitions_editor::State>,
    pub(crate) import_status: ImportStatus,
    pub(crate) import_error: Option<String>,
    pub(crate) attribute_editor: Option<AttributeEditor>,
    pub(crate) attribute_error: Option<String>,
    pub(crate) table: wbs_table::State,
    draft_undo: Vec<String>,
    undo_history: EditHistory,
    #[cfg(target_os = "windows")]
    window_id: Option<window::Id>,
    #[cfg(target_os = "windows")]
    pub(crate) maximized: bool,
}

impl App {
    pub(crate) fn new(on_ready: fn(), sync_focus: fn(ShellState)) -> Self {
        Self {
            shell: ShellState::default(),
            frame_seen: false,
            on_ready,
            sync_focus,
            wbs: None,
            definitions: AttributeDefinitions::default(),
            definitions_draft: None,
            import_status: ImportStatus::Idle,
            import_error: None,
            attribute_editor: None,
            attribute_error: None,
            table: wbs_table::State::default(),
            draft_undo: Vec::new(),
            undo_history: EditHistory::default(),
            #[cfg(target_os = "windows")]
            window_id: None,
            #[cfg(target_os = "windows")]
            maximized: false,
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        if self.shell.attributes_open
            && !matches!(
                &message,
                Message::View(crate::view::Event::Definition(_) | crate::view::Event::Action(_))
                    | Message::Event(..)
                    | Message::Undo
                    | Message::PollImport
                    | Message::FirstFrame
            )
        {
            return Task::none();
        }
        match message {
            Message::View(event) => self.update_view(event),
            Message::Event(event, id) => self.handle_event(event, id),
            Message::Undo if self.shell.attributes_open => Task::none(),
            Message::Undo => self.undo(),
            #[cfg(target_os = "windows")]
            Message::MaximizedChanged(maximized) => {
                self.maximized = maximized;
                Task::none()
            }
            #[cfg(target_os = "windows")]
            Message::WindowIdentified(id) => {
                if id.is_none() {
                    eprintln!("Cannot identify the application window.");
                }
                self.window_id = id;
                Task::none()
            }
            Message::OpenImport => self.open_import(),
            #[cfg(not(target_arch = "wasm32"))]
            Message::ImportSelected(result) => {
                self.apply_import_result(result);
                Task::none()
            }
            Message::PollImport => {
                if let Some(result) = crate::startup::take_import_result() {
                    self.apply_import_result(result);
                }
                Task::none()
            }
            Message::FirstFrame => self.first_frame(),
        }
    }
}

#[cfg(test)]
mod tests;
