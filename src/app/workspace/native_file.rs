//! Owns the workspace native-file workflow.

use std::path::{Path, PathBuf};

use iced::Task;
#[cfg(target_arch = "wasm32")]
use wbs_builder_core::persistence::encode;
use wbs_builder_core::persistence::{
    NativeDocument, NativeFileError, NativeFileFormat, ProjectCandidate, decode,
};

use super::{Message, Workspace, WorkspaceState, import::ImportState, import::ImportStatus};
use crate::app::project::ProjectState;
use crate::ui::components::stdwidget_value_editor;
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use crate::ui::{FocusTarget, MenuId, ShellState};

impl WorkspaceState {
    pub(super) fn poll_native_file(&mut self) -> Task<Message> {
        if let Some((request, result)) = crate::startup::take_native_file_result() {
            self.update(Message::NativeFile(Event::PickerCompleted(request, result)))
        } else if let Some((request, completion)) = crate::startup::take_native_save_result() {
            self.update(Message::NativeFile(Event::SaveCompleted(
                request, completion,
            )))
        } else {
            Task::none()
        }
    }

    /// Handles native-file events after the workspace modal guard.
    pub(super) fn update_native_file(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Open => self.start_native_open(),
            Event::New => self.start_new(),
            Event::Close => self.start_native_close(),
            Event::SaveBeforeNew => {
                if self.native_file.save_before_new() {
                    self.start_native_save(SaveIntent::Save)
                } else {
                    Task::none()
                }
            }
            Event::DoNotSaveBeforeNew => {
                if self.native_file.do_not_save_before_new() {
                    crate::ui::components::stdwidget_dialog::focus_first(
                        crate::view::confirm_discard_new::SCOPE,
                    )
                } else {
                    Task::none()
                }
            }
            Event::CancelNew => {
                if self.native_file.cancel_new() {
                    self.restore_file_menu_focus()
                } else {
                    Task::none()
                }
            }
            Event::ConfirmDiscardNew => {
                if self.native_file.confirm_discard_new() {
                    self.install_new()
                } else {
                    Task::none()
                }
            }
            Event::CancelDiscardNew => {
                if self.native_file.cancel_discard_new() {
                    self.restore_file_menu_focus()
                } else {
                    Task::none()
                }
            }
            Event::SaveBeforeClose => {
                if self.native_file.save_before_close() {
                    self.start_native_save(SaveIntent::Save)
                } else {
                    Task::none()
                }
            }
            Event::DoNotSaveBeforeClose => {
                if self.native_file.do_not_save_before_close() {
                    crate::ui::components::stdwidget_dialog::focus_first(
                        crate::view::confirm_discard_close::SCOPE,
                    )
                } else {
                    Task::none()
                }
            }
            Event::CancelClose => {
                if self.native_file.cancel_close() {
                    self.restore_file_menu_focus()
                } else {
                    Task::none()
                }
            }
            Event::ConfirmDiscardClose => {
                if self.native_file.confirm_discard_close() {
                    self.reset_after_close();
                    self.restore_file_menu_focus()
                } else {
                    Task::none()
                }
            }
            Event::CancelDiscardClose => {
                if self.native_file.cancel_discard_close() {
                    self.restore_file_menu_focus()
                } else {
                    Task::none()
                }
            }
            Event::SaveBeforeOpen => {
                if self.native_file.save_before_open() {
                    self.start_native_save(SaveIntent::Save)
                } else {
                    Task::none()
                }
            }
            Event::DoNotSaveBeforeOpen => {
                let Some(request) = self.native_file.do_not_save_before_open() else {
                    return Task::none();
                };
                pick_task(request).map(Message::NativeFile)
            }
            Event::CancelOpen => {
                self.native_file.cancel_open();
                self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
                self.restore_file_menu_focus()
            }
            Event::ContinueOpening => {
                let Some(request) = self.native_file.continue_opening() else {
                    return Task::none();
                };
                pick_task(request).map(Message::NativeFile)
            }
            Event::StopAfterSaving => {
                self.native_file.stop_after_saving();
                self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
                self.restore_file_menu_focus()
            }
            Event::Save => self.start_native_save(SaveIntent::Save),
            Event::SaveAs => self.start_native_save(SaveIntent::SaveAs),
            Event::PickerCompleted(request, result) => self.complete_native_picker(request, result),
            Event::Decoded(request, result) => self.complete_native_decode(request, result),
            Event::SaveCompleted(request, completion) => {
                self.complete_native_save(request, completion)
            }
            Event::SaveFilenameChanged(filename) => {
                self.native_file.set_save_filename(filename);
                Task::none()
            }
            Event::ValidateBrowserSaveAs => {
                self.native_file.validate_browser_save_as();
                Task::none()
            }
            Event::SaveFormatSelected(format) => {
                self.native_file.set_save_format(format);
                Task::none()
            }
            Event::ConfirmBrowserSaveAs => self.confirm_browser_save_as(),
            Event::CancelBrowserSaveAs => {
                if let Some(request) = self.native_file.cancel_browser_save_as() {
                    let _ = request;
                    self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
                    return self.restore_file_menu_focus();
                }
                Task::none()
            }
            Event::CloseError => {
                self.native_file.close_error();
                self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
                (self.sync_focus)(self.shell);
                iced::widget::operation::focus(
                    crate::ui::components::stdwidget_menu_bar::FILE_MENU_ID,
                )
            }
        }
    }

    fn can_open_native_file(&self) -> bool {
        self.import.status != ImportStatus::Reading
            && !self.table.is_dragging()
            && !self.shell.attributes_open
            && !self.shell.about_open
            && self.value_editor.draft.is_none()
            && self.definitions_draft.is_none()
            && !self.native_file.is_active()
            && self.native_file.error().is_none()
    }

    pub(super) fn can_start_new_or_close(&self) -> bool {
        self.import.status != ImportStatus::Reading
            && !self.table.is_dragging()
            && !self.shell.attributes_open
            && !self.shell.about_open
            && !self.modal_editor_open()
            && self.definitions_draft.is_none()
            && !self.native_file.is_active()
            && self.native_file.error().is_none()
    }

    fn start_new(&mut self) -> Task<Message> {
        if !self.can_start_new_or_close() {
            return Task::none();
        }
        if self.value_editor.draft.is_some() && !self.commit_attribute() {
            return Task::none();
        }
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
        (self.sync_focus)(self.shell);
        match self.native_file.start_new() {
            NewStart::InstallNow => self.install_new(),
            NewStart::PromptSave => {
                crate::ui::components::stdwidget_dialog::focus_first(crate::view::dirty_new::SCOPE)
            }
            NewStart::Blocked => Task::none(),
        }
    }

    /// Atomically installs a fresh project while retaining display preferences.
    fn install_new(&mut self) -> Task<Message> {
        let view_mode = self.shell.view_mode;
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        let expanded = self.shell.expanded;

        self.project = ProjectState::new_untitled();
        self.native_file.reset_after_close();
        self.native_file.mark_dirty();
        self.definitions_draft = None;
        self.definition_opener = None;
        self.import.reset_after_close();
        self.value_editor = stdwidget_value_editor::State::default();
        self.attribute_error = None;
        self.dialog_feedback = None;
        self.export.reset();
        self.chart.reset();
        self.table
            .reset(self.project.wbs.as_ref().expect("new project has a WBS"));
        self.shell = ShellState::default();
        self.shell.view_mode = view_mode;
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        {
            self.shell.expanded = expanded;
        }
        self.shell.menu.focused_target = Some(FocusTarget::AddAttribute);
        crate::startup::sync_attribute_editor(false);
        (self.sync_focus)(self.shell);
        iced::widget::operation::focus(crate::view::ADD_ATTRIBUTE_BUTTON_ID)
    }

    fn start_native_close(&mut self) -> Task<Message> {
        if !self.can_start_new_or_close() {
            return Task::none();
        }
        if self.value_editor.draft.is_some() && !self.commit_attribute() {
            return Task::none();
        }
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
        (self.sync_focus)(self.shell);
        match self.native_file.start_close(self.project.has_content()) {
            CloseStart::NoContent => self.restore_file_menu_focus(),
            CloseStart::ClearNow => {
                self.reset_after_close();
                self.restore_file_menu_focus()
            }
            CloseStart::PromptSave => crate::ui::components::stdwidget_dialog::focus_first(
                crate::view::dirty_close::SCOPE,
            ),
        }
    }

    /// Atomically clears project-owned state after an accepted Close.
    pub(crate) fn reset_after_close(&mut self) {
        let view_mode = self.shell.view_mode;
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        let expanded = self.shell.expanded;

        self.project = ProjectState::default();
        self.native_file.reset_after_close();
        self.definitions_draft = None;
        self.definition_opener = None;
        self.import.reset_after_close();
        self.value_editor = stdwidget_value_editor::State::default();
        self.attribute_error = None;
        self.dialog_feedback = None;
        self.export.reset();
        self.table.clear_project();
        self.chart.reset();
        self.shell = ShellState::default();
        self.shell.view_mode = view_mode;
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        {
            self.shell.expanded = expanded;
        }
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
        crate::startup::sync_attribute_editor(false);
        (self.sync_focus)(self.shell);
    }

    fn start_native_open(&mut self) -> Task<Message> {
        if self.value_editor.draft.is_some() && !self.commit_attribute() {
            return Task::none();
        }
        if !self.can_open_native_file() {
            return Task::none();
        }
        let Some(request) = self.native_file.start_open() else {
            return if self.native_file.open_prompt().is_some() {
                self.shell.menu.open_menu = None;
                self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
                (self.sync_focus)(self.shell);
                crate::ui::components::stdwidget_dialog::focus_first(crate::view::dirty_open::SCOPE)
            } else {
                Task::none()
            };
        };
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
        (self.sync_focus)(self.shell);
        pick_task(request).map(Message::NativeFile)
    }

    fn start_native_save(&mut self, intent: SaveIntent) -> Task<Message> {
        if self.value_editor.draft.is_some() && !self.commit_attribute() {
            self.native_file.cancel_open();
            return Task::none();
        }
        if !self.can_open_native_file() {
            return Task::none();
        }
        let Some((request, start)) = self.native_file.start_save(intent) else {
            return Task::none();
        };
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
        (self.sync_focus)(self.shell);
        let document = self.project.native_document();
        match start {
            SaveStart::Existing(association) => {
                save_existing_task(request, association, document).map(Message::NativeFile)
            }
            SaveStart::SelectDestination => {
                #[cfg(target_arch = "wasm32")]
                if !crate::startup::browser_supports_file_system_access() {
                    self.native_file.begin_browser_save_as();
                    return crate::ui::components::stdwidget_dialog::focus_first(
                        crate::view::browser_save_as::SCOPE,
                    );
                }
                let suggested_format = self
                    .native_file
                    .format()
                    .unwrap_or(wbs_builder_core::persistence::NativeFileFormat::Json);
                let suggested_name = self
                    .native_file
                    .display_name()
                    .unwrap_or("project.json")
                    .to_owned();
                save_as_task(request, document, suggested_format, suggested_name)
                    .map(Message::NativeFile)
            }
        }
    }

    fn complete_native_save(&mut self, request: u64, completion: SaveCompletion) -> Task<Message> {
        let Some((completion, replacement_intent)) =
            self.native_file.save_completed(request, completion)
        else {
            return Task::none();
        };
        match replacement_intent {
            Some(ReplacementIntent::Close) => {
                self.reset_after_close();
                return self.restore_file_menu_focus();
            }
            Some(ReplacementIntent::New) => return self.install_new(),
            None => {}
        }
        match completion {
            SaveCompletion::Verified(_) => {
                self.set_dialog_feedback("File saved.");
                if self.native_file.open_prompt().is_some() {
                    crate::ui::components::stdwidget_dialog::focus_first(
                        crate::view::continue_open::SCOPE,
                    )
                } else {
                    Task::none()
                }
            }
            SaveCompletion::HandedOff => {
                self.set_dialog_feedback("Download handed to the browser.");
                self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
                self.restore_file_menu_focus()
            }
            SaveCompletion::Cancelled => {
                self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
                self.restore_file_menu_focus()
            }
            SaveCompletion::Failed(_) => {
                crate::ui::components::stdwidget_dialog::focus_first(crate::view::file_error::SCOPE)
            }
        }
    }

    fn confirm_browser_save_as(&mut self) -> Task<Message> {
        let Some((request, filename, format)) = self.native_file.confirm_browser_save_as() else {
            return Task::none();
        };
        #[cfg(target_arch = "wasm32")]
        {
            blob_save_task(request, self.project.native_document(), filename, format)
                .map(Message::NativeFile)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (request, filename, format);
            Task::none()
        }
    }

    fn complete_native_picker(
        &mut self,
        request: u64,
        result: Result<SelectedFile, NativeFileError>,
    ) -> Task<Message> {
        let Some(result) = self.native_file.picker_completed(request, result) else {
            return Task::none();
        };
        match result {
            Ok(selected) => decode_task(request, selected).map(Message::NativeFile),
            Err(_) if self.native_file.error().is_some() => {
                crate::ui::components::stdwidget_dialog::focus_first(crate::view::file_error::SCOPE)
            }
            Err(_) => Task::none(),
        }
    }

    fn restore_file_menu_focus(&self) -> Task<Message> {
        (self.sync_focus)(self.shell);
        iced::widget::operation::focus(crate::ui::components::stdwidget_menu_bar::FILE_MENU_ID)
    }

    fn complete_native_decode(
        &mut self,
        request: u64,
        result: Result<DecodedDocument, NativeFileError>,
    ) -> Task<Message> {
        if !matches!(self.native_file.phase(), OpenPhase::Decoding)
            || self.native_file.active_request() != Some(request)
        {
            eprintln!("Ignoring stale native-file decode completion {request}.");
            return Task::none();
        }
        let result = result.and_then(|decoded| {
            wbs_builder_core::persistence::validate_document(decoded.document)
                .map(|candidate| OpenCandidate::new(candidate, decoded.path, decoded.format))
        });
        let Some(result) = self.native_file.decode_completed(request, result) else {
            return Task::none();
        };
        match result {
            Ok(opened) => {
                self.install_native_candidate(opened.candidate);
                Task::none()
            }
            Err(_) => {
                crate::ui::components::stdwidget_dialog::focus_first(crate::view::file_error::SCOPE)
            }
        }
    }

    fn install_native_candidate(&mut self, candidate: ProjectCandidate) {
        self.project.replace_native(candidate);
        self.value_editor = stdwidget_value_editor::State::default();
        self.definitions_draft = None;
        self.definition_opener = None;
        self.shell.about_open = false;
        self.shell.attributes_open = false;
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
        self.attribute_error = None;
        self.dialog_feedback = None;
        self.export.reset();
        self.import = ImportState::default();
        self.chart.reset();
        if let Some(wbs) = self.project.wbs.as_ref() {
            self.table.reset(wbs);
        } else {
            self.table.clear_project();
        }
        crate::startup::sync_attribute_editor(false);
        (self.sync_focus)(self.shell);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum OpenPhase {
    #[default]
    Idle,
    Picking,
    Decoding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenPrompt {
    SaveBeforeOpen,
    ContinueAfterSave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClosePrompt {
    SaveBeforeClose,
    ConfirmDiscard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CloseStart {
    NoContent,
    PromptSave,
    ClearNow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NewPrompt {
    SaveBeforeNew,
    ConfirmDiscard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NewStart {
    PromptSave,
    InstallNow,
    Blocked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReplacementIntent {
    Close,
    New,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FileAssociation {
    #[cfg(not(target_arch = "wasm32"))]
    NativePath {
        path: PathBuf,
        format: NativeFileFormat,
    },
    #[cfg(target_arch = "wasm32")]
    BrowserHandle {
        token: String,
        display_name: String,
        format: NativeFileFormat,
    },
}

impl FileAssociation {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn native(path: PathBuf, format: NativeFileFormat) -> Self {
        Self::NativePath { path, format }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn browser(token: String, display_name: String, format: NativeFileFormat) -> Self {
        Self::BrowserHandle {
            token,
            display_name,
            format,
        }
    }

    pub(crate) const fn format(&self) -> NativeFileFormat {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::NativePath { format, .. } => *format,
            #[cfg(target_arch = "wasm32")]
            Self::BrowserHandle { format, .. } => *format,
        }
    }

    pub(crate) fn display_name(&self) -> String {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::NativePath { path, .. } => path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            #[cfg(target_arch = "wasm32")]
            Self::BrowserHandle { display_name, .. } => display_name.clone(),
        }
    }

    fn display_stem(&self) -> Option<String> {
        let stem = match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::NativePath { path, .. } => path.file_stem(),
            #[cfg(target_arch = "wasm32")]
            Self::BrowserHandle { display_name, .. } => Path::new(display_name).file_stem(),
        };

        stem.map(|stem| stem.to_string_lossy().into_owned())
            .filter(|stem| !stem.is_empty())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn path(&self) -> Option<&Path> {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::NativePath { path, .. } => Some(path),
            #[cfg(target_arch = "wasm32")]
            Self::BrowserHandle { .. } => None,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn browser_token(&self) -> Option<&str> {
        match self {
            Self::BrowserHandle { token, .. } => Some(token),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelectedFile {
    pub(crate) bytes: Vec<u8>,
    pub(crate) path: PathBuf,
    pub(crate) format: NativeFileFormat,
}

impl SelectedFile {
    pub(crate) fn new(bytes: Vec<u8>, path: PathBuf, format: NativeFileFormat) -> Self {
        Self {
            bytes,
            path,
            format,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OpenCandidate {
    pub(crate) candidate: ProjectCandidate,
    pub(crate) path: PathBuf,
    pub(crate) format: NativeFileFormat,
    association: Option<FileAssociation>,
}

impl OpenCandidate {
    pub(crate) fn new(
        candidate: ProjectCandidate,
        path: PathBuf,
        format: NativeFileFormat,
    ) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let association = Some(FileAssociation::native(path.clone(), format));
        #[cfg(target_arch = "wasm32")]
        let association = None;
        Self {
            candidate,
            path,
            format,
            association,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DecodedDocument {
    pub(crate) document: NativeDocument,
    pub(crate) path: PathBuf,
    pub(crate) format: NativeFileFormat,
}

#[derive(Clone, Debug)]
pub(crate) enum Event {
    New,
    Open,
    Close,
    SaveBeforeNew,
    DoNotSaveBeforeNew,
    CancelNew,
    ConfirmDiscardNew,
    CancelDiscardNew,
    SaveBeforeOpen,
    DoNotSaveBeforeOpen,
    CancelOpen,
    ContinueOpening,
    StopAfterSaving,
    SaveBeforeClose,
    DoNotSaveBeforeClose,
    CancelClose,
    ConfirmDiscardClose,
    CancelDiscardClose,
    Save,
    SaveAs,
    PickerCompleted(u64, Result<SelectedFile, NativeFileError>),
    Decoded(u64, Result<DecodedDocument, NativeFileError>),
    SaveCompleted(u64, SaveCompletion),
    SaveFilenameChanged(String),
    ValidateBrowserSaveAs,
    SaveFormatSelected(NativeFileFormat),
    ConfirmBrowserSaveAs,
    CancelBrowserSaveAs,
    CloseError,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SaveIntent {
    Save,
    SaveAs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SaveStart {
    Existing(FileAssociation),
    SelectDestination,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SaveCompletion {
    Verified(FileAssociation),
    HandedOff,
    Cancelled,
    Failed(NativeFileError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum SavePhase {
    #[default]
    Idle,
    Selecting,
    Writing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BrowserSaveAs {
    pub(crate) filename: String,
    pub(crate) format: NativeFileFormat,
    pub(crate) error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ErrorOperation {
    Open,
    Save,
}

#[derive(Default)]
pub(crate) struct State {
    phase: OpenPhase,
    save_phase: SavePhase,
    next_request: u64,
    active_request: Option<u64>,
    error: Option<String>,
    error_operation: Option<ErrorOperation>,
    association: Option<FileAssociation>,
    format: Option<NativeFileFormat>,
    display_name: Option<String>,
    dirty: bool,
    open_prompt: Option<OpenPrompt>,
    open_pending_after_save: bool,
    close_prompt: Option<ClosePrompt>,
    new_prompt: Option<NewPrompt>,
    pending_replacement_after_save: Option<ReplacementIntent>,
    browser_save_as: Option<BrowserSaveAs>,
    #[cfg(test)]
    active_save_start: Option<SaveStart>,
}

impl State {
    pub(crate) fn start_new(&mut self) -> NewStart {
        if self.active_request.is_some()
            || self.error.is_some()
            || self.open_prompt.is_some()
            || self.close_prompt.is_some()
            || self.new_prompt.is_some()
            || self.pending_replacement_after_save.is_some()
            || self.browser_save_as.is_some()
        {
            return NewStart::Blocked;
        }
        if self.dirty {
            self.new_prompt = Some(NewPrompt::SaveBeforeNew);
            NewStart::PromptSave
        } else {
            NewStart::InstallNow
        }
    }

    pub(crate) fn save_before_new(&mut self) -> bool {
        if self.new_prompt != Some(NewPrompt::SaveBeforeNew) {
            return false;
        }
        self.new_prompt = None;
        self.pending_replacement_after_save = Some(ReplacementIntent::New);
        true
    }

    pub(crate) fn do_not_save_before_new(&mut self) -> bool {
        if self.new_prompt != Some(NewPrompt::SaveBeforeNew) {
            return false;
        }
        self.new_prompt = Some(NewPrompt::ConfirmDiscard);
        true
    }

    pub(crate) fn cancel_new(&mut self) -> bool {
        if self.new_prompt != Some(NewPrompt::SaveBeforeNew) {
            return false;
        }
        self.new_prompt = None;
        self.pending_replacement_after_save = None;
        true
    }

    pub(crate) fn confirm_discard_new(&mut self) -> bool {
        if self.new_prompt != Some(NewPrompt::ConfirmDiscard) {
            return false;
        }
        self.new_prompt = None;
        self.pending_replacement_after_save = None;
        true
    }

    pub(crate) fn cancel_discard_new(&mut self) -> bool {
        if self.new_prompt != Some(NewPrompt::ConfirmDiscard) {
            return false;
        }
        self.new_prompt = None;
        self.pending_replacement_after_save = None;
        true
    }

    pub(crate) fn start_close(&mut self, has_content: bool) -> CloseStart {
        if !has_content {
            return CloseStart::NoContent;
        }
        if self.dirty {
            self.close_prompt = Some(ClosePrompt::SaveBeforeClose);
            return CloseStart::PromptSave;
        }
        CloseStart::ClearNow
    }

    pub(crate) fn save_before_close(&mut self) -> bool {
        if self.close_prompt != Some(ClosePrompt::SaveBeforeClose) {
            return false;
        }
        self.close_prompt = None;
        self.pending_replacement_after_save = Some(ReplacementIntent::Close);
        true
    }

    pub(crate) fn do_not_save_before_close(&mut self) -> bool {
        if self.close_prompt != Some(ClosePrompt::SaveBeforeClose) {
            return false;
        }
        self.close_prompt = Some(ClosePrompt::ConfirmDiscard);
        true
    }

    pub(crate) fn cancel_close(&mut self) -> bool {
        if self.close_prompt != Some(ClosePrompt::SaveBeforeClose) {
            return false;
        }
        self.close_prompt = None;
        self.pending_replacement_after_save = None;
        true
    }

    pub(crate) fn confirm_discard_close(&mut self) -> bool {
        if self.close_prompt != Some(ClosePrompt::ConfirmDiscard) {
            return false;
        }
        self.close_prompt = None;
        self.pending_replacement_after_save = None;
        true
    }

    pub(crate) fn cancel_discard_close(&mut self) -> bool {
        if self.close_prompt != Some(ClosePrompt::ConfirmDiscard) {
            return false;
        }
        self.close_prompt = None;
        self.pending_replacement_after_save = None;
        true
    }

    pub(crate) fn start_open(&mut self) -> Option<u64> {
        if self.active_request.is_some()
            || self.error.is_some()
            || self.open_prompt.is_some()
            || self.close_prompt.is_some()
            || self.new_prompt.is_some()
            || self.pending_replacement_after_save.is_some()
            || self.browser_save_as.is_some()
        {
            return None;
        }
        if self.dirty {
            self.open_prompt = Some(OpenPrompt::SaveBeforeOpen);
            return None;
        }
        self.start_request()
    }

    pub(crate) fn save_before_open(&mut self) -> bool {
        if self.open_prompt != Some(OpenPrompt::SaveBeforeOpen) {
            return false;
        }
        self.open_prompt = None;
        self.open_pending_after_save = true;
        true
    }

    pub(crate) fn do_not_save_before_open(&mut self) -> Option<u64> {
        if self.open_prompt != Some(OpenPrompt::SaveBeforeOpen) {
            return None;
        }
        self.open_prompt = None;
        self.start_request()
    }

    pub(crate) fn cancel_open(&mut self) -> bool {
        if self.open_prompt != Some(OpenPrompt::SaveBeforeOpen) {
            return false;
        }
        self.open_prompt = None;
        self.open_pending_after_save = false;
        true
    }

    pub(crate) fn continue_opening(&mut self) -> Option<u64> {
        if self.open_prompt != Some(OpenPrompt::ContinueAfterSave) {
            return None;
        }
        self.open_prompt = None;
        self.start_request()
    }

    pub(crate) fn stop_after_saving(&mut self) -> bool {
        if self.open_prompt != Some(OpenPrompt::ContinueAfterSave) {
            return false;
        }
        self.open_prompt = None;
        true
    }

    fn start_request(&mut self) -> Option<u64> {
        let request = self.next_request_id();
        self.active_request = Some(request);
        self.phase = OpenPhase::Picking;
        self.save_phase = SavePhase::Idle;
        self.browser_save_as = None;
        self.error = None;
        self.error_operation = None;
        Some(request)
    }

    fn next_request_id(&mut self) -> u64 {
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("native-file request counter exhausted");
        self.next_request
    }

    pub(crate) fn picker_completed(
        &mut self,
        request: u64,
        result: Result<SelectedFile, NativeFileError>,
    ) -> Option<Result<SelectedFile, NativeFileError>> {
        if self.active_request != Some(request) || self.phase != OpenPhase::Picking {
            eprintln!("Ignoring stale native-file picker completion {request}.");
            return None;
        }
        match result {
            Ok(file) => {
                self.phase = OpenPhase::Decoding;
                Some(Ok(file))
            }
            Err(error) => {
                self.finish_error(ErrorOperation::Open, &error);
                Some(Err(error))
            }
        }
    }

    pub(crate) fn decode_completed(
        &mut self,
        request: u64,
        result: Result<OpenCandidate, NativeFileError>,
    ) -> Option<Result<OpenCandidate, NativeFileError>> {
        if self.active_request != Some(request) || self.phase != OpenPhase::Decoding {
            eprintln!("Ignoring stale native-file decode completion {request}.");
            return None;
        }
        match result {
            Ok(opened) => {
                let association = opened.association.clone();
                self.active_request = None;
                self.phase = OpenPhase::Idle;
                self.error = None;
                self.error_operation = None;
                self.association = association;
                self.format = Some(opened.format);
                self.display_name = opened
                    .path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .or_else(|| Some(opened.path.to_string_lossy().into_owned()));
                self.dirty = false;
                Some(Ok(opened))
            }
            Err(error) => {
                self.finish_error(ErrorOperation::Open, &error);
                Some(Err(error))
            }
        }
    }

    pub(crate) fn start_save(&mut self, intent: SaveIntent) -> Option<(u64, SaveStart)> {
        if self.active_request.is_some()
            || self.error.is_some()
            || self.open_prompt.is_some()
            || self.close_prompt.is_some()
            || self.new_prompt.is_some()
            || self.browser_save_as.is_some()
        {
            return None;
        }
        let request = self.next_request_id();
        let start = if intent == SaveIntent::Save
            && let Some(association) = self.association.clone()
        {
            self.save_phase = SavePhase::Writing;
            SaveStart::Existing(association)
        } else {
            self.save_phase = SavePhase::Selecting;
            SaveStart::SelectDestination
        };
        self.active_request = Some(request);
        #[cfg(test)]
        {
            self.active_save_start = Some(start.clone());
        }
        self.phase = OpenPhase::Idle;
        self.browser_save_as = None;
        self.error = None;
        self.error_operation = None;
        Some((request, start))
    }

    pub(crate) fn begin_browser_save_as(&mut self) -> bool {
        if self.active_request.is_none() || self.save_phase != SavePhase::Selecting {
            return false;
        }
        let format = self.format.unwrap_or(NativeFileFormat::Json);
        let filename = self
            .display_name
            .clone()
            .unwrap_or_else(|| "project.json".to_owned());
        self.browser_save_as = Some(BrowserSaveAs {
            filename,
            format,
            error: None,
        });
        true
    }

    pub(crate) fn browser_save_as(&self) -> Option<&BrowserSaveAs> {
        self.browser_save_as.as_ref()
    }

    pub(crate) fn set_save_filename(&mut self, filename: String) {
        if let Some(dialog) = &mut self.browser_save_as {
            dialog.filename = filename;
            dialog.error = None;
        }
    }

    pub(crate) fn set_save_format(&mut self, format: NativeFileFormat) {
        if let Some(dialog) = &mut self.browser_save_as {
            dialog.format = format;
            dialog.error = None;
        }
    }

    pub(crate) fn validate_browser_save_as(&mut self) {
        if let Some(dialog) = &mut self.browser_save_as {
            dialog.error = normalize_filename(&dialog.filename, dialog.format).err();
        }
    }

    pub(crate) fn confirm_browser_save_as(&mut self) -> Option<(u64, String, NativeFileFormat)> {
        let request = self.active_request?;
        let dialog = self.browser_save_as.as_ref()?;
        let destination = normalize_filename(&dialog.filename, dialog.format);
        match destination {
            Ok(filename) => {
                let format = dialog.format;
                self.browser_save_as = None;
                self.save_phase = SavePhase::Writing;
                Some((request, filename, format))
            }
            Err(error) => {
                self.browser_save_as
                    .as_mut()
                    .expect("browser Save As remains open")
                    .error = Some(error);
                None
            }
        }
    }

    pub(crate) fn cancel_browser_save_as(&mut self) -> Option<u64> {
        let request = self.active_request?;
        if self.browser_save_as.is_none() {
            return None;
        }
        self.save_completed(request, SaveCompletion::Cancelled);
        Some(request)
    }

    pub(crate) fn save_completed(
        &mut self,
        request: u64,
        completion: SaveCompletion,
    ) -> Option<(SaveCompletion, Option<ReplacementIntent>)> {
        if self.active_request != Some(request) || self.save_phase == SavePhase::Idle {
            eprintln!("Ignoring stale native-file save completion {request}.");
            return None;
        }
        let replacement_after_verified_save = matches!(completion, SaveCompletion::Verified(_))
            .then_some(self.pending_replacement_after_save)
            .flatten();
        if let SaveCompletion::Verified(association) = &completion {
            self.format = Some(association.format());
            self.display_name = Some(association.display_name());
            self.association = Some(association.clone());
            self.dirty = false;
            if self.open_pending_after_save {
                self.open_prompt = Some(OpenPrompt::ContinueAfterSave);
            }
        }
        self.open_pending_after_save = false;
        self.pending_replacement_after_save = None;
        if let SaveCompletion::Failed(error) = &completion {
            self.error = Some(error.to_string());
            self.error_operation = Some(ErrorOperation::Save);
        } else {
            self.error = None;
            self.error_operation = None;
        }
        self.finish_request();
        Some((completion, replacement_after_verified_save))
    }

    fn finish_error(&mut self, operation: ErrorOperation, error: &NativeFileError) {
        self.active_request = None;
        self.phase = OpenPhase::Idle;
        self.save_phase = SavePhase::Idle;
        self.browser_save_as = None;
        self.open_pending_after_save = false;
        self.pending_replacement_after_save = None;
        self.error = (!matches!(error, NativeFileError::Cancelled)).then(|| error.to_string());
        self.error_operation = self.error.as_ref().map(|_| operation);
        #[cfg(test)]
        {
            self.active_save_start = None;
        }
    }

    fn finish_request(&mut self) {
        self.active_request = None;
        self.phase = OpenPhase::Idle;
        self.save_phase = SavePhase::Idle;
        self.browser_save_as = None;
        self.pending_replacement_after_save = None;
        #[cfg(test)]
        {
            self.active_save_start = None;
        }
    }

    pub(crate) fn close_error(&mut self) {
        self.error = None;
        self.error_operation = None;
    }

    pub(crate) const fn phase(&self) -> OpenPhase {
        self.phase
    }

    pub(crate) fn active_request(&self) -> Option<u64> {
        self.active_request
    }

    pub(crate) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub(crate) fn error_is_save(&self) -> bool {
        self.error_operation == Some(ErrorOperation::Save)
    }

    pub(crate) const fn is_active(&self) -> bool {
        self.active_request.is_some()
            || self.open_prompt.is_some()
            || self.close_prompt.is_some()
            || self.new_prompt.is_some()
    }

    pub(crate) const fn open_prompt(&self) -> Option<OpenPrompt> {
        self.open_prompt
    }

    pub(crate) const fn close_prompt(&self) -> Option<ClosePrompt> {
        self.close_prompt
    }

    pub(crate) const fn new_prompt(&self) -> Option<NewPrompt> {
        self.new_prompt
    }

    #[cfg(test)]
    pub(crate) const fn close_pending_after_save(&self) -> bool {
        matches!(
            self.pending_replacement_after_save,
            Some(ReplacementIntent::Close)
        )
    }

    #[cfg(test)]
    pub(crate) fn set_new_pending_after_save(&mut self) {
        self.pending_replacement_after_save = Some(ReplacementIntent::New);
    }

    #[cfg(test)]
    pub(crate) const fn new_pending_after_save(&self) -> bool {
        matches!(
            self.pending_replacement_after_save,
            Some(ReplacementIntent::New)
        )
    }

    /// Resets all file workflow state while retaining request identity.
    pub(crate) fn reset_after_close(&mut self) {
        let next_request = self.next_request;
        *self = Self {
            next_request,
            ..Self::default()
        };
    }

    pub(crate) const fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub(crate) fn workbook_imported(&mut self) {
        self.association = None;
        self.format = None;
        self.display_name = None;
        self.dirty = true;
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn association(&self) -> Option<&FileAssociation> {
        self.association.as_ref()
    }

    pub(crate) const fn format(&self) -> Option<NativeFileFormat> {
        self.format
    }

    pub(crate) fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }

    /// Returns the verified association's basename without its final extension.
    pub(crate) fn associated_display_name(&self) -> Option<String> {
        self.association
            .as_ref()
            .and_then(FileAssociation::display_stem)
    }

    #[cfg(test)]
    pub(crate) const fn dirty(&self) -> bool {
        self.dirty
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn associate_for_test(&mut self, path: PathBuf, format: NativeFileFormat) {
        self.association = Some(FileAssociation::native(path.clone(), format));
        self.format = Some(format);
        self.display_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
    }

    #[cfg(test)]
    pub(crate) fn set_dirty_for_test(&mut self) {
        self.dirty = true;
    }

    #[cfg(test)]
    pub(crate) fn start_open_without_dirty_guard_for_test(&mut self) -> u64 {
        self.start_request()
            .expect("test native-file request counter did not overflow")
    }

    #[cfg(test)]
    pub(crate) fn cancel_active_for_test(&mut self) {
        self.finish_request();
    }

    #[cfg(test)]
    pub(crate) fn active_save_start(&self) -> Option<&SaveStart> {
        self.active_save_start.as_ref()
    }
}

pub(crate) fn pick_task(request: u64) -> Task<Event> {
    #[cfg(target_arch = "wasm32")]
    {
        crate::startup::open_native_file_picker(request);
        Task::none()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Task::perform(crate::startup::pick_native_file(), move |result| {
            Event::PickerCompleted(request, result)
        })
    }
}

pub(crate) fn decode_task(request: u64, selected: SelectedFile) -> Task<Event> {
    Task::perform(
        async move {
            decode(selected.format, &selected.bytes).map(|document| DecodedDocument {
                document,
                path: selected.path,
                format: selected.format,
            })
        },
        move |result| Event::Decoded(request, result),
    )
}

pub(crate) fn save_existing_task(
    request: u64,
    association: FileAssociation,
    document: NativeDocument,
) -> Task<Event> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let saved_association = association.clone();
        Task::perform(
            crate::startup::save_native_file(association, document),
            move |result| {
                Event::SaveCompleted(
                    request,
                    match result {
                        Ok(()) => SaveCompletion::Verified(saved_association),
                        Err(NativeFileError::Cancelled) => SaveCompletion::Cancelled,
                        Err(error) => SaveCompletion::Failed(error),
                    },
                )
            },
        )
    }
    #[cfg(target_arch = "wasm32")]
    {
        let format = association.format();
        match encode(format, &document) {
            Ok(bytes) => {
                crate::startup::save_browser_file(request, association, bytes);
                Task::none()
            }
            Err(error) => Task::done(Event::SaveCompleted(request, SaveCompletion::Failed(error))),
        }
    }
}

pub(crate) fn save_as_task(
    request: u64,
    document: NativeDocument,
    suggested_format: NativeFileFormat,
    suggested_name: String,
) -> Task<Event> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        Task::perform(
            crate::startup::pick_and_save_native_file(document, suggested_format, suggested_name),
            move |result| {
                Event::SaveCompleted(
                    request,
                    match result {
                        Ok(association) => SaveCompletion::Verified(association),
                        Err(NativeFileError::Cancelled) => SaveCompletion::Cancelled,
                        Err(error) => SaveCompletion::Failed(error),
                    },
                )
            },
        )
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = suggested_format;
        let result = (|| {
            Ok((
                encode(NativeFileFormat::Json, &document)?,
                encode(NativeFileFormat::Xml, &document)?,
                encode(NativeFileFormat::Yaml, &document)?,
            ))
        })();
        match result {
            Ok((json, xml, yaml)) => {
                crate::startup::pick_browser_save_file(request, json, xml, yaml, suggested_name);
                Task::none()
            }
            Err(error) => Task::done(Event::SaveCompleted(request, SaveCompletion::Failed(error))),
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn blob_save_task(
    request: u64,
    document: NativeDocument,
    filename: String,
    format: NativeFileFormat,
) -> Task<Event> {
    match encode(format, &document) {
        Ok(bytes) => {
            crate::startup::handoff_browser_file(request, bytes, filename, format);
            Task::none()
        }
        Err(error) => Task::done(Event::SaveCompleted(request, SaveCompletion::Failed(error))),
    }
}

pub(crate) fn normalize_filename(
    filename: &str,
    format: NativeFileFormat,
) -> Result<String, String> {
    let filename = filename.trim();
    if filename.is_empty() {
        return Err("Enter a file name.".to_owned());
    }
    if filename == "." || filename == ".." || filename.contains(['/', '\\', '\0']) {
        return Err("Enter a file name without path separators.".to_owned());
    }
    let path = Path::new(filename);
    let extension_matches = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| match format {
            NativeFileFormat::Json => extension.eq_ignore_ascii_case("json"),
            NativeFileFormat::Xml => extension.eq_ignore_ascii_case("xml"),
            NativeFileFormat::Yaml => {
                extension.eq_ignore_ascii_case("yaml") || extension.eq_ignore_ascii_case("yml")
            }
        });
    if extension_matches {
        return Ok(filename.to_owned());
    }
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(filename);
    if stem.trim().is_empty() || stem == "." || stem == ".." {
        return Err("Enter a file name before the extension.".to_owned());
    }
    let extension = match format {
        NativeFileFormat::Json => "json",
        NativeFileFormat::Xml => "xml",
        NativeFileFormat::Yaml => "yaml",
    };
    Ok(format!("{stem}.{extension}"))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use wbs_builder_core::persistence::{
        CURRENT_SCHEMA_VERSION, NativeDocument, NativeFileError, NativeFileFormat, ProjectCandidate,
    };

    use super::{
        ClosePrompt, CloseStart, FileAssociation, NewPrompt, NewStart, OpenCandidate, OpenPhase,
        OpenPrompt, ReplacementIntent, SaveCompletion, SaveIntent, SaveStart, SelectedFile, State,
    };

    fn empty_candidate() -> ProjectCandidate {
        ProjectCandidate::try_from(NativeDocument {
            schema_version: CURRENT_SCHEMA_VERSION,
            attribute_definitions: vec![],
            work_packages: vec![],
        })
        .unwrap()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn saved_association(name: &str, format: NativeFileFormat) -> FileAssociation {
        FileAssociation::native(PathBuf::from(name), format)
    }

    #[cfg(target_arch = "wasm32")]
    fn saved_association(name: &str, format: NativeFileFormat) -> FileAssociation {
        FileAssociation::browser(format!("token-{name}"), name.to_owned(), format)
    }

    #[test]
    fn close_starts_empty_clean_and_dirty_transitions() {
        let mut empty = State::default();
        assert_eq!(empty.start_close(false), CloseStart::NoContent);
        assert!(empty.close_prompt().is_none());
        assert!(!empty.is_active());

        let mut clean = State::default();
        assert_eq!(clean.start_close(true), CloseStart::ClearNow);
        assert!(clean.close_prompt().is_none());
        assert!(!clean.is_active());

        let mut dirty = State::default();
        dirty.set_dirty_for_test();
        assert_eq!(dirty.start_close(true), CloseStart::PromptSave);
        assert_eq!(dirty.close_prompt(), Some(ClosePrompt::SaveBeforeClose));
        assert!(dirty.is_active());
    }

    #[test]
    fn close_save_dont_save_cancel_yes_and_no_transitions_preserve_project() {
        let mut cancelled = State::default();
        cancelled.set_dirty_for_test();
        assert_eq!(cancelled.start_close(true), CloseStart::PromptSave);
        assert!(cancelled.cancel_close());
        assert!(cancelled.close_prompt().is_none());
        assert!(cancelled.dirty());
        assert!(!cancelled.is_active());

        let mut saved = State::default();
        saved.set_dirty_for_test();
        saved.start_close(true);
        assert!(saved.save_before_close());
        assert!(saved.close_pending_after_save());
        assert!(saved.close_prompt().is_none());

        let mut discarded = State::default();
        discarded.set_dirty_for_test();
        discarded.start_close(true);
        assert!(discarded.do_not_save_before_close());
        assert_eq!(discarded.close_prompt(), Some(ClosePrompt::ConfirmDiscard));
        assert!(discarded.dirty());
        assert!(!discarded.close_pending_after_save());

        assert!(discarded.confirm_discard_close());
        assert!(discarded.close_prompt().is_none());
        assert!(discarded.dirty());

        let mut declined = State::default();
        declined.set_dirty_for_test();
        declined.start_close(true);
        declined.do_not_save_before_close();
        assert!(declined.cancel_discard_close());
        assert!(declined.close_prompt().is_none());
        assert!(declined.dirty());
        assert!(!declined.is_active());
    }

    #[test]
    fn new_starts_immediately_when_clean_and_prompts_when_dirty() {
        let mut clean = State::default();
        assert_eq!(clean.start_new(), NewStart::InstallNow);
        assert!(clean.new_prompt().is_none());
        assert!(!clean.is_active());

        let mut dirty = State::default();
        dirty.set_dirty_for_test();
        assert_eq!(dirty.start_new(), NewStart::PromptSave);
        assert_eq!(dirty.new_prompt(), Some(NewPrompt::SaveBeforeNew));
        assert!(dirty.is_active());
    }

    #[test]
    fn new_save_discard_and_cancel_transitions_are_typed() {
        let mut saved = State::default();
        saved.set_dirty_for_test();
        assert_eq!(saved.start_new(), NewStart::PromptSave);
        assert!(saved.save_before_new());
        assert!(saved.new_pending_after_save());
        assert!(saved.new_prompt().is_none());

        let mut discarded = State::default();
        discarded.set_dirty_for_test();
        discarded.start_new();
        assert!(discarded.do_not_save_before_new());
        assert_eq!(discarded.new_prompt(), Some(NewPrompt::ConfirmDiscard));
        assert!(discarded.confirm_discard_new());
        assert!(discarded.new_prompt().is_none());
        assert!(discarded.dirty());

        for discard in [false, true] {
            let mut cancelled = State::default();
            cancelled.set_dirty_for_test();
            cancelled.start_new();
            if discard {
                cancelled.do_not_save_before_new();
                assert!(cancelled.cancel_discard_new());
            } else {
                assert!(cancelled.cancel_new());
            }
            assert!(cancelled.new_prompt().is_none());
            assert!(cancelled.dirty());
            assert!(!cancelled.is_active());
        }
    }

    #[test]
    fn pending_close_is_cleared_only_by_accepted_verified_save() {
        let mut state = State::default();
        state.set_dirty_for_test();
        state.start_close(true);
        assert!(state.save_before_close());
        let request = state.start_save(SaveIntent::Save).unwrap().0;
        let association = saved_association("saved.json", NativeFileFormat::Json);

        assert!(
            state
                .save_completed(request + 1, SaveCompletion::Verified(association.clone()))
                .is_none()
        );
        assert!(state.close_pending_after_save());
        assert!(state.dirty());
        assert_eq!(state.active_request(), Some(request));

        assert_eq!(
            state
                .save_completed(request, SaveCompletion::Verified(association.clone()))
                .unwrap(),
            (
                SaveCompletion::Verified(association),
                Some(ReplacementIntent::Close)
            )
        );
        assert!(!state.close_pending_after_save());
        assert!(!state.dirty());
    }

    #[test]
    fn pending_new_is_returned_only_by_accepted_verified_save() {
        let mut state = State::default();
        let old = saved_association("old.yaml", NativeFileFormat::Yaml);
        state.association = Some(old.clone());
        state.format = Some(old.format());
        state.display_name = Some(old.display_name());
        state.set_dirty_for_test();
        state.set_new_pending_after_save();
        assert!(state.new_pending_after_save());
        let request = state.start_save(SaveIntent::SaveAs).unwrap().0;
        let association = saved_association("saved.json", NativeFileFormat::Json);

        assert!(
            state
                .save_completed(request + 1, SaveCompletion::Verified(association.clone()))
                .is_none()
        );
        assert!(state.new_pending_after_save());
        assert!(state.dirty());
        assert_eq!(state.association, Some(old));
        assert_eq!(state.active_request(), Some(request));

        assert_eq!(
            state
                .save_completed(request, SaveCompletion::Verified(association.clone()))
                .unwrap(),
            (
                SaveCompletion::Verified(association),
                Some(ReplacementIntent::New)
            )
        );
        assert!(!state.new_pending_after_save());
        assert!(!state.dirty());
    }

    #[test]
    fn nonverified_save_completion_cancels_pending_new_without_replacement() {
        for completion in [
            SaveCompletion::Cancelled,
            SaveCompletion::Failed(NativeFileError::Io("disk full".into())),
            SaveCompletion::HandedOff,
        ] {
            let mut state = State::default();
            let old = saved_association("old.yaml", NativeFileFormat::Yaml);
            state.association = Some(old.clone());
            state.format = Some(old.format());
            state.display_name = Some(old.display_name());
            state.set_dirty_for_test();
            state.set_new_pending_after_save();
            let request = state.start_save(SaveIntent::SaveAs).unwrap().0;

            assert_eq!(
                state.save_completed(request, completion.clone()).unwrap(),
                (completion, None)
            );
            assert!(state.dirty());
            assert!(!state.new_pending_after_save());
            assert!(state.active_request().is_none());
            assert_eq!(state.association, Some(old));
            assert_eq!(state.format(), Some(NativeFileFormat::Yaml));
            assert_eq!(state.display_name(), Some("old.yaml"));
        }
    }

    #[test]
    fn nonverified_save_completion_preserves_project_without_pending_close() {
        for completion in [
            SaveCompletion::Cancelled,
            SaveCompletion::Failed(NativeFileError::Io("disk full".into())),
            SaveCompletion::HandedOff,
        ] {
            let mut state = State::default();
            state.set_dirty_for_test();
            state.start_close(true);
            state.save_before_close();
            let request = state.start_save(SaveIntent::SaveAs).unwrap().0;

            assert_eq!(
                state.save_completed(request, completion.clone()).unwrap(),
                (completion, None)
            );
            assert!(state.dirty());
            assert!(!state.close_pending_after_save());
            assert!(state.close_prompt().is_none());
        }
    }

    #[test]
    fn matching_open_transitions_from_picker_to_candidate() {
        let mut state = State::default();
        let request = state.start_open().expect("Open request starts");
        assert_eq!(state.phase(), OpenPhase::Picking);

        let selected = SelectedFile::new(
            vec![1, 2, 3],
            PathBuf::from("project.JSON"),
            NativeFileFormat::Json,
        );
        let selected = state
            .picker_completed(request, Ok(selected))
            .expect("matching picker completion is accepted")
            .expect("picker completion succeeds");
        assert_eq!(selected.path, PathBuf::from("project.JSON"));
        assert_eq!(state.phase(), OpenPhase::Decoding);

        let candidate = OpenCandidate::new(
            empty_candidate(),
            selected.path.clone(),
            NativeFileFormat::Json,
        );
        let committed = state
            .decode_completed(request, Ok(candidate))
            .expect("matching decode completion is accepted")
            .expect("decode completion succeeds");
        assert_eq!(state.phase(), OpenPhase::Idle);
        assert_eq!(committed.path, selected.path);
        assert_eq!(committed.format, NativeFileFormat::Json);
        assert!(!state.dirty());
    }

    #[test]
    fn stale_picker_and_decode_completions_are_ignored() {
        let mut state = State::default();
        let request = state.start_open().unwrap();
        let selected = SelectedFile::new(
            b"{}".to_vec(),
            PathBuf::from("project.json"),
            NativeFileFormat::Json,
        );
        assert!(
            state
                .picker_completed(request + 1, Ok(selected.clone()))
                .is_none()
        );
        assert_eq!(state.phase(), OpenPhase::Picking);

        state
            .picker_completed(request, Ok(selected))
            .unwrap()
            .unwrap();
        assert!(
            state
                .decode_completed(
                    request + 1,
                    Ok(OpenCandidate::new(
                        empty_candidate(),
                        PathBuf::from("project.json"),
                        NativeFileFormat::Json,
                    )),
                )
                .is_none()
        );
        assert_eq!(state.phase(), OpenPhase::Decoding);
        assert!(state.is_active());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn cancellation_read_and_decode_failure_preserve_commit_state() {
        for failure in [
            NativeFileError::Cancelled,
            NativeFileError::Io("read failed".into()),
            NativeFileError::Format("parse failed".into()),
        ] {
            let mut state = State::default();
            state.associate_for_test(PathBuf::from("old.yaml"), NativeFileFormat::Yaml);
            state.set_dirty_for_test();
            let old_association = state.association().cloned();
            let request = state.start_open_without_dirty_guard_for_test();
            if matches!(failure, NativeFileError::Format(_)) {
                let selected = SelectedFile::new(
                    b"bad".to_vec(),
                    PathBuf::from("new.json"),
                    NativeFileFormat::Json,
                );
                state
                    .picker_completed(request, Ok(selected))
                    .unwrap()
                    .unwrap();
                assert!(
                    state
                        .decode_completed(request, Err(failure))
                        .unwrap()
                        .is_err()
                );
            } else {
                assert!(
                    state
                        .picker_completed(request, Err(failure))
                        .unwrap()
                        .is_err()
                );
            }
            assert_eq!(state.phase(), OpenPhase::Idle);
            assert_eq!(state.association(), old_association.as_ref());
            assert!(state.dirty());
            assert!(!state.is_active());
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn save_existing_unnamed_and_save_as_choose_the_expected_destination() {
        let existing =
            FileAssociation::native(PathBuf::from("existing.json"), NativeFileFormat::Json);
        let mut state = State::default();
        let (_, plan) = state.start_save(SaveIntent::Save).unwrap();
        assert_eq!(plan, SaveStart::SelectDestination);
        state.cancel_active_for_test();

        state.associate_for_test(existing.path().unwrap().to_path_buf(), existing.format());
        let (_, plan) = state.start_save(SaveIntent::Save).unwrap();
        assert_eq!(plan, SaveStart::Existing(existing.clone()));

        state.cancel_active_for_test();
        let (_, plan) = state.start_save(SaveIntent::SaveAs).unwrap();
        assert_eq!(plan, SaveStart::SelectDestination);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn save_completion_preserves_association_on_cancel_failure_and_handoff() {
        for completion in [
            SaveCompletion::Cancelled,
            SaveCompletion::Failed(NativeFileError::Io("disk full".into())),
            SaveCompletion::HandedOff,
        ] {
            let mut state = State::default();
            let old = FileAssociation::native(PathBuf::from("old.yaml"), NativeFileFormat::Yaml);
            state.associate_for_test(old.path().unwrap().to_path_buf(), old.format());
            state.set_dirty_for_test();
            let request = state.start_save(SaveIntent::SaveAs).unwrap().0;

            let accepted = state
                .save_completed(request, completion.clone())
                .expect("matching save completion");

            assert_eq!(accepted, (completion, None));
            assert_eq!(state.association(), Some(&old));
            assert!(state.dirty());
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn verified_save_updates_association_clears_dirty_and_rejects_stale_results() {
        let mut state = State::default();
        let old = FileAssociation::native(PathBuf::from("old.json"), NativeFileFormat::Json);
        state.associate_for_test(old.path().unwrap().to_path_buf(), old.format());
        state.set_dirty_for_test();
        let request = state.start_save(SaveIntent::SaveAs).unwrap().0;
        let replacement =
            FileAssociation::native(PathBuf::from("replacement.XML"), NativeFileFormat::Xml);

        assert!(
            state
                .save_completed(request + 1, SaveCompletion::Verified(replacement.clone()))
                .is_none()
        );
        assert_eq!(state.association(), Some(&old));
        assert_eq!(state.associated_display_name().as_deref(), Some("old"));
        assert!(state.dirty());

        let (_, replacement_intent) = state
            .save_completed(request, SaveCompletion::Verified(replacement.clone()))
            .unwrap();
        assert!(replacement_intent.is_none());
        assert_eq!(state.association(), Some(&replacement));
        assert_eq!(state.format(), Some(NativeFileFormat::Xml));
        assert_eq!(state.display_name(), Some("replacement.XML"));
        assert_eq!(
            state.associated_display_name().as_deref(),
            Some("replacement")
        );
        assert!(!state.dirty());
    }

    #[test]
    fn browser_filename_normalization_replaces_only_the_final_extension() {
        assert_eq!(
            super::normalize_filename(" plan.xml ", NativeFileFormat::Json).unwrap(),
            "plan.json"
        );
        assert_eq!(
            super::normalize_filename("plan.YML", NativeFileFormat::Yaml).unwrap(),
            "plan.YML"
        );
        assert_eq!(
            super::normalize_filename("plan.final", NativeFileFormat::Yaml).unwrap(),
            "plan.yaml"
        );
        assert!(super::normalize_filename("  ", NativeFileFormat::Json).is_err());
        assert!(super::normalize_filename("../plan", NativeFileFormat::Json).is_err());
    }

    #[test]
    fn associated_display_name_uses_only_the_verified_association_stem() {
        let mut state = State {
            display_name: Some("unverified.json".into()),
            ..State::default()
        };
        assert_eq!(state.associated_display_name(), None);
        assert_eq!(
            saved_association("C:/Documents/mywbs.json", NativeFileFormat::Json)
                .display_stem()
                .as_deref(),
            Some("mywbs")
        );

        let request = state.start_save(SaveIntent::SaveAs).unwrap().0;
        let association = saved_association("C:/Documents/quarter.v2.yaml", NativeFileFormat::Yaml);
        state
            .save_completed(request, SaveCompletion::Verified(association))
            .unwrap();

        assert_eq!(
            state.associated_display_name().as_deref(),
            Some("quarter.v2")
        );
        state.set_dirty_for_test();
        assert_eq!(
            state.associated_display_name().as_deref(),
            Some("quarter.v2")
        );
        state.workbook_imported();
        assert_eq!(
            state.associated_display_name(),
            None,
            "imports become unassociated"
        );
    }

    #[test]
    fn unverified_save_completion_preserves_the_associated_display_name() {
        for completion in [
            SaveCompletion::Cancelled,
            SaveCompletion::Failed(NativeFileError::Io("disk full".into())),
            SaveCompletion::HandedOff,
        ] {
            let mut state = State {
                association: Some(saved_association("old.plan.yaml", NativeFileFormat::Yaml)),
                ..State::default()
            };
            let request = state.start_save(SaveIntent::SaveAs).unwrap().0;
            state.save_completed(request, completion).unwrap();
            assert_eq!(state.associated_display_name().as_deref(), Some("old.plan"));
        }
    }

    #[test]
    fn browser_save_as_dialog_validates_destination_and_preserves_on_cancel() {
        let mut state = State::default();
        state.set_dirty_for_test();
        let request = state.start_save(SaveIntent::SaveAs).unwrap().0;
        assert!(state.begin_browser_save_as());
        state.set_save_filename("../bad".into());
        assert!(state.confirm_browser_save_as().is_none());
        assert!(state.browser_save_as().unwrap().error.is_some());

        state.set_save_filename("plan.final".into());
        state.set_save_format(NativeFileFormat::Xml);
        let (confirmed_request, filename, format) = state.confirm_browser_save_as().unwrap();
        assert_eq!(confirmed_request, request);
        assert_eq!(filename, "plan.xml");
        assert_eq!(format, NativeFileFormat::Xml);
        state.save_completed(request, SaveCompletion::HandedOff);
        assert!(state.dirty());

        let request = state.start_save(SaveIntent::SaveAs).unwrap().0;
        state.begin_browser_save_as();
        state.cancel_browser_save_as();
        assert!(!state.is_active());
        assert!(state.dirty());
        assert_eq!(state.active_request(), None);
        assert_ne!(request, 0);
    }

    #[test]
    fn dirty_open_waits_for_explicit_prompt_choice_before_picker() {
        let mut state = State::default();
        state.set_dirty_for_test();

        assert!(state.start_open().is_none());
        assert_eq!(state.open_prompt(), Some(OpenPrompt::SaveBeforeOpen));
        assert!(state.active_request().is_none());

        let request = state.do_not_save_before_open().expect("Open now starts");
        assert_eq!(state.phase(), OpenPhase::Picking);
        assert!(state.open_prompt().is_none());
        assert!(request > 0);

        let mut cancelled = State::default();
        cancelled.set_dirty_for_test();
        cancelled.start_open();
        cancelled.cancel_open();
        assert!(cancelled.open_prompt().is_none());
        assert!(!cancelled.is_active());
        assert!(cancelled.dirty());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn verified_save_alone_offers_continue_or_stop_for_pending_open() {
        for continue_opening in [false, true] {
            let mut state = State::default();
            state.set_dirty_for_test();
            state.start_open();
            state.save_before_open();
            let request = state.start_save(SaveIntent::Save).unwrap().0;
            let association =
                FileAssociation::native(PathBuf::from("saved.json"), NativeFileFormat::Json);
            state
                .save_completed(request, SaveCompletion::Verified(association))
                .unwrap();
            assert_eq!(state.open_prompt(), Some(OpenPrompt::ContinueAfterSave));
            assert!(!state.dirty());

            if continue_opening {
                let request = state.continue_opening().expect("picker starts");
                assert_eq!(state.phase(), OpenPhase::Picking);
                assert!(request > 0);
            } else {
                state.stop_after_saving();
                assert!(state.open_prompt().is_none());
                assert!(!state.is_active());
            }
        }
    }

    #[test]
    fn unverified_save_stops_pending_open_and_preserves_dirty_state() {
        for completion in [
            SaveCompletion::Cancelled,
            SaveCompletion::HandedOff,
            SaveCompletion::Failed(NativeFileError::Io("disk full".into())),
        ] {
            let mut state = State::default();
            state.set_dirty_for_test();
            state.start_open();
            state.save_before_open();
            let request = state.start_save(SaveIntent::SaveAs).unwrap().0;
            state.save_completed(request, completion).unwrap();
            assert!(state.open_prompt().is_none());
            assert!(!state.is_active() || state.error().is_some());
            assert!(state.dirty());
        }
    }
}
