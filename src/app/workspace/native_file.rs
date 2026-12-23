//! Owns the workspace native-file workflow.

use std::path::PathBuf;

use iced::Task;
use wbs_builder_core::persistence::{
    NativeDocument, NativeFileError, NativeFileFormat, ProjectCandidate, decode,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum OpenPhase {
    #[default]
    Idle,
    Picking,
    Decoding,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileAssociation {
    pub(crate) path: PathBuf,
    pub(crate) format: NativeFileFormat,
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
}

impl OpenCandidate {
    pub(crate) fn new(
        candidate: ProjectCandidate,
        path: PathBuf,
        format: NativeFileFormat,
    ) -> Self {
        Self {
            candidate,
            path,
            format,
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
    Open,
    PickerCompleted(u64, Result<SelectedFile, NativeFileError>),
    Decoded(u64, Result<DecodedDocument, NativeFileError>),
    CloseError,
}

#[derive(Default)]
pub(crate) struct State {
    phase: OpenPhase,
    next_request: u64,
    active_request: Option<u64>,
    error: Option<String>,
    association: Option<FileAssociation>,
    dirty: bool,
}

impl State {
    pub(crate) fn start_open(&mut self) -> Option<u64> {
        if self.dirty || self.active_request.is_some() || self.error.is_some() {
            return None;
        }
        self.start_request()
    }

    fn start_request(&mut self) -> Option<u64> {
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("native-file request counter exhausted");
        let request = self.next_request;
        self.active_request = Some(request);
        self.phase = OpenPhase::Picking;
        self.error = None;
        Some(request)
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
                self.finish_error(&error);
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
                self.active_request = None;
                self.phase = OpenPhase::Idle;
                self.error = None;
                self.association = Some(FileAssociation {
                    path: opened.path.clone(),
                    format: opened.format,
                });
                self.dirty = false;
                Some(Ok(opened))
            }
            Err(error) => {
                self.finish_error(&error);
                Some(Err(error))
            }
        }
    }

    fn finish_error(&mut self, error: &NativeFileError) {
        self.active_request = None;
        self.phase = OpenPhase::Idle;
        self.error = (!matches!(error, NativeFileError::Cancelled)).then(|| error.to_string());
    }

    pub(crate) fn close_error(&mut self) {
        self.error = None;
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

    pub(crate) const fn is_active(&self) -> bool {
        self.active_request.is_some()
    }

    #[cfg(test)]
    pub(crate) fn association(&self) -> Option<&FileAssociation> {
        self.association.as_ref()
    }

    #[cfg(test)]
    pub(crate) const fn dirty(&self) -> bool {
        self.dirty
    }

    #[cfg(test)]
    pub(crate) fn associate_for_test(&mut self, path: PathBuf, format: NativeFileFormat) {
        self.association = Some(FileAssociation { path, format });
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use wbs_builder_core::persistence::{
        CURRENT_SCHEMA_VERSION, NativeDocument, NativeFileError, NativeFileFormat, ProjectCandidate,
    };

    use super::{OpenCandidate, OpenPhase, SelectedFile, State};

    fn empty_candidate() -> ProjectCandidate {
        ProjectCandidate::try_from(NativeDocument {
            schema_version: CURRENT_SCHEMA_VERSION,
            attribute_definitions: vec![],
            work_packages: vec![],
        })
        .unwrap()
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
}
