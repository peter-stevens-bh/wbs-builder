//! Tests application message routing, workspace behavior, and feature integration.

use super::*;
use crate::app::project::{Project, RowInsertion};
use crate::app::workspace::import::ImportStatus;
use crate::model::{AttributeType, HierarchyCode, WorkBreakdownStructure};
#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::components::stdwidget_dialog::DialogAction;
use crate::ui::components::stdwidget_value_editor::{self as value_editor, Event as ValueEvent};
use crate::ui::components::stdwidget_wbs_table as wbs_table;
use crate::ui::components::stdwidget_wbs_table::{
    ContextMenuEvent, DragMode, Event as TableEvent, RowMenuAction,
};
use crate::ui::{Action, CommandId, FocusTarget, MenuId, ViewMode};
use crate::view::{Event as ViewEvent, org_chart};
use iced::{Point, keyboard, mouse};

mod attributes_help_focus;
mod date;

fn native_open_bytes() -> Vec<u8> {
    br#"{
        "schema_version": 1,
        "attribute_definitions": [{
            "id": "00000000-0000-4000-8000-000000000001",
            "kind": "yes_no",
            "settings": {},
            "name": "Complete",
            "visible": true,
            "default_value": "No"
        }],
        "work_packages": [{
            "id": "00000000-0000-4000-8000-000000000101",
            "hierarchy_code": "1",
            "attributes": [{
                "definition_id": "00000000-0000-4000-8000-000000000001",
                "value": "Yes"
            }]
        }]
    }"#
    .to_vec()
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn new_untitled_app_state_is_dirty_and_unassociated() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::new_untitled());
    app.workspace.native_file.mark_dirty();

    assert!(app.workspace.project.has_content());
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.native_file.association().is_none());
    assert!(app.workspace.native_file.display_name().is_none());
    assert!(app.workspace.native_file.format().is_none());
}

#[test]
fn valid_open_completion_commits_once_and_resets_dependent_ui() {
    use crate::app::workspace::native_file::{
        DecodedDocument, Event as NativeFileEvent, SelectedFile,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::{NativeFileFormat, decode};

    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    app.workspace
        .project
        .save_edit(&project::Edit::Single {
            code,
            name: "Description".into(),
            value: "edited before Open".into(),
        })
        .unwrap();
    app.workspace.table.selected = Some(HierarchyCode::parse("1.2").unwrap());
    app.workspace.attribute_error = Some("old error".into());
    app.workspace.dialog_feedback = Some("old feedback");
    assert!(app.workspace.can_undo());

    let before = app.workspace.project.wbs.clone();
    let request = {
        let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
            CommandId::Open,
        ))));
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::Open,
        )));
        if app.workspace.native_file.open_prompt().is_some() {
            let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
                NativeFileEvent::DoNotSaveBeforeOpen,
            )));
        }
        app.workspace
            .native_file
            .active_request()
            .expect("File Open starts a tagged request")
    };
    let selected = SelectedFile::new(
        native_open_bytes(),
        PathBuf::from("replacement.json"),
        NativeFileFormat::Json,
    );
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::PickerCompleted(request, Ok(selected)),
    )));
    let document = decode(NativeFileFormat::Json, &native_open_bytes()).unwrap();
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Decoded(
            request,
            Ok(DecodedDocument {
                document,
                path: PathBuf::from("replacement.json"),
                format: NativeFileFormat::Json,
            }),
        ),
    )));

    assert_ne!(app.workspace.project.wbs, before);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute_names(),
        ["Complete"]
    );
    assert_eq!(
        app.workspace
            .project
            .definitions
            .as_slice()
            .iter()
            .map(|definition| definition.name.as_str())
            .collect::<Vec<_>>(),
        ["Complete"]
    );
    assert_eq!(app.workspace.table.selected, None);
    assert_eq!(app.workspace.table.context_menu, None);
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(app.workspace.definitions_draft.as_ref().map(|_| ()), None);
    assert_eq!(app.workspace.shell.menu.open_menu, None);
    assert_eq!(app.workspace.attribute_error, None);
    assert_eq!(app.workspace.dialog_feedback, None);
    assert!(!app.workspace.can_undo());
    assert_eq!(app.workspace.native_file.active_request(), None);
    assert!(!app.workspace.native_file.dirty());
}

#[test]
fn native_open_replaces_project_from_each_saved_format_with_exact_snapshot() {
    use crate::app::workspace::native_file::{
        DecodedDocument, Event as NativeFileEvent, SelectedFile,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::{NativeFileFormat, decode, encode};

    let expected = decode(NativeFileFormat::Json, &native_open_bytes()).unwrap();

    for (format, extension) in [
        (NativeFileFormat::Json, "json"),
        (NativeFileFormat::Xml, "xml"),
        (NativeFileFormat::Yaml, "yaml"),
    ] {
        let bytes = encode(format, &expected).unwrap();
        let path = PathBuf::from(format!("roundtrip.{extension}"));
        let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::Open,
        )));
        let request = app.workspace.native_file.active_request().unwrap();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::PickerCompleted(
                request,
                Ok(SelectedFile::new(bytes.clone(), path.clone(), format)),
            ),
        )));
        let document = decode(format, &bytes).unwrap();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::Decoded(
                request,
                Ok(DecodedDocument {
                    document,
                    path: path.clone(),
                    format,
                }),
            ),
        )));

        assert!(
            app.workspace.native_file.error().is_none(),
            "{format:?}: {:?}",
            app.workspace.native_file.error()
        );
        assert_eq!(app.workspace.project.native_document(), expected);
        assert_eq!(
            app.workspace
                .native_file
                .association()
                .unwrap()
                .display_name(),
            path.to_string_lossy()
        );
        assert!(!app.workspace.native_file.dirty());
    }
}

#[test]
fn open_cancel_read_and_parse_failures_preserve_project_and_undo() {
    use crate::app::workspace::native_file::{Event as NativeFileEvent, SelectedFile};
    use std::path::PathBuf;
    use wbs_builder_core::persistence::{NativeFileError, NativeFileFormat, decode};

    for outcome in 0..3 {
        let mut app = attribute_app();
        let code = app
            .workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .hierarchy_code
            .clone();
        app.workspace
            .project
            .save_edit(&project::Edit::Single {
                code,
                name: "Description".into(),
                value: "preserve this edit".into(),
            })
            .unwrap();
        assert!(app.workspace.can_undo());
        let project = app.workspace.project.wbs.clone();
        let definitions = app.workspace.project.definitions.clone();
        let import_status = app.workspace.import.status;
        let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
            CommandId::Open,
        ))));
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::Open,
        )));
        if app.workspace.native_file.open_prompt().is_some() {
            let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
                NativeFileEvent::DoNotSaveBeforeOpen,
            )));
        }
        let request = app.workspace.native_file.active_request().unwrap();
        match outcome {
            0 => {
                let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
                    NativeFileEvent::PickerCompleted(request, Err(NativeFileError::Cancelled)),
                )));
                assert!(app.workspace.native_file.error().is_none());
            }
            1 => {
                let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
                    NativeFileEvent::PickerCompleted(
                        request,
                        Err(NativeFileError::Io("could not read".into())),
                    ),
                )));
                assert!(app.workspace.native_file.error().is_some());
                let _ = app.update(Message::View(ViewEvent::NativeFile(
                    NativeFileEvent::CloseError,
                )));
                assert!(app.workspace.native_file.error().is_none());
            }
            _ => {
                let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
                    NativeFileEvent::PickerCompleted(
                        request,
                        Ok(SelectedFile::new(
                            b"not json".to_vec(),
                            PathBuf::from("broken.json"),
                            NativeFileFormat::Json,
                        )),
                    ),
                )));
                let error = decode(NativeFileFormat::Json, b"not json").unwrap_err();
                let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
                    NativeFileEvent::Decoded(request, Err(error)),
                )));
                assert!(app.workspace.native_file.error().is_some());
                let _ = app.update(Message::View(ViewEvent::NativeFile(
                    NativeFileEvent::CloseError,
                )));
                assert!(app.workspace.native_file.error().is_none());
            }
        }
        assert_eq!(app.workspace.project.wbs, project);
        assert_eq!(app.workspace.project.definitions, definitions);
        assert_eq!(app.workspace.import.status, import_status);
        assert!(app.workspace.can_undo());
    }
}

#[test]
fn file_open_is_enabled_routed_and_guarded_by_existing_workflow_state() {
    assert!(CommandId::Open.enabled());
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::File,
    ))));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Open,
    ))));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        crate::app::workspace::native_file::Event::Open,
    )));
    assert!(app.workspace.native_file.active_request().is_some());

    for state in 0..3 {
        let mut blocked = attribute_app();
        match state {
            0 => blocked.workspace.import.status = ImportStatus::Reading,
            1 => blocked.workspace.shell.about_open = true,
            _ => {
                let _ = blocked.update(Message::View(ViewEvent::OpenAddAttribute));
            }
        }

        let _ = blocked.update(Message::View(ViewEvent::Action(Action::Execute(
            CommandId::Open,
        ))));
        let _ = blocked.update(Message::Workspace(workspace::Message::NativeFile(
            crate::app::workspace::native_file::Event::Open,
        )));
        assert!(blocked.workspace.native_file.active_request().is_none());
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn file_save_routes_existing_unnamed_and_save_as_destinations_explicitly() {
    use crate::app::workspace::native_file::{Event as NativeFileEvent, SaveStart};
    use std::path::PathBuf;
    use wbs_builder_core::persistence::NativeFileFormat;

    assert!(CommandId::Save.enabled());
    assert!(CommandId::SaveAs.enabled());
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());

    app.workspace
        .native_file
        .associate_for_test(PathBuf::from("existing.json"), NativeFileFormat::Json);
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Save,
    ))));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Save,
    )));
    assert!(matches!(
        app.workspace.native_file.active_save_start(),
        Some(SaveStart::Existing(_))
    ));
    app.workspace.native_file.cancel_active_for_test();

    let mut unnamed = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = unnamed.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Save,
    ))));
    let _ = unnamed.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Save,
    )));
    assert_eq!(
        unnamed.workspace.native_file.active_save_start(),
        Some(&SaveStart::SelectDestination)
    );
    unnamed.workspace.native_file.cancel_active_for_test();

    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::SaveAs,
    ))));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveAs,
    )));
    assert_eq!(
        app.workspace.native_file.active_save_start(),
        Some(&SaveStart::SelectDestination)
    );
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn save_failures_preserve_project_association_and_dirty_state_with_feedback() {
    use crate::app::workspace::native_file::{
        Event as NativeFileEvent, SaveCompletion, SaveIntent,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::{NativeFileError, NativeFileFormat};

    let mut app = attribute_app();
    let project = app.workspace.project.wbs.clone();
    let definitions = app.workspace.project.definitions.clone();
    app.workspace
        .native_file
        .associate_for_test(PathBuf::from("before.yaml"), NativeFileFormat::Yaml);
    app.workspace.native_file.set_dirty_for_test();
    let before = app.workspace.native_file.association().unwrap().clone();
    let request = app
        .workspace
        .native_file
        .start_save(SaveIntent::SaveAs)
        .unwrap()
        .0;

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveCompleted(
            request,
            SaveCompletion::Failed(NativeFileError::Io("disk full".into())),
        ),
    )));

    assert_eq!(app.workspace.project.wbs, project);
    assert_eq!(app.workspace.project.definitions, definitions);
    assert_eq!(app.workspace.native_file.association(), Some(&before));
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.native_file.error_is_save());
    assert!(
        app.workspace
            .native_file
            .error()
            .unwrap()
            .contains("disk full")
    );
}

#[test]
fn active_open_blocks_concurrent_project_edit_import_and_undo() {
    use crate::app::workspace::native_file::Event as NativeFileEvent;

    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    app.workspace
        .project
        .save_edit(&project::Edit::Single {
            code,
            name: "Description".into(),
            value: "edited before Open".into(),
        })
        .unwrap();
    let project = app.workspace.project.wbs.clone();
    let definitions = app.workspace.project.definitions.clone();
    let import_status = app.workspace.import.status;

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Open,
    )));
    if app.workspace.native_file.open_prompt().is_some() {
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::DoNotSaveBeforeOpen,
        )));
    }
    assert!(app.workspace.native_file.is_active());
    let _ = app.update(Message::Workspace(workspace::Message::Undo));
    let _ = app.update(Message::Workspace(workspace::Message::OpenImport));
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));

    assert!(app.workspace.native_file.is_active());
    assert_eq!(app.workspace.import.status, import_status);
    assert!(!app.workspace.shell.attributes_open);
    assert!(app.workspace.project.can_undo());
    assert_eq!(app.workspace.project.wbs, project);
    assert_eq!(app.workspace.project.definitions, definitions);
}

#[test]
fn committed_edit_makes_open_prompt_before_picker_and_escape_cancels() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Unsaved change".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));

    assert!(app.workspace.native_file.dirty());
    let prompt_focus = app.update(Message::Workspace(workspace::Message::NativeFile(
        crate::app::workspace::native_file::Event::Open,
    )));
    assert!(prompt_focus.units() >= 2);
    assert_eq!(
        app.workspace.native_file.open_prompt(),
        Some(crate::app::workspace::native_file::OpenPrompt::SaveBeforeOpen)
    );
    assert!(app.workspace.native_file.active_request().is_none());

    let escape = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::default(),
    );
    assert!(escape.units() >= 1);
    assert!(app.workspace.native_file.open_prompt().is_none());
    assert!(app.workspace.native_file.dirty());

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        crate::app::workspace::native_file::Event::Open,
    )));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        crate::app::workspace::native_file::Event::DoNotSaveBeforeOpen,
    )));
    assert!(app.workspace.native_file.active_request().is_some());
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn edit_insert_undo_import_and_verified_save_update_dirty_at_commit_boundaries() {
    use crate::app::workspace::native_file::{FileAssociation, SaveCompletion, SaveIntent};
    use std::path::PathBuf;
    use wbs_builder_core::persistence::NativeFileFormat;

    let mut app = attribute_app();
    assert!(app.workspace.native_file.dirty());
    app.workspace
        .native_file
        .associate_for_test(PathBuf::from("imported.xlsx"), NativeFileFormat::Json);
    let replacement = app.workspace.project.wbs.clone().unwrap();
    app.workspace.apply_imported_wbs(replacement).unwrap();
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.native_file.association().is_none());

    let request = app
        .workspace
        .native_file
        .start_save(SaveIntent::SaveAs)
        .unwrap()
        .0;
    let saved = FileAssociation::native(PathBuf::from("saved.json"), NativeFileFormat::Json);
    app.workspace
        .native_file
        .save_completed(request, SaveCompletion::Verified(saved))
        .unwrap();
    assert!(!app.workspace.native_file.dirty());

    app.workspace.table.selected = Some(HierarchyCode::parse("1.2").unwrap());
    Workspace::insert_row(&mut app.workspace, RowInsertion::NewParent).unwrap();
    assert!(app.workspace.native_file.dirty());
    let request = app
        .workspace
        .native_file
        .start_save(SaveIntent::Save)
        .unwrap()
        .0;
    app.workspace
        .native_file
        .save_completed(
            request,
            SaveCompletion::Verified(FileAssociation::native(
                PathBuf::from("saved.json"),
                NativeFileFormat::Json,
            )),
        )
        .unwrap();
    assert!(!app.workspace.native_file.dirty());

    let root = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    app.workspace.set_attribute_editor(AttributeEditor {
        target: AttributeTarget::Existing {
            code: root,
            name: "Abstract".into(),
        },
        value: "Changed for undo".into(),
    });
    let _ = app.workspace.save_attribute();
    assert!(app.workspace.native_file.dirty());
    let request = app
        .workspace
        .native_file
        .start_save(SaveIntent::Save)
        .unwrap()
        .0;
    app.workspace
        .native_file
        .save_completed(
            request,
            SaveCompletion::Verified(FileAssociation::native(
                PathBuf::from("saved.json"),
                NativeFileFormat::Json,
            )),
        )
        .unwrap();
    assert!(Workspace::undo(&mut app.workspace).unwrap());
    assert!(app.workspace.native_file.dirty());
}

#[test]
fn invalid_inline_draft_blocks_open_and_save_without_being_discarded() {
    let mut app = attribute_app();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, "Count".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(2, AttributeType::integer()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Count"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("not a boolean".into()),
    )));

    for event in [
        crate::app::workspace::native_file::Event::Open,
        crate::app::workspace::native_file::Event::Save,
        crate::app::workspace::native_file::Event::Close,
        crate::app::workspace::native_file::Event::New,
    ] {
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(event)));
        assert!(app.workspace.value_editor.draft.is_some());
        assert!(app.workspace.native_file.active_request().is_none());
        assert!(app.workspace.native_file.open_prompt().is_none());
        assert!(app.workspace.native_file.close_prompt().is_none());
        assert!(app.workspace.native_file.new_prompt().is_none());
        assert!(app.workspace.native_file.dirty());
    }
}

#[test]
fn file_new_menu_routes_from_startup_clean_and_dirty_states() {
    use crate::app::workspace::native_file::{Event as NativeFileEvent, NewPrompt};

    assert!(CommandId::New.enabled());
    let mut menu = ShellState::default();
    reduce(&mut menu, Action::Toggle(MenuId::File));
    reduce(&mut menu, Action::Execute(CommandId::New));
    assert_eq!(menu.menu.open_menu, None);
    assert_eq!(
        menu.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::File))
    );

    for mut app in [
        App::new(|| {}, |_| {}, project::ProjectState::default()),
        App::new(|| {}, |_| {}, project::ProjectState::new_untitled()),
    ] {
        let task = app.update(Message::View(ViewEvent::Action(Action::Execute(
            CommandId::New,
        ))));
        assert!(task.units() >= 1);
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::New,
        )));
        let wbs = app.workspace.project.wbs.as_ref().unwrap();
        assert_eq!(
            wbs.root().content.hierarchy_code,
            HierarchyCode::parse("1").unwrap()
        );
        assert!(wbs.root().children().is_empty());
        assert!(app.workspace.project.definitions.as_slice().is_empty());
        assert!(app.workspace.native_file.dirty());
        assert!(app.workspace.native_file.new_prompt().is_none());
    }

    let mut dirty = attribute_app();
    let before = dirty.workspace.project.wbs.clone();
    let _ = dirty.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::New,
    ))));
    let _ = dirty.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::New,
    )));
    assert_eq!(dirty.workspace.project.wbs, before);
    assert_eq!(
        dirty.workspace.native_file.new_prompt(),
        Some(NewPrompt::SaveBeforeNew)
    );
    assert!(dirty.workspace.native_file.active_request().is_none());
}

#[test]
fn new_commits_valid_inline_drafts_and_preserves_invalid_and_blocking_state() {
    use crate::app::workspace::native_file::Event as NativeFileEvent;

    let mut valid = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = valid.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&valid, &code),
        attribute_id: attribute_id(&valid, "Abstract"),
    })));
    let _ = valid.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Committed before New".into()),
    )));
    let _ = valid.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::New,
    )));
    assert!(valid.workspace.value_editor.draft.is_none());
    assert_eq!(
        valid
            .workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Committed before New")
    );
    assert!(valid.workspace.native_file.new_prompt().is_some());

    for blocked in 0..6 {
        let mut app = attribute_app();
        match blocked {
            0 => app.workspace.import.status = ImportStatus::Reading,
            1 => app.workspace.shell.attributes_open = true,
            2 => app.workspace.shell.about_open = true,
            3 => {
                app.workspace.set_attribute_editor(AttributeEditor {
                    target: AttributeTarget::Package {
                        code: HierarchyCode::parse("1.2").unwrap(),
                        values: Vec::new(),
                    },
                    value: String::new(),
                });
            }
            4 => {
                let _ = app.workspace.native_file.start_open();
            }
            _ => {
                app.workspace.native_file.close_error();
                app.workspace
                    .native_file
                    .start_save(crate::app::workspace::native_file::SaveIntent::SaveAs)
                    .unwrap();
            }
        }
        let project = app.workspace.project.wbs.clone();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::New,
        )));
        assert_eq!(app.workspace.project.wbs, project);
        assert!(app.workspace.native_file.new_prompt().is_none());
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn confirmed_new_replaces_all_project_state_and_retains_display_preferences() {
    use crate::app::workspace::native_file::{Event as NativeFileEvent, SaveIntent};
    use std::path::PathBuf;
    use wbs_builder_core::persistence::NativeFileFormat;

    let mut app = attribute_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    {
        app.workspace.shell.expanded = true;
    }
    app.workspace
        .native_file
        .associate_for_test(PathBuf::from("old.json"), NativeFileFormat::Json);
    app.workspace.native_file.mark_dirty();
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("old undoable edit".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert!(app.workspace.can_undo());
    app.workspace.table.selected = Some(code);
    app.workspace.table.context_menu = Some(wbs_table::Position { x: 10.0, y: 20.0 });
    app.workspace.import.status = ImportStatus::Error;
    app.workspace.import.error = Some("old import error".into());
    app.workspace.attribute_error = Some("old attribute error".into());
    app.workspace.dialog_feedback = Some("old feedback");
    let old_request = app
        .workspace
        .native_file
        .start_save(SaveIntent::Save)
        .unwrap()
        .0;
    app.workspace.native_file.cancel_active_for_test();

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::New,
    )));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::DoNotSaveBeforeNew,
    )));
    let old_root = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .id();
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::ConfirmDiscardNew,
    )));

    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_ne!(wbs.root().content.id(), old_root);
    assert_eq!(
        wbs.root().content.hierarchy_code,
        HierarchyCode::parse("1").unwrap()
    );
    assert!(wbs.root().children().is_empty());
    assert!(app.workspace.project.definitions.as_slice().is_empty());
    assert!(!app.workspace.can_undo());
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.native_file.association().is_none());
    assert!(app.workspace.native_file.display_name().is_none());
    assert!(app.workspace.native_file.format().is_none());
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.definitions_draft.is_none());
    assert!(app.workspace.table.selected.is_none());
    assert!(app.workspace.table.context_menu.is_none());
    assert_eq!(app.workspace.table.column_widths.len(), 1);
    assert!(app.workspace.attribute_error.is_none());
    assert!(app.workspace.dialog_feedback.is_none());
    assert_eq!(app.workspace.import.status, ImportStatus::Idle);
    assert!(app.workspace.import.error.is_none());
    assert!(app.workspace.native_file.open_prompt().is_none());
    assert!(app.workspace.native_file.close_prompt().is_none());
    assert!(app.workspace.native_file.new_prompt().is_none());
    assert_eq!(app.workspace.shell.view_mode, ViewMode::Tree);
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    assert!(app.workspace.shell.expanded);
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::AddAttribute)
    );
    let next_request = app
        .workspace
        .native_file
        .start_save(SaveIntent::Save)
        .unwrap()
        .0;
    assert!(next_request > old_request);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn new_installs_only_after_the_matching_verified_save_and_preserves_every_other_result() {
    use crate::app::workspace::native_file::{
        Event as NativeFileEvent, FileAssociation, SaveCompletion,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::{NativeFileError, NativeFileFormat};

    for completion in [
        SaveCompletion::Cancelled,
        SaveCompletion::Failed(NativeFileError::Io("disk full".into())),
        SaveCompletion::HandedOff,
    ] {
        let mut app = attribute_app();
        app.workspace
            .native_file
            .associate_for_test(PathBuf::from("old.yaml"), NativeFileFormat::Yaml);
        let project = app.workspace.project.wbs.clone();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::New,
        )));
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::SaveBeforeNew,
        )));
        let request = app.workspace.native_file.active_request().unwrap();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::SaveCompleted(request, completion),
        )));
        assert_eq!(app.workspace.project.wbs, project);
        assert!(app.workspace.native_file.dirty());
        assert_eq!(
            app.workspace.native_file.format(),
            Some(NativeFileFormat::Yaml)
        );
        assert_eq!(
            app.workspace.shell.menu.focused_target,
            Some(FocusTarget::Menu(MenuId::File))
        );
        assert!(!app.workspace.native_file.new_pending_after_save());
    }

    let mut app = attribute_app();
    let old_project = app.workspace.project.wbs.clone();
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::New,
    )));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveBeforeNew,
    )));
    let request = app.workspace.native_file.active_request().unwrap();
    let association = FileAssociation::native(PathBuf::from("saved.json"), NativeFileFormat::Json);
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveCompleted(request + 1, SaveCompletion::Verified(association.clone())),
    )));
    assert_eq!(app.workspace.project.wbs, old_project);
    assert!(app.workspace.native_file.new_pending_after_save());

    let success = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveCompleted(request, SaveCompletion::Verified(association)),
    )));
    assert!(success.units() >= 1);
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(
        wbs.root().content.hierarchy_code,
        HierarchyCode::parse("1").unwrap()
    );
    assert!(wbs.root().children().is_empty());
    assert!(app.workspace.project.definitions.as_slice().is_empty());
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.native_file.association().is_none());
    assert!(app.workspace.native_file.display_name().is_none());
    assert!(app.workspace.native_file.format().is_none());
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::AddAttribute)
    );
}

#[test]
fn new_prompts_are_cyclic_escapable_and_restore_focus_on_every_exit() {
    use crate::app::workspace::native_file::{Event as NativeFileEvent, NewPrompt};

    let mut app = attribute_app();
    let initial_focus = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::New,
    )));
    assert!(initial_focus.units() >= 2);
    assert_eq!(
        app.workspace.native_file.new_prompt(),
        Some(NewPrompt::SaveBeforeNew)
    );
    let forward = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Tab),
        keyboard::Modifiers::default(),
    );
    let backward = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ArrowUp),
        keyboard::Modifiers::default(),
    );
    assert!(forward.units() >= 1);
    assert!(backward.units() >= 1);
    // Native prompts keep accepting navigation keys with modifiers.
    let modified_forward = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Tab),
        keyboard::Modifiers::CTRL,
    );
    let modified_backward = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ArrowDown),
        keyboard::Modifiers::SHIFT,
    );
    assert!(modified_forward.units() >= 1);
    assert!(modified_backward.units() >= 1);
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::default(),
    );
    assert!(app.workspace.native_file.new_prompt().is_none());
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::File))
    );

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::New,
    )));
    let confirmation = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::DoNotSaveBeforeNew,
    )));
    assert!(confirmation.units() >= 2);
    assert_eq!(
        app.workspace.native_file.new_prompt(),
        Some(NewPrompt::ConfirmDiscard)
    );
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::default(),
    );
    assert!(app.workspace.project.has_content());
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::File))
    );

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::New,
    )));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::DoNotSaveBeforeNew,
    )));
    let success_focus = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::ConfirmDiscardNew,
    )));
    assert!(success_focus.units() >= 1);
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::AddAttribute)
    );
}

#[test]
fn file_close_empty_clean_dirty_cancel_and_discard_routes_are_complete() {
    use crate::app::workspace::native_file::{
        ClosePrompt, Event as NativeFileEvent, FileAssociation, SaveCompletion, SaveIntent,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::NativeFileFormat;

    assert!(CommandId::Close.enabled());
    assert_eq!(
        MenuId::File.commands(),
        &[
            CommandId::New,
            CommandId::Open,
            CommandId::Import,
            CommandId::Save,
            CommandId::SaveAs,
            CommandId::Export,
            CommandId::Close,
        ]
    );

    let mut empty = App::new(|| {}, |_| {}, project::ProjectState::default());
    let before = empty.workspace.project.native_document();
    let _ = empty.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Close,
    ))));
    let _ = empty.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Close,
    )));
    assert_eq!(empty.workspace.project.native_document(), before);
    assert!(empty.workspace.native_file.close_prompt().is_none());

    let mut clean = attribute_app();
    let request = clean
        .workspace
        .native_file
        .start_save(SaveIntent::SaveAs)
        .unwrap()
        .0;
    clean.workspace.native_file.save_completed(
        request,
        SaveCompletion::Verified(FileAssociation::native(
            PathBuf::from("clean.json"),
            NativeFileFormat::Json,
        )),
    );
    let _ = clean.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Close,
    )));
    assert!(!clean.workspace.project.has_content());

    let mut dirty = attribute_app();
    let task = dirty.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Close,
    )));
    assert!(task.units() >= 2);
    assert_eq!(
        dirty.workspace.native_file.close_prompt(),
        Some(ClosePrompt::SaveBeforeClose)
    );
    let navigation = dirty.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Tab),
        keyboard::Modifiers::default(),
    );
    assert!(navigation.units() >= 1);
    let escape = dirty.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::default(),
    );
    assert!(escape.units() >= 1);
    assert!(dirty.workspace.project.has_content());
    assert!(dirty.workspace.native_file.close_prompt().is_none());

    let _ = dirty.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Close,
    )));
    let _ = dirty.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::DoNotSaveBeforeClose,
    )));
    assert_eq!(
        dirty.workspace.native_file.close_prompt(),
        Some(ClosePrompt::ConfirmDiscard)
    );
    let navigation = dirty.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Tab),
        keyboard::Modifiers::SHIFT,
    );
    assert!(navigation.units() >= 1);
    let task = dirty.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::default(),
    );
    assert!(task.units() >= 1);
    assert!(dirty.workspace.project.has_content());

    let _ = dirty.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Close,
    )));
    let _ = dirty.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::DoNotSaveBeforeClose,
    )));
    let _ = dirty.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::ConfirmDiscardClose,
    )));
    assert!(!dirty.workspace.project.has_content());
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn close_save_only_resets_after_matching_verified_completion() {
    use crate::app::workspace::native_file::{
        Event as NativeFileEvent, FileAssociation, SaveCompletion,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::NativeFileFormat;

    let mut app = attribute_app();
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Close,
    )));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveBeforeClose,
    )));
    let request = app.workspace.native_file.active_request().unwrap();

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveCompleted(
            request + 1,
            SaveCompletion::Verified(FileAssociation::native(
                PathBuf::from("stale.json"),
                NativeFileFormat::Json,
            )),
        ),
    )));
    assert!(app.workspace.project.has_content());
    assert!(app.workspace.native_file.close_pending_after_save());

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveCompleted(
            request,
            SaveCompletion::Verified(FileAssociation::native(
                PathBuf::from("saved.json"),
                NativeFileFormat::Json,
            )),
        ),
    )));
    assert!(!app.workspace.project.has_content());
    assert!(!app.workspace.native_file.dirty());
    assert!(app.workspace.native_file.association().is_none());
}

#[test]
fn close_commits_a_valid_inline_draft_before_prompting() {
    use crate::app::workspace::native_file::Event as NativeFileEvent;

    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Committed before Close".into()),
    )));

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Close,
    )));

    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Committed before Close")
    );
    assert!(app.workspace.native_file.close_prompt().is_some());
    assert!(app.workspace.can_undo());
}

#[test]
fn close_preserves_project_after_save_cancel_failure_and_handoff() {
    use crate::app::workspace::native_file::{Event as NativeFileEvent, SaveCompletion};
    use wbs_builder_core::persistence::NativeFileError;

    for completion in [
        SaveCompletion::Cancelled,
        SaveCompletion::Failed(NativeFileError::Io("disk full".into())),
        SaveCompletion::HandedOff,
    ] {
        let mut app = attribute_app();
        let project = app.workspace.project.wbs.clone();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::Close,
        )));
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::SaveBeforeClose,
        )));
        let request = app.workspace.native_file.active_request().unwrap();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::SaveCompleted(request, completion),
        )));
        assert_eq!(app.workspace.project.wbs, project);
        assert!(app.workspace.native_file.dirty());
        assert!(!app.workspace.native_file.close_pending_after_save());
    }
}

#[test]
fn close_reset_is_atomic_preserves_preferences_and_rejects_stale_requests() {
    use crate::app::workspace::native_file::SaveIntent;

    let mut app = attribute_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    {
        app.workspace.shell.expanded = true;
    }
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("undoable".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert!(app.workspace.can_undo());
    app.workspace.table.selected = Some(code);
    app.workspace.table.context_menu = Some(wbs_table::Position { x: 10.0, y: 20.0 });
    app.workspace.import.status = ImportStatus::Error;
    app.workspace.import.error = Some("old import error".into());
    app.workspace.attribute_error = Some("old attribute error".into());
    app.workspace.dialog_feedback = Some("old feedback");
    app.workspace.shell.attributes_open = true;
    app.workspace.shell.about_open = true;
    let previous_request = app
        .workspace
        .native_file
        .start_save(SaveIntent::SaveAs)
        .unwrap()
        .0;
    app.workspace.reset_after_close();

    assert!(!app.workspace.project.has_content());
    assert!(!app.workspace.can_undo());
    assert!(app.workspace.table.selected.is_none());
    assert!(app.workspace.table.context_menu.is_none());
    assert!(app.workspace.table.column_widths.is_empty());
    assert!(app.workspace.definitions_draft.is_none());
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(app.workspace.import.status, ImportStatus::Idle);
    assert!(app.workspace.import.error.is_none());
    assert!(app.workspace.attribute_error.is_none());
    assert!(app.workspace.dialog_feedback.is_none());
    assert!(!app.workspace.shell.attributes_open);
    assert!(!app.workspace.shell.about_open);
    assert_eq!(app.workspace.shell.view_mode, ViewMode::Tree);
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    assert!(app.workspace.shell.expanded);
    assert!(app.workspace.native_file.active_request().is_none());
    assert!(app.workspace.native_file.open_prompt().is_none());
    assert!(app.workspace.native_file.close_prompt().is_none());
    assert!(app.workspace.native_file.format().is_none());
    assert!(app.workspace.native_file.display_name().is_none());
    assert!(!app.workspace.native_file.dirty());

    let next = app
        .workspace
        .native_file
        .start_save(SaveIntent::Save)
        .unwrap()
        .0;
    assert!(next > previous_request);
}

#[test]
fn close_is_guarded_by_import_editor_and_modal_operations() {
    use crate::app::workspace::native_file::Event as NativeFileEvent;

    for blocked in 0..5 {
        let mut app = attribute_app();
        match blocked {
            0 => app.workspace.import.status = ImportStatus::Reading,
            1 => app.workspace.shell.attributes_open = true,
            2 => app.workspace.shell.about_open = true,
            3 => {
                let code = HierarchyCode::parse("1.2").unwrap();
                app.workspace.set_attribute_editor(AttributeEditor {
                    target: AttributeTarget::Package {
                        code,
                        values: Vec::new(),
                    },
                    value: String::new(),
                });
            }
            _ => {
                let _ = app.workspace.native_file.start_open();
            }
        }
        let project = app.workspace.project.wbs.clone();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::Close,
        )));
        assert_eq!(app.workspace.project.wbs, project);
        assert!(app.workspace.native_file.close_prompt().is_none());
    }
}

#[test]
fn close_routing_preserves_open_save_save_as_import_and_window_command_paths() {
    use crate::app::workspace::native_file::Event as NativeFileEvent;

    let mut open = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = open.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Open,
    ))));
    let _ = open.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Open,
    )));
    assert!(open.workspace.native_file.active_request().is_some());

    for command in [CommandId::Save, CommandId::SaveAs] {
        let mut save = App::new(|| {}, |_| {}, project::ProjectState::default());
        let _ = save.update(Message::View(ViewEvent::Action(Action::Execute(command))));
        let event = if command == CommandId::Save {
            NativeFileEvent::Save
        } else {
            NativeFileEvent::SaveAs
        };
        let _ = save.update(Message::Workspace(workspace::Message::NativeFile(event)));
        assert!(save.workspace.native_file.active_request().is_some());
    }

    let mut import = App::new(|| {}, |_| {}, project::ProjectState::default());
    let task = import.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Import,
    ))));
    assert_eq!(task.units(), 1);
    assert_eq!(import.workspace.import.status, ImportStatus::Idle);

    #[cfg(target_os = "windows")]
    {
        let mut window = attribute_app();
        window.window_id = Some(window::Id::unique());
        let outcome = window.workspace.handle_menu_view(
            crate::ui::components::stdwidget_menu_bar::Message::WindowControl(
                WindowControl::Minimize,
            ),
        );
        assert!(matches!(outcome, workspace::ActionOutcome::Window(_)));
    }
}

#[test]
fn new_does_not_reroute_existing_file_import_or_window_commands() {
    use crate::app::workspace::native_file::{
        ClosePrompt, Event as NativeFileEvent, OpenPrompt, SaveStart,
    };

    let fresh_after_new = || {
        let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
        let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
            CommandId::New,
        ))));
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::New,
        )));
        assert!(app.workspace.project.has_content());
        assert!(app.workspace.native_file.dirty());
        assert!(app.workspace.native_file.association().is_none());
        app
    };

    let mut open = fresh_after_new();
    let _ = open.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Open,
    ))));
    let _ = open.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Open,
    )));
    assert_eq!(
        open.workspace.native_file.open_prompt(),
        Some(OpenPrompt::SaveBeforeOpen)
    );
    assert!(open.workspace.native_file.new_prompt().is_none());
    let _ = open.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::DoNotSaveBeforeOpen,
    )));
    assert!(open.workspace.native_file.active_request().is_some());

    let mut close = fresh_after_new();
    let _ = close.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Close,
    ))));
    let _ = close.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Close,
    )));
    assert_eq!(
        close.workspace.native_file.close_prompt(),
        Some(ClosePrompt::SaveBeforeClose)
    );
    assert!(close.workspace.native_file.new_prompt().is_none());

    for (command, event) in [
        (CommandId::Save, NativeFileEvent::Save),
        (CommandId::SaveAs, NativeFileEvent::SaveAs),
    ] {
        let mut save = fresh_after_new();
        let _ = save.update(Message::View(ViewEvent::Action(Action::Execute(command))));
        let _ = save.update(Message::Workspace(workspace::Message::NativeFile(event)));
        assert_eq!(
            save.workspace.native_file.active_save_start(),
            Some(&SaveStart::SelectDestination)
        );
        assert!(save.workspace.native_file.new_prompt().is_none());
    }

    let mut import = fresh_after_new();
    let _ = import.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Import,
    ))));
    let _ = import.update(Message::Workspace(workspace::Message::OpenImport));
    assert_eq!(import.workspace.import.status, ImportStatus::Reading);
    assert!(import.workspace.native_file.new_prompt().is_none());

    #[cfg(target_os = "windows")]
    {
        let mut window = fresh_after_new();
        window.window_id = Some(window::Id::unique());
        let _ = window.update(Message::View(ViewEvent::Menu(
            crate::ui::components::stdwidget_menu_bar::Message::WindowControl(WindowControl::Close),
        )));
        assert_eq!(
            window.workspace.shell.menu.focused_target,
            Some(FocusTarget::Window(WindowControl::Close))
        );
        assert!(window.workspace.native_file.new_prompt().is_none());
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn stale_completions_do_not_cross_dirty_save_open_prompts() {
    use crate::app::workspace::native_file::{
        Event as NativeFileEvent, FileAssociation, SaveCompletion,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::NativeFileFormat;

    let mut app = attribute_app();
    app.workspace.native_file.set_dirty_for_test();
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::Open,
    )));
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveBeforeOpen,
    )));
    let request = app.workspace.native_file.active_request().unwrap();
    let stale = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveCompleted(
            request + 1,
            SaveCompletion::Verified(FileAssociation::native(
                PathBuf::from("stale.json"),
                NativeFileFormat::Json,
            )),
        ),
    )));
    assert_eq!(stale.units(), 0);
    assert!(app.workspace.native_file.open_prompt().is_none());
    assert!(app.workspace.native_file.dirty());

    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveCompleted(
            request,
            SaveCompletion::Verified(FileAssociation::native(
                PathBuf::from("saved.json"),
                NativeFileFormat::Json,
            )),
        ),
    )));
    assert_eq!(
        app.workspace.native_file.open_prompt(),
        Some(crate::app::workspace::native_file::OpenPrompt::ContinueAfterSave)
    );
    let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
        NativeFileEvent::SaveCompleted(request, SaveCompletion::Cancelled),
    )));
    assert_eq!(
        app.workspace.native_file.open_prompt(),
        Some(crate::app::workspace::native_file::OpenPrompt::ContinueAfterSave)
    );
}

#[test]
fn empty_definitions_open_on_both_routes_as_one_unpersisted_draft() {
    for menu_route in [false, true] {
        let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
        let task = if menu_route {
            let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
                MenuId::Edit,
            ))));
            app.update(Message::View(ViewEvent::Action(Action::Execute(
                CommandId::Attributes,
            ))))
        } else {
            app.update(crate::view::route_event(ViewEvent::OpenAddAttribute))
        };

        assert_eq!(task.units(), 1);
        assert!(matches!(
            crate::view::route_event(ViewEvent::OpenAddAttribute),
            Message::Workspace(workspace::Message::OpenAddAttribute)
        ));
        assert!(app.workspace.shell.attributes_open);
        let draft = app.workspace.definitions_draft.as_ref().unwrap();
        assert_eq!(draft.row_count(), 1);
        assert_eq!(draft.initial_focus_index(), Some(0));
        assert!(app.workspace.project.definitions.as_slice().is_empty());
        assert_eq!(
            app.workspace.definition_opener,
            Some(if menu_route {
                workspace::DefinitionOpener::EditMenu
            } else {
                workspace::DefinitionOpener::AddAttribute
            })
        );
        let close = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::Cancel,
        )));
        assert_eq!(close.units(), 1);
        assert_eq!(app.workspace.definition_opener, None);
    }
}

#[test]
fn empty_draft_validation_save_cancel_escape_and_reopen_are_atomic() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));

    let invalid = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(invalid.units(), 2);
    assert!(app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .row_count(),
        1
    );
    assert!(app.workspace.project.definitions.as_slice().is_empty());

    let cancel = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert_eq!(cancel.units(), 1);
    assert!(!app.workspace.shell.attributes_open);
    assert!(app.workspace.definitions_draft.is_none());
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::AddAttribute)
    );
    assert_eq!(
        app.workspace.dialog_feedback,
        Some("Attribute changes cancelled.")
    );

    let reopen = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(reopen.units(), 1);
    assert!(app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .row_count(),
        1
    );
    let escape = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(escape.units(), 1);
    assert!(!app.workspace.shell.attributes_open);
    assert!(app.workspace.project.definitions.as_slice().is_empty());

    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Description".into()),
    )));
    let save = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(save.units(), 1);
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(app.workspace.project.definitions.as_slice().len(), 1);
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].name,
        "Description"
    );
    assert!(matches!(
        app.workspace.project.definitions.as_slice()[0].kind,
        crate::model::AttributeType::Text { .. }
    ));
}

#[test]
fn saved_definitions_open_without_an_extra_draft_row() {
    for menu_route in [false, true] {
        let mut project = project::ProjectState::default();
        project.definitions.insert_text(0, "Existing").unwrap();
        let mut app = App::new(|| {}, |_| {}, project);

        let task = if menu_route {
            let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
                MenuId::Edit,
            ))));
            app.update(Message::View(ViewEvent::Action(Action::Execute(
                CommandId::Attributes,
            ))))
        } else {
            app.update(crate::view::route_event(ViewEvent::OpenAddAttribute))
        };

        assert!(task.units() > 1);
        assert_eq!(
            app.workspace
                .definitions_draft
                .as_ref()
                .unwrap()
                .row_count(),
            1
        );
        assert_eq!(
            app.workspace
                .definitions_draft
                .as_ref()
                .unwrap()
                .initial_focus_index(),
            None
        );
    }
}

#[test]
fn child_settings_escape_does_not_cancel_the_attributes_draft() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(0, AttributeType::yes_no()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));

    let escape = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );

    assert_eq!(escape.units(), 2);
    assert!(app.workspace.shell.attributes_open);
    assert!(app.workspace.definitions_draft.is_some());
    assert_eq!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .row_count(),
        1
    );
    assert!(app.workspace.project.definitions.as_slice().is_empty());
}

#[test]
fn emoticon_child_apply_is_staged_and_parent_cancel_or_save_is_atomic_without_wbs() {
    use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId};
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use crate::ui::components::stdwidget_emoticon_settings as emoticon;

    let id = EmoticonOptionId::new();
    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Status").unwrap();
    project
        .definitions
        .set_emoticon_settings(
            0,
            vec![EmoticonOption {
                id,
                emoticon: EMOTICON_PALETTE[0].into(),
                description: "Blocked".into(),
            }],
            None,
        )
        .unwrap();
    let original = project.definitions.clone();
    let mut app = App::new(|| {}, |_| {}, project);

    for save_parent in [false, true] {
        let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::OpenTypeSettings(0),
        )));
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::EmoticonSettings(emoticon::Event::Description(
                id,
                " Ready ".into(),
            )),
        )));
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::EmoticonSettings(emoticon::Event::Dialog(
                DialogAction::Save,
            )),
        )));
        assert_eq!(app.workspace.project.definitions, original);
        let action = if save_parent {
            definitions_editor::Event::Save
        } else {
            definitions_editor::Event::Cancel
        };
        let _ = app.update(Message::View(ViewEvent::Definition(action)));
        assert!(!app.workspace.shell.attributes_open);
        if !save_parent {
            assert_eq!(app.workspace.project.definitions, original);
        }
    }
    let AttributeType::Emoticon { options } = &app.workspace.project.definitions.as_slice()[0].kind
    else {
        panic!("expected Emoticon definition");
    };
    assert_eq!(options[0].id, id);
    assert_eq!(options[0].description, "Ready");
    assert!(app.workspace.project.wbs.is_none());
}

#[test]
fn emoticon_failed_parent_save_keeps_staged_draft_and_project_unchanged() {
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use crate::ui::components::stdwidget_emoticon_settings as emoticon;

    let mut app = attribute_app();
    let original_definitions = app.workspace.project.definitions.clone();
    let original_wbs = app.workspace.project.wbs.clone();
    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(0, AttributeType::Emoticon { options: vec![] }),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::EmoticonSettings(emoticon::Event::Dialog(DialogAction::Save)),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(app.workspace.shell.attributes_open);
    let draft = app.workspace.definitions_draft.as_ref().unwrap();
    assert!(
        draft
            .error
            .as_ref()
            .is_some_and(|error| error.contains("nonempty"))
    );
    assert_eq!(app.workspace.project.definitions, original_definitions);
    assert_eq!(app.workspace.project.wbs, original_wbs);
}

#[test]
fn emoticon_parent_save_rechecks_usage_after_child_staging() {
    use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId, WorkPackageSeed};
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use crate::ui::components::stdwidget_emoticon_settings as emoticon;
    use tree_struct::NodeBuilder;

    let code = HierarchyCode::parse("1").unwrap();
    let mut wbs = WorkBreakdownStructure::new(
        NodeBuilder::new(WorkPackageSeed::new(code.clone(), vec![String::new()])).build(),
        vec!["Status".into()],
    )
    .unwrap();
    let removed = EmoticonOptionId::new();
    let kept = EmoticonOptionId::new();
    let mut definitions = wbs.definitions().clone();
    definitions
        .set_emoticon_settings(
            0,
            vec![
                EmoticonOption {
                    id: removed,
                    emoticon: EMOTICON_PALETTE[0].into(),
                    description: "Blocked".into(),
                },
                EmoticonOption {
                    id: kept,
                    emoticon: EMOTICON_PALETTE[2].into(),
                    description: "Ready".into(),
                },
            ],
            None,
        )
        .unwrap();
    wbs.apply_definitions(definitions.clone()).unwrap();
    let mut project = project::ProjectState::default();
    project.definitions = definitions.clone();
    project.wbs = Some(wbs);
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::EmoticonSettings(emoticon::Event::Remove(removed)),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::EmoticonSettings(emoticon::Event::Dialog(DialogAction::Save)),
    )));
    app.workspace
        .project
        .wbs
        .as_mut()
        .unwrap()
        .set_attribute(&code, "Status", removed.to_string())
        .unwrap();
    let before = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(app.workspace.shell.attributes_open);
    assert!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .error
            .is_some()
    );
    assert_eq!(app.workspace.project.definitions, definitions);
    assert_eq!(app.workspace.project.wbs, before);
}

#[test]
fn emoticon_grid_and_tree_select_clear_and_preserve_drafts() {
    use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId, WorkPackageSeed};
    use crate::ui::components::stdwidget_wbs_table::WbsTable;
    use tree_struct::NodeBuilder;

    let code = HierarchyCode::parse("1").unwrap();
    let mut wbs = WorkBreakdownStructure::new(
        NodeBuilder::new(WorkPackageSeed::new(code.clone(), vec![String::new()])).build(),
        vec!["Status".into()],
    )
    .unwrap();
    let id = EmoticonOptionId::new();
    let mut definitions = wbs.definitions().clone();
    definitions
        .set_emoticon_settings(
            0,
            vec![EmoticonOption {
                id,
                emoticon: EMOTICON_PALETTE[2].into(),
                description: "Ready".into(),
            }],
            None,
        )
        .unwrap();
    wbs.apply_definitions(definitions.clone()).unwrap();
    let mut project = project::ProjectState::default();
    project.definitions = definitions;
    project.wbs = Some(wbs);
    let mut app = App::new(|| {}, |_| {}, project);
    app.workspace
        .table
        .reset(app.workspace.project.wbs.as_ref().unwrap());
    let package_id = package_id(&app, &code);
    let attribute_id = attribute_id(&app, "Status");
    let selected = id.to_string();
    for (value, expected) in [(selected.as_str(), selected.as_str()), ("", "")] {
        let _ = app.update(Message::View(ViewEvent::Table(
            TableEvent::ChooseAttribute {
                package_id,
                attribute_id,
                value: value.into(),
            },
        )));
        assert_eq!(
            app.workspace
                .project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&code, "Status"),
            Some(expected)
        );
    }
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some(selected.as_str())
    );

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id,
            value: String::new(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Cancel)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some(selected.as_str())
    );
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id,
            value: String::new(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("")
    );
}

#[test]
fn emoticon_edit_of_used_option_keeps_work_package_identity() {
    use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId, WorkPackageSeed};
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use crate::ui::components::stdwidget_emoticon_settings as emoticon;
    use crate::ui::components::stdwidget_wbs_table::WbsTable;
    use tree_struct::NodeBuilder;

    let code = HierarchyCode::parse("1").unwrap();
    let mut wbs = WorkBreakdownStructure::new(
        NodeBuilder::new(WorkPackageSeed::new(code.clone(), vec![String::new()])).build(),
        vec!["Status".into()],
    )
    .unwrap();
    let id = EmoticonOptionId::new();
    let mut definitions = wbs.definitions().clone();
    definitions
        .set_emoticon_settings(
            0,
            vec![EmoticonOption {
                id,
                emoticon: EMOTICON_PALETTE[0].into(),
                description: "Blocked".into(),
            }],
            None,
        )
        .unwrap();
    wbs.apply_definitions(definitions.clone()).unwrap();
    wbs.set_attribute(&code, "Status", id.to_string()).unwrap();
    let mut project = project::ProjectState::default();
    project.definitions = definitions;
    project.wbs = Some(wbs);
    let mut app = App::new(|| {}, |_| {}, project);
    app.workspace
        .table
        .reset(app.workspace.project.wbs.as_ref().unwrap());
    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    for event in [
        emoticon::Event::Icon(id, EMOTICON_PALETTE[2].into()),
        emoticon::Event::Description(id, "Ready".into()),
        emoticon::Event::Dialog(DialogAction::Save),
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::EmoticonSettings(event),
        )));
    }
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some(id.to_string().as_str())
    );
    let AttributeType::Emoticon { options } = &app.workspace.project.definitions.as_slice()[0].kind
    else {
        panic!("expected Emoticon definition");
    };
    assert_eq!(options[0].id, id);
    assert_eq!(options[0].emoticon, EMOTICON_PALETTE[2]);
    assert_eq!(options[0].description, "Ready");
}

#[test]
fn emoticon_picker_escape_is_routed_before_child_cancel() {
    use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId};
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use crate::ui::components::stdwidget_emoticon_settings as emoticon;

    let id = EmoticonOptionId::new();
    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Status").unwrap();
    project
        .definitions
        .set_emoticon_settings(
            0,
            vec![EmoticonOption {
                id,
                emoticon: EMOTICON_PALETTE[0].into(),
                description: "Blocked".into(),
            }],
            None,
        )
        .unwrap();
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::EmoticonSettings(emoticon::Event::Toggle(
            emoticon::Picker::Icon(id),
        )),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ArrowDown),
        keyboard::Modifiers::empty(),
    );
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    assert!(app.workspace.shell.attributes_open);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::EmoticonSettings(emoticon::Event::Description(
            id,
            "Changed".into(),
        )),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::EmoticonSettings(emoticon::Event::Dialog(DialogAction::Save)),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let AttributeType::Emoticon { options } = &app.workspace.project.definitions.as_slice()[0].kind
    else {
        panic!("expected Emoticon definition");
    };
    assert_eq!(options[0].emoticon, EMOTICON_PALETTE[0]);
    assert_eq!(options[0].description, "Changed");
}

#[test]
fn captured_child_settings_escape_reaches_editor_without_closing_parent() {
    use iced::event::Status;

    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(0, AttributeType::yes_no()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    let escape = keyboard::Key::Named(keyboard::key::Named::Escape);
    let event = Event::Keyboard(keyboard::Event::KeyPressed {
        key: escape.clone(),
        modified_key: escape,
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    });
    let message = forward_editor_escape(event, Status::Captured, window::Id::unique())
        .expect("captured Escape is forwarded");

    assert_eq!(app.update(message).units(), 2);
    assert!(app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .row_count(),
        1
    );
    assert!(app.workspace.project.definitions.as_slice().is_empty());
}

#[test]
fn every_close_restores_logical_focus_and_reopens_from_its_opener() {
    #[derive(Clone, Copy)]
    enum Close {
        Save,
        Cancel,
        Escape,
    }

    for menu_route in [false, true] {
        for close in [Close::Save, Close::Cancel, Close::Escape] {
            let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
            let _ = if menu_route {
                let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
                    MenuId::Edit,
                ))));
                app.update(Message::View(ViewEvent::Action(Action::Execute(
                    CommandId::Attributes,
                ))))
            } else {
                app.update(crate::view::route_event(ViewEvent::OpenAddAttribute))
            };
            if matches!(close, Close::Save) {
                let _ = app.update(Message::View(ViewEvent::Definition(
                    definitions_editor::Event::Name(0, "Description".into()),
                )));
            }

            let task = match close {
                Close::Save => app.update(Message::View(ViewEvent::Definition(
                    definitions_editor::Event::Save,
                ))),
                Close::Cancel => app.update(Message::View(ViewEvent::Definition(
                    definitions_editor::Event::Cancel,
                ))),
                Close::Escape => app.handle_key(
                    keyboard::Key::Named(keyboard::key::Named::Escape),
                    keyboard::Modifiers::empty(),
                ),
            };

            assert_eq!(task.units(), 1);
            assert!(!app.workspace.shell.attributes_open);
            assert_eq!(
                app.workspace.definition_opener.as_ref(),
                None,
                "close must clear opener identity"
            );
            let expected = if menu_route {
                FocusTarget::Menu(MenuId::Edit)
            } else {
                FocusTarget::AddAttribute
            };
            assert_eq!(app.workspace.shell.menu.focused_target, Some(expected));

            let enter = app.handle_key(
                keyboard::Key::Named(keyboard::key::Named::Enter),
                keyboard::Modifiers::empty(),
            );
            if menu_route {
                assert_eq!(app.workspace.shell.menu.open_menu, Some(MenuId::Edit));
                assert!(!app.workspace.shell.attributes_open);
                assert_eq!(enter.units(), 0);
            } else {
                assert!(app.workspace.shell.attributes_open);
                assert_eq!(
                    enter.units(),
                    if matches!(close, Close::Save) { 3 } else { 1 }
                );
            }
        }
    }
}

#[test]
fn menu_open_chains_inline_commit_before_saved_definition_focus() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let package = package_id(&app, &code);
    let attribute = attribute_id(&app, "Abstract");
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package,
        attribute_id: attribute,
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Committed before opening".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::Edit,
    ))));

    let open = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Attributes,
    ))));

    assert_eq!(open.units(), 4);
    assert!(app.workspace.shell.attributes_open);
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Committed before opening")
    );
    assert_eq!(
        app.workspace.definition_opener,
        Some(workspace::DefinitionOpener::EditMenu)
    );
}

#[test]
fn application_uses_injected_project_definitions() {
    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Injected").unwrap();
    let mut app = App::new(|| {}, |_| {}, project);

    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    assert!(app.workspace.shell.attributes_open);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Renamed".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].name,
        "Renamed"
    );
}

#[test]
fn integer_settings_dialog_routes_through_application_and_saves() {
    use crate::ui::components::stdwidget_integer_settings as integer_settings;

    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Count").unwrap();
    project
        .definitions
        .set_integer_settings(0, None, None, String::new())
        .unwrap();
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Select(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    for event in [
        integer_settings::Event::Minimum("3".into()),
        integer_settings::Event::Maximum("9".into()),
        integer_settings::Event::Default("5".into()),
        integer_settings::Event::Dialog(DialogAction::Save),
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::IntegerSettings(event),
        )));
    }
    assert!(app.workspace.shell.attributes_open);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    let definition = &app.workspace.project.definitions.as_slice()[0];
    assert_eq!(
        definition.kind,
        crate::model::AttributeType::Integer {
            min: Some(3),
            max: Some(9)
        }
    );
    assert_eq!(definition.default_value, "5");
}

#[test]
fn text_settings_child_save_stages_until_parent_save_and_cancel_preserves_parent() {
    use crate::ui::components::stdwidget_text_settings as text_settings;

    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Summary").unwrap();
    project
        .definitions
        .set_text_settings(0, Some(1), Some(8))
        .unwrap();
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    for event in [
        text_settings::Event::Minimum("2".into()),
        text_settings::Event::Maximum("5".into()),
        text_settings::Event::Dialog(DialogAction::Save),
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::TextSettings(event),
        )));
    }

    assert!(app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].default_value,
        ""
    );

    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::TextSettings(text_settings::Event::Dialog(DialogAction::Cancel)),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));

    let definition = &app.workspace.project.definitions.as_slice()[0];
    assert!(definition.default_value.is_empty());
    assert_eq!(
        definition.kind,
        crate::model::AttributeType::Text {
            min_length: Some(2),
            max_length: Some(5),
        }
    );
}

#[test]
fn number_settings_save_after_changing_new_yes_no_definition() {
    use crate::ui::components::stdwidget_number_settings as number_settings;

    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Amount").unwrap();
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for kind in [AttributeType::yes_no(), AttributeType::number()] {
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::Kind(0, kind),
        )));
    }
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::NumberSettings(number_settings::Event::Dialog(
            DialogAction::Save,
        )),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].default_value,
        "0.00"
    );
}

#[test]
fn number_settings_enter_navigates_and_control_enter_stages() {
    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Amount").unwrap();
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(0, AttributeType::number()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    let task = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(task.units(), 2);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(app.workspace.shell.attributes_open);
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::CTRL,
    );
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert!(matches!(
        app.workspace.project.definitions.as_slice()[0].kind,
        crate::model::AttributeType::Number { .. }
    ));
}

#[test]
fn currency_settings_route_through_app_and_stage_before_commit() {
    use crate::ui::components::stdwidget_currency_settings as currency_settings;

    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Cost").unwrap();
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::Kind(0, AttributeType::currency()),
        definitions_editor::Event::OpenTypeSettings(0),
        definitions_editor::Event::CurrencySettings(currency_settings::Event::Currency(
            currency_settings::CurrencyChoice(iso_currency::Currency::EUR),
        )),
        definitions_editor::Event::CurrencySettings(currency_settings::Event::Default("1".into())),
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    let task = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(task.units(), 2);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(matches!(
        app.workspace.project.definitions.as_slice()[0].kind,
        crate::model::AttributeType::Text { .. }
    ));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::CTRL,
    );
    assert!(matches!(
        app.workspace.project.definitions.as_slice()[0].kind,
        crate::model::AttributeType::Text { .. }
    ));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert!(matches!(
        app.workspace.project.definitions.as_slice()[0].kind,
        crate::model::AttributeType::Currency {
            currency: iso_currency::Currency::EUR,
            ..
        }
    ));
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].default_value,
        "1.00"
    );
}

#[test]
fn choice_default_is_selected_after_changing_from_a_number() {
    use crate::ui::components::stdwidget_choice_settings as choice_settings;

    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Status").unwrap();
    project
        .definitions
        .set_number_settings(0, 2, None, None, "4".into())
        .unwrap();
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::Kind(0, AttributeType::choice()),
        definitions_editor::Event::OpenTypeSettings(0),
        definitions_editor::Event::ChoiceSettings(choice_settings::Event::Choices(
            "Open, Done".into(),
        )),
        definitions_editor::Event::ChoiceSettings(choice_settings::Event::Default("Open".into())),
        definitions_editor::Event::ChoiceSettings(choice_settings::Event::Dialog(
            DialogAction::Save,
        )),
        definitions_editor::Event::Save,
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    assert!(!app.workspace.shell.attributes_open);
    let definition = &app.workspace.project.definitions.as_slice()[0];
    assert_eq!(
        definition.kind,
        crate::model::AttributeType::Choice {
            choices: vec!["Open".into(), "Done".into()]
        }
    );
    assert_eq!(definition.default_value, "Open");
}

#[test]
fn boolean_settings_dialog_routes_through_application_and_saves() {
    use crate::ui::components::stdwidget_boolean_settings as boolean_settings;

    let mut project = project::ProjectState::default();
    project.definitions.insert_text(0, "Flag").unwrap();
    let mut app = App::new(|| {}, |_| {}, project);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(0, AttributeType::yes_no()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(0),
    )));
    for event in [
        boolean_settings::Event::Default("1".into()),
        boolean_settings::Event::Dialog(DialogAction::Save),
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::BooleanSettings(event),
        )));
    }
    assert!(app.workspace.shell.attributes_open);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    let definition = &app.workspace.project.definitions.as_slice()[0];
    assert_eq!(definition.kind, crate::model::AttributeType::YesNo);
    assert_eq!(definition.default_value, "Yes");
}

#[cfg(target_os = "windows")]
#[test]
fn title_bar_switches_both_ways_from_view_menu() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.window_id = Some(window::Id::unique());

    assert!(!app.workspace.shell.expanded);
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::View,
    ))));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::ToggleExpanded,
    ))));
    assert!(app.workspace.shell.expanded);
    assert_eq!(app.workspace.shell.menu.open_menu, None);
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::View))
    );

    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::View,
    ))));
    let _ = app.update(Message::View(ViewEvent::Action(Action::MoveCommand(true))));
    let _ = app.update(Message::View(ViewEvent::Action(Action::MoveCommand(true))));
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::Command(CommandId::ToggleExpanded))
    );
    let _ = app.update(Message::View(ViewEvent::Action(Action::Activate)));
    assert!(!app.workspace.shell.expanded);
    assert_eq!(app.workspace.shell.menu.open_menu, None);
    reduce(&mut app.workspace.shell, Action::FocusEntered(true));
    reduce(&mut app.workspace.shell, Action::Tab(false));
    assert_eq!(app.workspace.shell.menu.focused_target, None);
}

#[cfg(target_os = "windows")]
#[test]
fn title_bar_does_not_change_without_window_or_view_menu() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::View,
    ))));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::ToggleExpanded,
    ))));
    assert!(!app.workspace.shell.expanded);

    app.window_id = Some(window::Id::unique());
    app.workspace.shell.menu.open_menu = None;
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::ToggleExpanded,
    ))));
    assert!(!app.workspace.shell.expanded);
}

#[test]
fn failed_import_preserves_existing_work_packages() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace.project.wbs = Some(
        WorkBreakdownStructure::new(
            tree_struct::NodeBuilder::new(crate::model::WorkPackageSeed::new(
                crate::model::HierarchyCode::parse("1").unwrap(),
                vec!["Existing".to_owned(), String::new()],
            ))
            .build(),
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap(),
    );
    let before = app.workspace.project.wbs.clone();
    app.workspace
        .apply_import_result(Err("Selected file could not be read.".to_owned()));
    assert_eq!(app.workspace.project.wbs, before);
    assert_eq!(app.workspace.import.status, ImportStatus::Error);
    assert!(app.workspace.import.error.is_some());
    app.workspace
        .apply_import_result(Ok(b"not a workbook".to_vec()));
    assert_eq!(app.workspace.project.wbs, before);
    assert_eq!(app.workspace.import.status, ImportStatus::Error);
}

#[test]
fn definition_boundary_rejects_malformed_emoticons_without_changing_projects() {
    use crate::model::{AttributeDefinition, EmoticonOption, EmoticonOptionId};

    for with_wbs in [false, true] {
        let mut project = if with_wbs {
            project::ProjectState::new_untitled()
        } else {
            project::ProjectState::default()
        };
        let mut initial = project.definitions.clone();
        initial.insert_text(0, "Status").unwrap();
        project.apply_definitions(initial, &[]).unwrap();
        if with_wbs {
            project
                .save_edit(&project::Edit::Single {
                    code: HierarchyCode::parse("1").unwrap(),
                    name: "Status".into(),
                    value: "previous".into(),
                })
                .unwrap();
        }
        let before_wbs = project.wbs.clone();
        let before_definitions = project.definitions.clone();
        let before_undo = project.can_undo();
        let option_id = EmoticonOptionId::new();
        let valid_option = EmoticonOption {
            id: option_id,
            emoticon: "✅".into(),
            description: "Ready".into(),
        };
        let malformed = [
            (vec![], String::new()),
            (vec![valid_option.clone()], "not-a-uuid".into()),
            (
                vec![valid_option.clone()],
                EmoticonOptionId::new().to_string(),
            ),
            (vec![valid_option.clone(), valid_option], String::new()),
        ];
        for (options, default_value) in malformed {
            let mut raw = AttributeDefinition::text("Status".into());
            raw.id = before_definitions.as_slice()[0].id;
            raw.kind = AttributeType::Emoticon { options };
            raw.default_value = default_value;
            let mut staged = project.definitions.clone();
            let result = staged
                .replace_all(vec![raw])
                .map_err(|error| error.to_string())
                .and_then(|()| project.apply_definitions(staged, &[]));
            assert!(result.is_err());
            assert_eq!(project.wbs, before_wbs);
            assert_eq!(project.definitions, before_definitions);
            assert_eq!(project.can_undo(), before_undo);
        }
        if with_wbs {
            assert!(project.undo().unwrap());
            assert_eq!(
                project
                    .wbs
                    .as_ref()
                    .unwrap()
                    .attribute(&HierarchyCode::parse("1").unwrap(), "Status"),
                Some("")
            );
        }
    }
}

#[test]
fn normalized_definitions_are_applied_and_persisted_with_or_without_wbs() {
    use crate::model::{AttributeDefinition, EmoticonOption, EmoticonOptionId};
    use wbs_builder_core::persistence::{NativeFileFormat, decode, encode, validate_document};

    for with_wbs in [false, true] {
        let mut project = if with_wbs {
            project::ProjectState::new_untitled()
        } else {
            project::ProjectState::default()
        };
        let option_id =
            EmoticonOptionId::from_persisted("00000000-0000-4000-8000-00000000abcd").unwrap();
        let mut raw = AttributeDefinition::text(" Status ".into());
        raw.kind = AttributeType::Emoticon {
            options: vec![EmoticonOption {
                id: option_id,
                emoticon: "✅".into(),
                description: " Ready ".into(),
            }],
        };
        raw.default_value = option_id.to_string().to_uppercase();
        let mut staged = project.definitions.clone();
        staged.replace_all(vec![raw]).unwrap();
        project.apply_definitions(staged, &[]).unwrap();
        let definition = &project.definitions.as_slice()[0];
        assert_eq!(definition.name, "Status");
        assert_eq!(definition.default_value, option_id.to_string());
        let AttributeType::Emoticon { options } = &definition.kind else {
            panic!("expected emoticon definition");
        };
        assert_eq!(options[0].description, "Ready");
        if let Some(wbs) = &project.wbs {
            assert_eq!(wbs.definitions(), &project.definitions);
        }
        for format in [
            NativeFileFormat::Json,
            NativeFileFormat::Xml,
            NativeFileFormat::Yaml,
        ] {
            let bytes = encode(format, &project.native_document()).unwrap();
            let restored = validate_document(decode(format, &bytes).unwrap()).unwrap();
            assert_eq!(restored.definitions(), &project.definitions);
            assert_eq!(restored.wbs(), project.wbs.as_ref());
        }
    }
}

#[test]
fn unmatched_emoticon_workbook_import_preserves_project_values_and_undo_history() {
    use crate::model::{EmoticonOption, EmoticonOptionId};

    let ready_id =
        EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000201").unwrap();
    let blocked_id =
        EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000202").unwrap();
    let mut wbs = WorkBreakdownStructure::new(
        tree_struct::NodeBuilder::new(crate::model::WorkPackageSeed::new(
            HierarchyCode::parse("1").unwrap(),
            vec![String::new()],
        ))
        .build(),
        vec!["Status".into()],
    )
    .unwrap();
    let mut definitions = wbs.definitions().clone();
    definitions
        .set_emoticon_settings(
            0,
            vec![
                EmoticonOption {
                    id: ready_id,
                    emoticon: "✅".into(),
                    description: "Ready".into(),
                },
                EmoticonOption {
                    id: blocked_id,
                    emoticon: "🛑".into(),
                    description: "Blocked".into(),
                },
            ],
            Some(ready_id),
        )
        .unwrap();
    wbs.apply_definitions(definitions.clone()).unwrap();
    wbs.set_attribute(
        &HierarchyCode::parse("1").unwrap(),
        "Status",
        ready_id.to_string(),
    )
    .unwrap();

    let mut project = project::ProjectState {
        wbs: Some(wbs),
        definitions,
        undo_history: crate::model::EditHistory::default(),
    };
    project
        .save_edit(&project::Edit::Single {
            code: HierarchyCode::parse("1").unwrap(),
            name: "Status".into(),
            value: blocked_id.to_string(),
        })
        .unwrap();
    let before_wbs = project.wbs.clone();
    let before_definitions = project.definitions.clone();
    assert!(project.can_undo());
    let incoming = WorkBreakdownStructure::new(
        tree_struct::NodeBuilder::new(crate::model::WorkPackageSeed::new(
            HierarchyCode::parse("1").unwrap(),
            vec!["unmatched".into()],
        ))
        .build(),
        vec!["Status".into()],
    )
    .unwrap();

    assert!(project.import(incoming).is_err());
    assert_eq!(project.wbs, before_wbs);
    assert_eq!(project.definitions, before_definitions);
    assert!(project.can_undo());
}

#[test]
fn removing_an_unused_emoticon_option_prunes_incompatible_undo_entries() {
    use crate::model::{EmoticonOption, EmoticonOptionId};

    let ready_id =
        EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000201").unwrap();
    let blocked_id =
        EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000202").unwrap();
    let mut wbs = WorkBreakdownStructure::new(
        tree_struct::NodeBuilder::new(crate::model::WorkPackageSeed::new(
            HierarchyCode::parse("1").unwrap(),
            vec![String::new()],
        ))
        .build(),
        vec!["Status".into()],
    )
    .unwrap();
    let mut definitions = wbs.definitions().clone();
    definitions
        .set_emoticon_settings(
            0,
            vec![
                EmoticonOption {
                    id: ready_id,
                    emoticon: "✅".into(),
                    description: "Ready".into(),
                },
                EmoticonOption {
                    id: blocked_id,
                    emoticon: "🛑".into(),
                    description: "Blocked".into(),
                },
            ],
            Some(ready_id),
        )
        .unwrap();
    wbs.apply_definitions(definitions.clone()).unwrap();
    wbs.set_attribute(
        &HierarchyCode::parse("1").unwrap(),
        "Status",
        ready_id.to_string(),
    )
    .unwrap();
    let mut project = project::ProjectState {
        wbs: Some(wbs),
        definitions,
        undo_history: crate::model::EditHistory::default(),
    };

    for value in [blocked_id.to_string(), ready_id.to_string()] {
        project
            .save_edit(&project::Edit::Single {
                code: HierarchyCode::parse("1").unwrap(),
                name: "Status".into(),
                value,
            })
            .unwrap();
    }
    assert!(project.can_undo());

    let mut remaining = project.definitions.clone();
    remaining
        .set_emoticon_settings(
            0,
            vec![EmoticonOption {
                id: ready_id,
                emoticon: "✅".into(),
                description: "Ready".into(),
            }],
            Some(ready_id),
        )
        .unwrap();
    project.apply_definitions(remaining, &[]).unwrap();

    assert!(!project.can_undo());
    assert_eq!(
        project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&HierarchyCode::parse("1").unwrap(), "Status"),
        Some(ready_id.to_string().as_str())
    );
}

fn attribute_app() -> App {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));
    assert!(app.workspace.project.wbs.is_some());
    app
}

fn begin_mermaid_export(app: &mut App) -> iced::Task<Message> {
    let mut task = iced::Task::none();
    for action in [
        Action::Toggle(MenuId::File),
        Action::Execute(CommandId::Export),
        Action::Execute(CommandId::ExportMarkdown),
        Action::Execute(CommandId::ExportTree),
        Action::Execute(CommandId::ExportMermaid),
    ] {
        task = app.update(Message::View(ViewEvent::Action(action)));
    }
    task
}

#[cfg(not(target_arch = "wasm32"))]
fn mermaid_completion(
    request: u64,
    completion: Result<crate::app::workspace::export::Completion, String>,
) -> Message {
    Message::Workspace(workspace::Message::Export(
        workspace::export::Event::Mermaid(workspace::export::MermaidEvent::Completed(
            request, completion,
        )),
    ))
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn mermaid_export_commits_valid_draft_and_preserves_project_file_state() {
    use crate::app::workspace::export::Completion;
    use std::path::PathBuf;
    use wbs_builder_core::persistence::NativeFileFormat;

    for mode in [ViewMode::Grid, ViewMode::Tree] {
        let mut app = row_insertion_app();
        app.workspace.shell.view_mode = mode;
        let code = HierarchyCode::parse("1.1").unwrap();
        app.workspace.table.selected = Some(code.clone());
        let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
            package_id: package_id(&app, &code),
            attribute_id: attribute_id(&app, "Name"),
        })));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::AttributeInput("Good".into()),
        )));
        let association = crate::app::workspace::native_file::FileAssociation::native(
            PathBuf::from("project.json"),
            NativeFileFormat::Json,
        );
        app.workspace
            .native_file
            .associate_for_test(PathBuf::from("project.json"), NativeFileFormat::Json);
        let was_dirty = app.workspace.native_file.dirty();

        let task = begin_mermaid_export(&mut app);
        assert!(task.units() >= 1);

        assert!(app.workspace.value_editor.draft.is_none());
        assert_eq!(
            app.workspace
                .project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&code, "Name"),
            Some("Good")
        );
        assert!(app.workspace.export.active_request().is_some());
        assert_eq!(app.workspace.native_file.association(), Some(&association));
        assert_eq!(app.workspace.native_file.dirty(), was_dirty);
        assert!(app.workspace.project.can_undo());

        let request = app.workspace.export.active_request().unwrap();
        let project = app.workspace.project.wbs.clone();
        let _ = app.update(mermaid_completion(request, Ok(Completion::Saved)));
        assert_eq!(app.workspace.project.wbs, project);
        assert_eq!(app.workspace.native_file.association(), Some(&association));
        assert_eq!(app.workspace.native_file.dirty(), was_dirty);
        assert_eq!(
            app.workspace.export.feedback(),
            Some("Mermaid Markdown exported.")
        );
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn invalid_inline_edit_blocks_mermaid_export_and_preserves_the_draft() {
    let mut app = row_insertion_app();
    let code = HierarchyCode::parse("1.1").unwrap();
    app.workspace.table.selected = Some(code.clone());
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Name"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("longer than six characters".into()),
    )));

    let focus = begin_mermaid_export(&mut app);

    assert!(app.workspace.export.active_request().is_none());
    assert!(focus.units() >= 1);
    assert_eq!(
        app.workspace
            .value_editor
            .draft
            .as_ref()
            .map(|draft| draft.value.as_str()),
        Some("longer than six characters")
    );
    assert!(app.workspace.attribute_error.is_some());
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn mermaid_export_cancel_error_and_stale_results_do_not_mutate_project_state() {
    use crate::app::workspace::export::Completion;

    for (completion, expected) in [
        (Ok(Completion::Cancelled), "Export cancelled."),
        (
            Err("disk full".to_owned()),
            "Mermaid export failed: disk full",
        ),
    ] {
        let mut app = attribute_app();
        let project = app.workspace.project.wbs.clone();
        let dirty = app.workspace.native_file.dirty();
        let _ = begin_mermaid_export(&mut app);
        let request = app.workspace.export.active_request().unwrap();
        let _ = app.update(mermaid_completion(request + 1, Ok(Completion::Saved)));
        assert_eq!(app.workspace.export.active_request(), Some(request));
        let _ = app.update(mermaid_completion(request, completion));
        assert_eq!(app.workspace.project.wbs, project);
        assert_eq!(app.workspace.native_file.dirty(), dirty);
        assert_eq!(app.workspace.native_file.association(), None);
        assert_eq!(app.workspace.export.feedback(), Some(expected));
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn mermaid_export_reset_invalidates_old_routed_completion_without_reusing_identity() {
    use crate::app::workspace::export::Completion;

    let mut app = attribute_app();
    let wbs = app.workspace.project.wbs.clone().unwrap();
    let _ = begin_mermaid_export(&mut app);
    let old = app.workspace.export.active_request().unwrap();
    app.workspace.reset_after_close();
    assert!(app.workspace.export.active_request().is_none());
    app.workspace.import(wbs).unwrap();
    let _ = begin_mermaid_export(&mut app);
    let current = app.workspace.export.active_request().unwrap();
    assert!(current > old);
    let _ = app.update(mermaid_completion(old, Ok(Completion::Saved)));
    assert_eq!(app.workspace.export.active_request(), Some(current));
    assert_eq!(app.workspace.export.feedback(), None);
    let _ = app.update(mermaid_completion(current, Ok(Completion::Cancelled)));
    assert_eq!(app.workspace.export.feedback(), Some("Export cancelled."));
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn mermaid_export_blocks_workspace_and_menu_actions_until_completion() {
    use crate::app::workspace::export::Completion;

    let mut app = row_insertion_app();
    let project = app.workspace.project.wbs.clone();
    let _ = begin_mermaid_export(&mut app);
    let request = app.workspace.export.active_request().unwrap();
    let _ = app.update(Message::Workspace(workspace::Message::Undo));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::File,
    ))));
    assert_eq!(app.workspace.project.wbs, project);
    assert_eq!(app.workspace.shell.menu.open_menu, None);
    assert_eq!(app.workspace.export.active_request(), Some(request));
    let _ = app.update(mermaid_completion(request, Ok(Completion::Cancelled)));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::File,
    ))));
    assert_eq!(app.workspace.shell.menu.open_menu, Some(MenuId::File));
}

fn row_insertion_app() -> App {
    let package = |code: &str, value: &str| {
        crate::model::WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
    };
    let wbs = WorkBreakdownStructure::new(
        tree_struct::NodeBuilder::new(package("1", "Root"))
            .child(tree_struct::NodeBuilder::new(package("1.1", "First")))
            .child(tree_struct::NodeBuilder::new(package("1.2", "Last")))
            .build(),
        vec!["Name".into()],
    )
    .unwrap();
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace.import(wbs).unwrap();
    let mut definitions = app.workspace.project.definitions.clone();
    definitions.set_text_settings(0, None, Some(6)).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    app
}

fn chart_children_app(last_segment: u32) -> App {
    let package = |code: &str, value: &str| {
        crate::model::WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
    };
    let last = format!("1.2.{last_segment}");
    let detail = format!("{last}.3");
    let wbs = WorkBreakdownStructure::new(
        tree_struct::NodeBuilder::new(package("1", "Root"))
            .child(
                tree_struct::NodeBuilder::new(package("1.2", "Parent"))
                    .child(tree_struct::NodeBuilder::new(package("1.2.2", "First")))
                    .child(
                        tree_struct::NodeBuilder::new(package(&last, "Last"))
                            .child(tree_struct::NodeBuilder::new(package(&detail, "Detail"))),
                    ),
            )
            .build(),
        vec!["Name".into()],
    )
    .unwrap();
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace.import(wbs).unwrap();
    app.workspace.shell.view_mode = ViewMode::Tree;
    app
}

#[test]
fn hierarchy_and_read_only_click_select_row_and_focus_first_visible_attribute() {
    let mut app = row_insertion_app();
    let code = HierarchyCode::parse("1.2").unwrap();

    let focus = app.update(Message::View(ViewEvent::Table(TableEvent::SelectRow {
        package_id: package_id(&app, &code),
        clicked_attribute_id: None,
        focus_after: true,
    })));

    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(focus.units() >= 1);
}

#[test]
fn control_click_selects_row_without_starting_another_editor() {
    let mut app = row_insertion_app();
    let code = HierarchyCode::parse("1.2").unwrap();

    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::SelectRow {
        package_id: package_id(&app, &code),
        clicked_attribute_id: Some(attribute_id(&app, "Name")),
        focus_after: false,
    })));

    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));
    assert!(app.workspace.value_editor.draft.is_none());
}

#[test]
fn choice_open_coordinates_selection_before_option_commit() {
    let mut app = row_insertion_app();
    let code = HierarchyCode::parse("1.2").unwrap();

    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::SelectRow {
        package_id: package_id(&app, &code),
        clicked_attribute_id: Some(attribute_id(&app, "Name")),
        focus_after: false,
    })));

    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));
    assert!(app.workspace.value_editor.draft.is_none());
}

#[test]
fn invalid_draft_blocks_clicked_row_selection_and_remains_focused() {
    let mut app = row_insertion_app();
    let source = HierarchyCode::parse("1.1").unwrap();
    let target = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &source),
        attribute_id: attribute_id(&app, "Name"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("too-long".into()),
    )));

    let focus = app.update(Message::View(ViewEvent::Table(TableEvent::SelectRow {
        package_id: package_id(&app, &target),
        clicked_attribute_id: Some(attribute_id(&app, "Name")),
        focus_after: false,
    })));

    assert_eq!(app.workspace.table.selected.as_ref(), Some(&source));
    assert!(app.workspace.editing_attribute(&source, "Name"));
    assert!(focus.units() >= 1);
}

#[test]
fn invalid_draft_blocks_clicking_another_attribute_on_same_row() {
    let mut app = attribute_app();
    let mut definitions = app.workspace.project.definitions.clone();
    definitions.set_text_settings(0, None, Some(160)).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("x".repeat(161)),
    )));

    let focus = app.update(Message::View(ViewEvent::Table(TableEvent::SelectRow {
        package_id: package_id(&app, &code),
        clicked_attribute_id: Some(attribute_id_at(&app, 1)),
        focus_after: false,
    })));

    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));
    assert!(app.workspace.editing_attribute(&code, "Abstract"));
    assert!(focus.units() >= 1);
}

#[test]
fn read_only_row_click_with_no_visible_attributes_only_selects() {
    let mut app = row_insertion_app();
    let mut definitions = app.workspace.project.definitions.clone();
    definitions.set_visible(0, false).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    let code = HierarchyCode::parse("1.2").unwrap();

    let task = app.update(Message::View(ViewEvent::Table(TableEvent::SelectRow {
        package_id: package_id(&app, &code),
        clicked_attribute_id: None,
        focus_after: true,
    })));

    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(task.units(), 0);
}

#[test]
fn active_import_blocks_click_selection_routes() {
    use crate::app::workspace::import::ImportStatus;

    let mut app = row_insertion_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let previous = app.workspace.table.selected.clone();
    app.workspace.import.status = ImportStatus::Reading;

    let task = app.update(Message::View(ViewEvent::Table(TableEvent::SelectRow {
        package_id: package_id(&app, &code),
        clicked_attribute_id: None,
        focus_after: true,
    })));

    assert_eq!(task.units(), 0);
    assert_eq!(app.workspace.table.selected, previous);
    assert!(app.workspace.value_editor.draft.is_none());
}

fn package_id(app: &App, code: &HierarchyCode) -> crate::model::WorkPackageId {
    app.workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .node(code)
        .unwrap()
        .content
        .id()
}

fn attribute_id(app: &App, name: &str) -> crate::model::AttributeId {
    app.workspace
        .project
        .definitions
        .as_slice()
        .iter()
        .find(|definition| definition.name == name)
        .unwrap()
        .id
}

fn attribute_id_at(app: &App, index: usize) -> crate::model::AttributeId {
    app.workspace.project.definitions.as_slice()[index].id
}

fn start_workspace_drag(app: &mut App, source: crate::model::WorkPackageId, mode: DragMode) -> u64 {
    let event = if mode == DragMode::Keyboard {
        TableEvent::KeyboardMoveGripPressed { source, mode }
    } else {
        TableEvent::MoveGripPressed { source, mode }
    };
    let _ = app.update(Message::View(ViewEvent::Table(event)));
    app.workspace
        .table
        .drag_presentation()
        .expect("approved drag starts")
        .session
}

fn assert_move_numbering_and_prior_undo_through_workspace(mode: ViewMode) {
    // Removing the first sibling shifts the target, whose children also have gaps.
    let package = |code: &str, value: &str| {
        crate::model::WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
    };
    let wbs = WorkBreakdownStructure::new(
        tree_struct::NodeBuilder::new(package("1", "Root"))
            .child(tree_struct::NodeBuilder::new(package("1.1", "Source")))
            .child(
                tree_struct::NodeBuilder::new(package("1.2", "Target"))
                    .child(tree_struct::NodeBuilder::new(package("1.2.2", "Existing")))
                    .child(tree_struct::NodeBuilder::new(package("1.2.4", "Other"))),
            )
            .build(),
        vec!["Name".into()],
    )
    .unwrap();
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace.import(wbs).unwrap();
    app.workspace.shell.view_mode = mode;
    app.workspace
        .project
        .save_edit(&project::Edit::Single {
            code: HierarchyCode::parse("1.2.2").unwrap(),
            name: "Name".into(),
            value: "Edited".into(),
        })
        .unwrap();
    // Simulate a clean saved state without discarding committed edit history.
    app.workspace.native_file.reset_after_close();
    assert!(!app.workspace.native_file.dirty());
    let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
    let target = package_id(&app, &HierarchyCode::parse("1.2").unwrap());
    let existing = package_id(&app, &HierarchyCode::parse("1.2.2").unwrap());

    let session = if mode == ViewMode::Tree {
        let _ = app.update(Message::View(ViewEvent::Tree(
            org_chart::Event::StartMove {
                source,
                mode: DragMode::Pointer,
            },
        )));
        app.workspace.table.drag_presentation().unwrap().session
    } else {
        start_workspace_drag(&mut app, source, DragMode::Pointer)
    };
    let _ = if mode == ViewMode::Tree {
        app.update(Message::View(ViewEvent::Tree(
            org_chart::Event::MoveTargetEntered { session, target },
        )))
    } else {
        app.update(Message::View(ViewEvent::Table(
            TableEvent::MoveTargetEntered { session, target },
        )))
    };
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CommitMove {
        session,
    })));

    let moved_code = HierarchyCode::parse("1.1.3").unwrap();
    let existing_code = HierarchyCode::parse("1.1.1").unwrap();
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&moved_code));
    assert_eq!(package_id(&app, &moved_code), source);
    assert_eq!(
        package_id(&app, &HierarchyCode::parse("1.1").unwrap()),
        target
    );
    assert_eq!(package_id(&app, &existing_code), existing);
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.table.drag_presentation().is_none());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&existing_code, "Name"),
        Some("Edited")
    );

    let _ = app.update(Message::Undo);

    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&existing_code, "Name"),
        Some("Existing")
    );
    assert_eq!(package_id(&app, &moved_code), source);
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&moved_code));
    assert!(app.workspace.native_file.dirty());
    assert!(!app.workspace.project.can_undo());
}

#[test]
fn tree_move_compacts_numbering_and_routes_prior_cell_undo() {
    assert_move_numbering_and_prior_undo_through_workspace(ViewMode::Tree);
}

#[test]
fn grid_move_compacts_numbering_and_routes_prior_cell_undo() {
    assert_move_numbering_and_prior_undo_through_workspace(ViewMode::Grid);
}

#[test]
fn tree_arrow_moves_compact_affected_lists_and_keep_selection() {
    use keyboard::key::Named;
    for (source_code, key, moved_code, remaining_code) in [
        ("1.5", Named::ArrowLeft, "1.1", "1.2.3"),
        ("1.2", Named::ArrowRight, "1.2", "1.2.3"),
        ("1.2.3", Named::ArrowUp, "1.2", "1.1.1"),
        ("1.5", Named::ArrowDown, "1.1.3", "1.1.1"),
    ] {
        let package = |code: &str| {
            crate::model::WorkPackageSeed::new(
                HierarchyCode::parse(code).unwrap(),
                vec![code.into()],
            )
        };
        let wbs = WorkBreakdownStructure::new(
            tree_struct::NodeBuilder::new(package("1"))
                .child(
                    tree_struct::NodeBuilder::new(package("1.2"))
                        .child(tree_struct::NodeBuilder::new(package("1.2.3")))
                        .child(tree_struct::NodeBuilder::new(package("1.2.8"))),
                )
                .child(tree_struct::NodeBuilder::new(package("1.5")))
                .build(),
            vec!["Name".into()],
        )
        .unwrap();
        let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
        app.workspace.import(wbs).unwrap();
        app.workspace.native_file.reset_after_close();
        app.workspace.shell.view_mode = ViewMode::Tree;
        let source_code = HierarchyCode::parse(source_code).unwrap();
        let source = package_id(&app, &source_code);
        app.workspace.table.selected = Some(source_code);
        let _ = app.handle_key(keyboard::Key::Named(key), keyboard::Modifiers::empty());
        let moved_code = HierarchyCode::parse(moved_code).unwrap();
        assert_eq!(app.workspace.table.selected.as_ref(), Some(&moved_code));
        assert_eq!(package_id(&app, &moved_code), source);
        assert!(app.workspace.native_file.dirty());
        assert!(
            app.workspace
                .project
                .wbs
                .as_ref()
                .unwrap()
                .node(&HierarchyCode::parse(remaining_code).unwrap())
                .is_some()
        );
    }
}

#[test]
fn org_chart_click_double_click_and_hold_behaviors() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let source = package_id(&app, &source_code);

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::CardPressed(source),
    )));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&source_code));
    assert!(app.workspace.chart.has_pending_hold());

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::CardReleased(source),
    )));
    assert!(!app.workspace.chart.has_pending_hold());
    assert!(app.workspace.table.drag_presentation().is_none());

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(source),
    )));
    assert!(app.workspace.value_editor.draft.is_some());

    app.workspace.value_editor.draft = None;
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::CardPressed(source),
    )));
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::CardReleased(source),
    )));
    assert!(!app.workspace.chart.has_pending_hold());
}

#[test]
fn org_chart_double_click_editor_does_not_resume_a_stale_hold() {
    for cancel in [false, true] {
        for global_release in [false, true] {
            let mut app = row_insertion_app();
            app.workspace.shell.view_mode = ViewMode::Tree;
            let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
            let before = app.workspace.project.wbs.clone();

            // Iced emits press, release, then press + double-click on the second press.
            for event in [
                org_chart::Event::CardPressed(source),
                org_chart::Event::CardReleased(source),
                org_chart::Event::CardPressed(source),
            ] {
                let _ = app.update(crate::view::route_event(ViewEvent::Tree(event)));
            }
            app.workspace
                .chart
                .set_press_started(std::time::Instant::now() - Duration::from_millis(600));
            let _ = app.update(crate::view::route_event(ViewEvent::Tree(
                org_chart::Event::EditPackage(source),
            )));
            assert!(app.workspace.modal_editor_open());
            assert!(!app.workspace.chart.has_pending_hold());
            let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
                ValueEvent::PackageInput {
                    attribute_id: attribute_id(&app, "Name"),
                    value: "Edited".to_owned(),
                },
            )));

            let release = if global_release {
                events::forward_event(
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                    iced::event::Status::Captured,
                    window::Id::unique(),
                )
                .expect("captured pointer releases reach the workspace")
            } else {
                crate::view::route_event(ViewEvent::Tree(org_chart::Event::CardReleased(source)))
            };
            let _ = app.update(release);
            let _ = app.update(Message::Workspace(workspace::Message::PollOrgChartHold));
            assert!(app.workspace.modal_editor_open());
            assert!(app.workspace.table.drag_presentation().is_none());

            let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
                if cancel {
                    ValueEvent::Cancel
                } else {
                    ValueEvent::Save
                },
            )));
            assert!(!app.workspace.modal_editor_open());
            let _ = app.update(Message::Workspace(workspace::Message::PollOrgChartHold));
            assert!(!app.workspace.chart.has_pending_hold());
            assert!(app.workspace.table.drag_presentation().is_none());
            if cancel {
                assert_eq!(app.workspace.project.wbs, before);
            } else {
                let wbs = app.workspace.project.wbs.as_ref().unwrap();
                assert_eq!(
                    wbs.attribute(&HierarchyCode::parse("1.1").unwrap(), "Name"),
                    Some("Edited")
                );
                let hierarchy = |wbs: &WorkBreakdownStructure| {
                    wbs.iter()
                        .map(|node| (node.content.id(), node.content.hierarchy_code.clone()))
                        .collect::<Vec<_>>()
                };
                assert_eq!(hierarchy(wbs), hierarchy(before.as_ref().unwrap()));
            }
        }
    }
}

#[test]
fn org_chart_global_release_and_cursor_exit_cancel_pending_hold() {
    for event in [
        mouse::Event::ButtonReleased(mouse::Button::Left),
        mouse::Event::CursorLeft,
    ] {
        let mut app = row_insertion_app();
        app.workspace.shell.view_mode = ViewMode::Tree;
        let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
        let _ = app.update(crate::view::route_event(ViewEvent::Tree(
            org_chart::Event::CardPressed(source),
        )));
        app.workspace
            .chart
            .set_press_started(std::time::Instant::now() - Duration::from_millis(600));
        let release = events::forward_event(
            Event::Mouse(event),
            iced::event::Status::Captured,
            window::Id::unique(),
        )
        .unwrap();
        let _ = app.update(release);
        let _ = app.update(Message::Workspace(workspace::Message::PollOrgChartHold));
        assert!(!app.workspace.chart.has_pending_hold());
        assert!(app.workspace.table.drag_presentation().is_none());
    }
}

#[test]
fn org_chart_genuine_hold_starts_pointer_move_only_after_threshold() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let source = package_id(&app, &source_code);
    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::CardPressed(source),
    )));
    app.workspace
        .chart
        .set_press_started(std::time::Instant::now() + Duration::from_secs(60));
    let _ = app.update(Message::Workspace(workspace::Message::PollOrgChartHold));
    assert!(app.workspace.table.drag_presentation().is_none());
    assert!(app.workspace.chart.has_pending_hold());

    app.workspace
        .chart
        .set_press_started(std::time::Instant::now() - Duration::from_millis(600));
    let _ = app.update(Message::Workspace(workspace::Message::PollOrgChartHold));
    let drag = app.workspace.table.drag_presentation().unwrap();
    assert_eq!(drag.source, source);
    assert_eq!(drag.mode, DragMode::Pointer);
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&source_code));
    assert!(!app.workspace.chart.has_pending_hold());
}

#[test]
fn org_chart_keyboard_edit_cancels_pending_pointer_hold() {
    for key in [keyboard::key::Named::Enter, keyboard::key::Named::F2] {
        let mut app = row_insertion_app();
        app.workspace.shell.view_mode = ViewMode::Tree;
        let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
        let _ = app.update(crate::view::route_event(ViewEvent::Tree(
            org_chart::Event::CardPressed(source),
        )));
        app.workspace
            .chart
            .set_press_started(std::time::Instant::now() - Duration::from_millis(600));
        let _ = app.handle_key(keyboard::Key::Named(key), keyboard::Modifiers::empty());
        assert!(app.workspace.modal_editor_open());
        assert!(!app.workspace.chart.has_pending_hold());
        let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
            ValueEvent::Cancel,
        )));
        let _ = app.update(Message::Workspace(workspace::Message::PollOrgChartHold));
        assert!(app.workspace.table.drag_presentation().is_none());
    }
}

#[test]
fn org_chart_focused_card_activation_starts_keyboard_not_pointer_move() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::StartMove {
            source,
            mode: DragMode::Keyboard,
        },
    )));
    assert_eq!(
        app.workspace.table.drag_presentation().unwrap().mode,
        DragMode::Keyboard
    );
    assert!(!app.workspace.chart.has_pending_hold());
    let _ = app.update(Message::Workspace(workspace::Message::PollOrgChartHold));
    assert_eq!(
        app.workspace.table.drag_presentation().unwrap().mode,
        DragMode::Keyboard
    );
}

#[test]
fn chart_card_right_click_selects_card_without_reusing_table_context_menu() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let target = HierarchyCode::parse("1.2").unwrap();
    let target_id = package_id(&app, &target);

    let task = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(target_id),
    )));

    assert_eq!(task.units(), 0);
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&target));
    assert!(
        app.workspace.table.context_menu.is_none(),
        "the chart menu must not be stored in WbsTable state"
    );
}

#[test]
fn stale_chart_context_menu_target_is_rejected_without_table_menu_state() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let old_id = package_id(&app, &HierarchyCode::parse("1.2").unwrap());
    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));

    let task = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(old_id),
    )));

    assert_eq!(task.units(), 0);
    assert!(app.workspace.table.context_menu.is_none());
    assert_eq!(
        app.workspace.attribute_error.as_deref(),
        Some("The target work package is no longer available.")
    );
}

#[test]
fn org_chart_drag_reparents_source_under_target() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let target_code = HierarchyCode::parse("1.2").unwrap();
    let source = package_id(&app, &source_code);
    let target = package_id(&app, &target_code);

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::StartMove {
            source,
            mode: DragMode::Pointer,
        },
    )));
    let session = app
        .workspace
        .table
        .drag_presentation()
        .expect("Tree drag starts")
        .session;
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::MoveTargetEntered { session, target },
    )));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CommitMove {
        session,
    })));

    let moved = HierarchyCode::parse("1.1.1").unwrap();
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(
        wbs.iter()
            .find(|node| node.content.id() == source)
            .unwrap()
            .content
            .hierarchy_code,
        moved
    );
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&moved));
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.table.drag_presentation().is_none());
}

#[test]
fn org_chart_drop_on_root_moves_source_beneath_root() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let source = package_id(&app, &source_code);
    let root = package_id(&app, &HierarchyCode::parse("1").unwrap());

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::StartMove {
            source,
            mode: DragMode::Pointer,
        },
    )));
    let session = app
        .workspace
        .table
        .drag_presentation()
        .expect("Tree move starts")
        .session;
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::MoveTargetEntered {
            session,
            target: root,
        },
    )));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CommitMove {
        session,
    })));

    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    let moved = wbs.iter().find(|node| node.content.id() == source).unwrap();
    assert_eq!(moved.parent().unwrap().content.id(), root);
    assert!(app.workspace.native_file.dirty());
}

#[test]
fn org_chart_keyboard_move_commits_and_invalid_move_preserves_work() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let target_code = HierarchyCode::parse("1.2").unwrap();
    let source = package_id(&app, &source_code);
    let target = package_id(&app, &target_code);

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::StartMove {
            source,
            mode: DragMode::Keyboard,
        },
    )));
    let session = app
        .workspace
        .table
        .drag_presentation()
        .expect("Tree keyboard move starts")
        .session;
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::MoveTargetEntered { session, target },
    )));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CommitMove {
        session,
    })));

    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(
        wbs.node(&HierarchyCode::parse("1.1.1").unwrap())
            .unwrap()
            .content
            .id(),
        source
    );

    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
    let invalid_target = source;
    let before = app.workspace.project.wbs.clone();
    let dirty = app.workspace.native_file.dirty();

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::StartMove {
            source,
            mode: DragMode::Pointer,
        },
    )));
    let session = app
        .workspace
        .table
        .drag_presentation()
        .expect("invalid Tree move starts")
        .session;
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::MoveTargetEntered {
            session,
            target: invalid_target,
        },
    )));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CommitMove {
        session,
    })));

    assert_eq!(app.workspace.project.wbs, before);
    assert_eq!(app.workspace.native_file.dirty(), dirty);
    assert!(app.workspace.table.drag_presentation().is_none());
    assert!(app.workspace.attribute_error.is_some());
}

#[test]
fn workpackage_drag_atomically_commits_draft_and_selects_the_moved_row() {
    let mut app = row_insertion_app();
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let target_code = HierarchyCode::parse("1.2").unwrap();
    let source = package_id(&app, &source_code);
    let target = package_id(&app, &target_code);
    app.workspace.table.selected = Some(target_code.clone());
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: source,
        attribute_id: attribute_id(&app, "Name"),
        value: "Edited".into(),
    })));

    let session = start_workspace_drag(&mut app, source, DragMode::Pointer);
    let _ = app.update(Message::View(ViewEvent::Table(
        TableEvent::MoveTargetEntered { session, target },
    )));
    let task = app.handle_event(
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        window::Id::unique(),
    );

    let moved = HierarchyCode::parse("1.1.1").unwrap();
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&moved, "Name"), Some("Edited"));
    assert_eq!(
        wbs.iter()
            .find(|node| node.content.id() == source)
            .unwrap()
            .content
            .hierarchy_code,
        moved
    );
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&moved));
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.table.drag_presentation().is_none());
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.project.can_undo());
    assert_eq!(app.workspace.shell.menu.focused_target, None);
    assert!(task.units() > 0);
}

#[test]
fn failed_workpackage_drag_preserves_draft_project_dirty_and_prior_selection() {
    for target_code in ["1", "missing"] {
        let mut app = row_insertion_app();
        let source_code = HierarchyCode::parse("1.1").unwrap();
        let source = package_id(&app, &source_code);
        let target = if target_code == "missing" {
            crate::model::WorkPackageId::new()
        } else {
            package_id(&app, &HierarchyCode::parse(target_code).unwrap())
        };
        let prior_selection = Some(HierarchyCode::parse("1.2").unwrap());
        app.workspace.table.selected = prior_selection.clone();
        let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
            package_id: source,
            attribute_id: attribute_id(&app, "Name"),
            value: "Edited".into(),
        })));
        app.workspace.table.selected = prior_selection.clone();
        let before = app.workspace.project.wbs.clone();
        let dirty = app.workspace.native_file.dirty();

        let session = start_workspace_drag(&mut app, source, DragMode::Keyboard);
        let _ = app.update(Message::View(ViewEvent::Table(
            TableEvent::MoveTargetEntered { session, target },
        )));
        let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CommitMove {
            session,
        })));

        assert_eq!(app.workspace.project.wbs, before);
        assert_eq!(
            app.workspace
                .value_editor
                .draft
                .as_ref()
                .map(|draft| draft.value.as_str()),
            Some("Edited")
        );
        assert_eq!(app.workspace.table.selected, prior_selection);
        assert_eq!(app.workspace.native_file.dirty(), dirty);
        assert!(app.workspace.table.drag_presentation().is_none());
        assert!(!app.workspace.project.can_undo());
        assert!(app.workspace.attribute_error.is_some());
    }
}

#[test]
fn invalid_inline_draft_rolls_back_move_and_is_not_closed() {
    let mut app = row_insertion_app();
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let target_code = HierarchyCode::parse("1.2").unwrap();
    let source = package_id(&app, &source_code);
    let target = package_id(&app, &target_code);
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: source,
        attribute_id: attribute_id(&app, "Name"),
        value: "too long".into(),
    })));
    let before = app.workspace.project.wbs.clone();
    app.workspace.table.selected = Some(target_code);

    let session = start_workspace_drag(&mut app, source, DragMode::Keyboard);
    let _ = app.update(Message::View(ViewEvent::Table(
        TableEvent::MoveTargetEntered { session, target },
    )));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CommitMove {
        session,
    })));

    assert_eq!(app.workspace.project.wbs, before);
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "too long"
    );
    assert!(app.workspace.attribute_error.is_some());
    assert!(app.workspace.table.drag_presentation().is_none());
}

#[test]
fn drag_start_guards_modals_import_menus_and_active_drag_suppresses_commands() {
    let mut guarded = row_insertion_app();
    let source = package_id(&guarded, &HierarchyCode::parse("1.1").unwrap());
    guarded.workspace.shell.about_open = true;
    let _ = guarded.update(Message::View(ViewEvent::Table(
        TableEvent::MoveGripPressed {
            source,
            mode: DragMode::Pointer,
        },
    )));
    assert!(guarded.workspace.table.drag_presentation().is_none());

    for setup in 0..4 {
        let mut blocked = row_insertion_app();
        let source = package_id(&blocked, &HierarchyCode::parse("1.1").unwrap());
        match setup {
            0 => blocked.workspace.shell.attributes_open = true,
            1 => blocked.workspace.shell.menu.open_menu = Some(MenuId::File),
            2 => {
                let _ = blocked.workspace.import.start();
            }
            3 => {
                let _ = blocked
                    .workspace
                    .edit_package(HierarchyCode::parse("1.2").unwrap());
            }
            _ => unreachable!(),
        }
        let _ = blocked.update(Message::View(ViewEvent::Table(
            TableEvent::MoveGripPressed {
                source,
                mode: DragMode::Pointer,
            },
        )));
        assert!(
            blocked.workspace.table.drag_presentation().is_none(),
            "guard case {setup}"
        );
    }

    let mut file_blocked = row_insertion_app();
    let source = package_id(&file_blocked, &HierarchyCode::parse("1.1").unwrap());
    let _ = file_blocked.update(Message::Workspace(workspace::Message::NativeFile(
        workspace::native_file::Event::Open,
    )));
    assert!(file_blocked.workspace.native_file.is_active());
    let _ = file_blocked.update(Message::View(ViewEvent::Table(
        TableEvent::MoveGripPressed {
            source,
            mode: DragMode::Pointer,
        },
    )));
    assert!(file_blocked.workspace.table.drag_presentation().is_none());

    let mut app = row_insertion_app();
    let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
    let target_code = HierarchyCode::parse("1.2").unwrap();
    let target = package_id(&app, &target_code);
    let session = start_workspace_drag(&mut app, source, DragMode::Pointer);
    let _ = app.update(Message::View(ViewEvent::Table(
        TableEvent::MoveTargetEntered { session, target },
    )));
    let before = app.workspace.project.wbs.clone();

    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: target,
        attribute_id: attribute_id(&app, "Name"),
    })));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::ToggleTree,
    ))));
    let _ = app.update(Message::Undo);
    let _ = app.update(Message::Workspace(workspace::Message::OpenImport));

    assert_eq!(app.workspace.project.wbs, before);
    assert_eq!(app.workspace.shell.view_mode, ViewMode::Grid);
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.table.drag_presentation().is_some());
}

#[test]
fn cursor_leave_focus_loss_and_keyboard_cancel_restore_pre_drag_state() {
    for cancel in [
        Event::Mouse(mouse::Event::CursorLeft),
        Event::Window(iced::window::Event::Unfocused),
    ] {
        let mut app = row_insertion_app();
        let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
        let prior = Some(HierarchyCode::parse("1.2").unwrap());
        app.workspace.table.selected = prior.clone();
        let _ = start_workspace_drag(&mut app, source, DragMode::Keyboard);

        let _ = app.handle_event(cancel, window::Id::unique());

        assert!(app.workspace.table.drag_presentation().is_none());
        assert_eq!(app.workspace.table.selected, prior);
        assert!(app.workspace.project.can_undo() == false);
    }

    let mut app = row_insertion_app();
    let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
    let prior = Some(HierarchyCode::parse("1.2").unwrap());
    app.workspace.table.selected = prior.clone();
    let _ = start_workspace_drag(&mut app, source, DragMode::Keyboard);
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    assert!(app.workspace.table.drag_presentation().is_none());
    assert_eq!(app.workspace.table.selected, prior);

    let mut app = row_insertion_app();
    let source = package_id(&app, &HierarchyCode::parse("1.1").unwrap());
    let prior = Some(HierarchyCode::parse("1.2").unwrap());
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: source,
        attribute_id: attribute_id(&app, "Name"),
        value: "Draft".into(),
    })));
    app.workspace.table.selected = prior.clone();
    app.workspace.attribute_error = Some("Keep this validation feedback.".into());
    let _ = start_workspace_drag(&mut app, source, DragMode::Pointer);
    let _ = app.handle_event(
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        window::Id::unique(),
    );
    assert!(app.workspace.table.drag_presentation().is_none());
    assert_eq!(app.workspace.table.selected, prior);
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "Draft"
    );
    assert_eq!(
        app.workspace.attribute_error.as_deref(),
        Some("Keep this validation feedback.")
    );
    assert_eq!(app.workspace.shell.menu.focused_target, None);
}

#[test]
fn keyboard_workpackage_drag_traverses_and_drops_through_app_routing() {
    let mut app = row_insertion_app();
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let source = package_id(&app, &source_code);
    app.workspace.table.selected = Some(HierarchyCode::parse("1.2").unwrap());
    let _ = start_workspace_drag(&mut app, source, DragMode::Keyboard);

    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ArrowDown),
        keyboard::Modifiers::empty(),
    );
    let target = package_id(&app, &HierarchyCode::parse("1.2").unwrap());
    assert_eq!(
        app.workspace.table.drag_presentation().unwrap().target,
        Some(target)
    );
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );

    assert!(app.workspace.table.drag_presentation().is_none());
    assert_eq!(
        app.workspace.table.selected,
        Some(HierarchyCode::parse("1.1.1").unwrap())
    );
}

#[test]
fn final_non_root_inline_submit_atomically_saves_and_inserts_sibling_after() {
    let mut app = row_insertion_app();
    let final_code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: package_id(&app, &final_code),
        attribute_id: attribute_id(&app, "Name"),
        value: "Edited".into(),
    })));
    app.workspace.table.selected = Some(HierarchyCode::parse("1").unwrap());
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::SaveAttribute)));

    let inserted = HierarchyCode::parse("1.3").unwrap();
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.iter().count(), 4);
    assert_eq!(wbs.attribute(&final_code, "Name"), Some("Edited"));
    assert_eq!(wbs.attribute(&inserted, "Name"), Some(""));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&inserted));
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.project.can_undo());

    let _ = app.update(Message::Undo);
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.iter().count(), 4);
    assert_eq!(wbs.attribute(&final_code, "Name"), Some("Last"));
    assert!(!app.workspace.project.can_undo());
}

#[test]
fn final_row_enter_keeps_invalid_draft_and_does_not_insert() {
    let mut app = row_insertion_app();
    let final_code = HierarchyCode::parse("1.2").unwrap();
    let original = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &final_code),
        attribute_id: attribute_id(&app, "Name"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("too long".into()),
    )));

    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::default(),
    );

    assert_eq!(app.workspace.project.wbs, original);
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "too long"
    );
    assert!(app.workspace.attribute_error.is_some());
    assert!(!app.workspace.project.can_undo());
}

#[test]
fn root_and_nonfinal_inline_enter_save_without_inserting() {
    for code in [
        HierarchyCode::parse("1").unwrap(),
        HierarchyCode::parse("1.1").unwrap(),
    ] {
        let mut app = row_insertion_app();
        let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
            package_id: package_id(&app, &code),
            attribute_id: attribute_id(&app, "Name"),
        })));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::AttributeInput("Saved".into()),
        )));
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Enter),
            keyboard::Modifiers::default(),
        );

        let wbs = app.workspace.project.wbs.as_ref().unwrap();
        assert_eq!(wbs.iter().count(), 3);
        assert_eq!(wbs.attribute(&code, "Name"), Some("Saved"));
        assert!(app.workspace.value_editor.draft.is_none());
    }
}

#[test]
fn selected_row_menu_outcome_routes_to_active_view() {
    for mode in [ViewMode::Grid, ViewMode::Tree] {
        let mut app = row_insertion_app();
        let target = HierarchyCode::parse("1.2").unwrap();
        let target_id = package_id(&app, &target);
        app.workspace.shell.view_mode = mode;
        app.workspace.table.selected = Some(target.clone());

        let _ = app.update(Message::View(ViewEvent::Table(
            TableEvent::OpenSelectedRowMenu,
        )));

        assert_eq!(app.workspace.table.selected.as_ref(), Some(&target));
        match mode {
            ViewMode::Grid => {
                assert!(app.workspace.table.context_menu.is_some());
                assert!(!app.workspace.chart.menu_is_open());
            }
            ViewMode::Tree => {
                assert!(app.workspace.table.context_menu.is_none());
                assert_eq!(app.workspace.chart.menu_target(), Some(target_id));
            }
        }
    }
}

#[test]
fn row_menu_keyboard_opens_selected_row_and_routes_sibling_after() {
    let mut app = row_insertion_app();
    let target = HierarchyCode::parse("1.2").unwrap();
    app.workspace.table.selected = Some(target.clone());

    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::F10),
        keyboard::Modifiers::SHIFT,
    );
    assert!(app.workspace.table.context_menu.is_some());
    assert_eq!(
        app.workspace.table.row_menu_action(),
        Some(RowMenuAction::AddSiblingBefore)
    );

    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ArrowDown),
        keyboard::Modifiers::empty(),
    );
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );

    let inserted = HierarchyCode::parse("1.3").unwrap();
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&target, "Name"), Some("Last"));
    assert_eq!(wbs.attribute(&inserted, "Name"), Some(""));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&inserted));
    assert!(app.workspace.table.context_menu.is_none());
    assert!(app.workspace.native_file.dirty());
}

#[test]
fn context_menu_route_inserts_sibling_before_selected_target() {
    let mut app = row_insertion_app();
    let target = HierarchyCode::parse("1.2").unwrap();
    move_pointer(&mut app, Point::new(200.0, 150.0));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::OpenRowMenu(
        package_id(&app, &target),
    ))));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&target));

    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::ContextMenu(
        ContextMenuEvent::Activate(RowMenuAction::AddSiblingBefore),
    ))));

    let inserted = HierarchyCode::parse("1.2").unwrap();
    let moved = HierarchyCode::parse("1.3").unwrap();
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&inserted, "Name"), Some(""));
    assert_eq!(wbs.attribute(&moved, "Name"), Some("Last"));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&inserted));
}

#[test]
fn grid_menu_insertion_uses_original_package_after_selection_changes() {
    let mut app = row_insertion_app();
    let target = HierarchyCode::parse("1.2").unwrap();
    let target_id = package_id(&app, &target);
    move_pointer(&mut app, Point::new(200.0, 150.0));
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::OpenRowMenu(target_id),
    )));
    app.workspace.table.selected = Some(HierarchyCode::parse("1.1").unwrap());
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::ContextMenu(ContextMenuEvent::Activate(RowMenuAction::AddSiblingBefore)),
    )));
    assert_eq!(
        package_id(&app, &HierarchyCode::parse("1.3").unwrap()),
        target_id
    );
}

#[test]
fn stale_rendered_menu_events_do_not_affect_reopened_menus() {
    let mut app = row_insertion_app();
    let target = package_id(&app, &HierarchyCode::parse("1.2").unwrap());
    move_pointer(&mut app, Point::new(200.0, 150.0));
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::OpenRowMenu(target),
    )));
    let old = app.workspace.table.row_menu_session();
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::ContextMenu(ContextMenuEvent::Dismiss),
    )));
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::OpenRowMenu(target),
    )));
    let before = app.workspace.project.wbs.clone();
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::ContextMenuAt {
            session: old,
            event: ContextMenuEvent::Activate(RowMenuAction::AddSiblingBefore),
        },
    )));
    assert!(app.workspace.table.context_menu.is_some());
    assert_eq!(app.workspace.project.wbs, before);

    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::ContextMenu(ContextMenuEvent::Dismiss),
    )));
    app.workspace.shell.view_mode = ViewMode::Tree;
    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(target),
    )));
    let old = app.workspace.chart.menu_state().session();
    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::ContextMenu(org_chart::ContextMenuEvent::Dismiss),
    )));
    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(target),
    )));
    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::ContextMenuAt {
            session: old,
            event: org_chart::ContextMenuEvent::Dismiss,
        },
    )));
    assert!(app.workspace.chart.menu_is_open());
    assert_eq!(app.workspace.project.wbs, before);
}

#[test]
fn sibling_insertion_round_trips_through_native_persistence() {
    use wbs_builder_core::persistence::{
        NativeDocument, NativeFileFormat, decode, encode, validate_document,
    };

    let mut app = row_insertion_app();
    app.workspace.table.selected = Some(HierarchyCode::parse("1.2").unwrap());

    Workspace::insert_row(&mut app.workspace, RowInsertion::SiblingBefore).unwrap();

    assert!(app.workspace.native_file.dirty());
    let document = app.workspace.project.native_document();
    assert_eq!(
        document
            .work_packages
            .iter()
            .map(|package| package.hierarchy_code.as_str())
            .collect::<Vec<_>>(),
        ["1", "1.1", "1.2", "1.3"]
    );

    for format in [
        NativeFileFormat::Json,
        NativeFileFormat::Xml,
        NativeFileFormat::Yaml,
    ] {
        let bytes = encode(format, &document).unwrap();
        let restored = validate_document(decode(format, &bytes).unwrap()).unwrap();
        assert_eq!(
            NativeDocument::snapshot(restored.definitions(), restored.wbs()),
            document,
            "format {format:?}"
        );
    }
}

#[test]
fn chart_add_child_uses_card_id_not_mutable_selection_and_focuses_new_child() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let target = HierarchyCode::parse("1.2").unwrap();
    let target_id = package_id(&app, &target);

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(target_id),
    )));
    let mut rebased = app.workspace.project.wbs.clone().unwrap();
    rebased
        .insert_sibling(&target, crate::model::SiblingPosition::Before)
        .unwrap();
    app.workspace.project.wbs = Some(rebased);
    app.workspace.table.selected = Some(HierarchyCode::parse("9").unwrap());

    let task = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );

    let rebased_target = HierarchyCode::parse("1.3").unwrap();
    let inserted = HierarchyCode::parse("1.3.1").unwrap();
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&inserted, "Name"), Some(""));
    assert_eq!(wbs.attribute(&rebased_target, "Name"), Some("Last"));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&inserted));
    assert!(app.workspace.table.context_menu.is_none());
    assert!(app.workspace.native_file.dirty());
    assert!(task.units() > 0);
}

#[test]
fn chart_keyboard_add_child_uses_menu_selection_cancel_and_success_focus() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let target = HierarchyCode::parse("1.2").unwrap();
    app.workspace.table.selected = Some(target.clone());

    let open = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ContextMenu),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(open.units(), 0);
    assert!(
        app.workspace.table.context_menu.is_none(),
        "keyboard chart menu entry must not reuse WbsTable context-menu state"
    );

    let before_cancel = app.workspace.project.wbs.clone();
    let dirty_before_cancel = app.workspace.native_file.dirty();
    let cancel = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    assert!(cancel.units() > 0);
    assert!(app.workspace.table.context_menu.is_none());
    assert_eq!(app.workspace.project.wbs, before_cancel);
    assert_eq!(app.workspace.native_file.dirty(), dirty_before_cancel);
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&target));

    let open = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ContextMenu),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(open.units(), 0);
    assert!(app.workspace.table.row_menu_action().is_none());
    let activate = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );

    let inserted = HierarchyCode::parse("1.2.1").unwrap();
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&inserted));
    assert!(app.workspace.table.context_menu.is_none());
    assert!(app.workspace.native_file.dirty());
    assert!(activate.units() > 0);
}

#[test]
fn chart_last_child_context_menu_result_round_trips_through_native_persistence() {
    use wbs_builder_core::persistence::{
        NativeDocument, NativeFileFormat, decode, encode, validate_document,
    };

    let mut app = chart_children_app(5);
    let target = HierarchyCode::parse("1.2").unwrap();
    let target_id = package_id(&app, &target);
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(target_id),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );

    assert!(app.workspace.native_file.dirty());
    let document = app.workspace.project.native_document();
    assert_eq!(
        document
            .work_packages
            .iter()
            .map(|package| package.hierarchy_code.as_str())
            .collect::<Vec<_>>(),
        ["1", "1.2", "1.2.2", "1.2.5", "1.2.5.3", "1.2.6"]
    );
    for format in [
        NativeFileFormat::Json,
        NativeFileFormat::Xml,
        NativeFileFormat::Yaml,
    ] {
        let bytes = encode(format, &document).unwrap();
        let restored = validate_document(decode(format, &bytes).unwrap()).unwrap();
        assert_eq!(
            NativeDocument::snapshot(restored.definitions(), restored.wbs()),
            document,
            "format {format:?}"
        );
    }
}

#[test]
fn moved_hierarchy_round_trips_through_native_persistence() {
    use crate::app::workspace::native_file::{
        DecodedDocument, Event as NativeFileEvent, SelectedFile,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::{
        NativeDocument, NativeFileFormat, decode, encode, validate_document,
    };

    let package = |code: &str, value: &str| {
        crate::model::WorkPackageSeed::new(HierarchyCode::parse(code).unwrap(), vec![value.into()])
    };
    let wbs = WorkBreakdownStructure::new(
        tree_struct::NodeBuilder::new(package("1", "Root"))
            .child(
                tree_struct::NodeBuilder::new(package("1.1", "Source")).child(
                    tree_struct::NodeBuilder::new(package("1.1.1", "Descendant")),
                ),
            )
            .child(
                tree_struct::NodeBuilder::new(package("1.2", "Target")).child(
                    tree_struct::NodeBuilder::new(package("1.2.1", "Existing child")),
                ),
            )
            .build(),
        vec!["Name".into()],
    )
    .unwrap();
    let source_code = HierarchyCode::parse("1.1").unwrap();
    let target_code = HierarchyCode::parse("1.2").unwrap();
    let descendant_code = HierarchyCode::parse("1.1.1").unwrap();
    let source = wbs.node(&source_code).unwrap().content.id();
    let descendant = wbs.node(&descendant_code).unwrap().content.id();
    let target = wbs.node(&target_code).unwrap().content.id();
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace.import(wbs).unwrap();

    let session = start_workspace_drag(&mut app, source, DragMode::Pointer);
    let _ = app.update(Message::View(ViewEvent::Table(
        TableEvent::MoveTargetEntered { session, target },
    )));
    let task = app.handle_event(
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        window::Id::unique(),
    );

    let moved_code = HierarchyCode::parse("1.1.2").unwrap();
    let moved_descendant_code = HierarchyCode::parse("1.1.2.1").unwrap();
    let moved_wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert!(task.units() > 0);
    assert_eq!(
        moved_wbs
            .node(&moved_code)
            .expect("moved source is available at the appended code")
            .content
            .id(),
        source
    );
    assert_eq!(
        moved_wbs
            .node(&moved_descendant_code)
            .expect("moved descendant remains contiguous")
            .content
            .id(),
        descendant
    );
    assert_eq!(moved_wbs.attribute(&moved_code, "Name"), Some("Source"));
    assert_eq!(
        moved_wbs.attribute(&moved_descendant_code, "Name"),
        Some("Descendant")
    );
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&moved_code));
    assert!(app.workspace.native_file.dirty());

    let expected = app.workspace.project.native_document();
    for (format, extension) in [
        (NativeFileFormat::Json, "json"),
        (NativeFileFormat::Xml, "xml"),
        (NativeFileFormat::Yaml, "yaml"),
    ] {
        let bytes = encode(format, &expected).unwrap();
        let restored = validate_document(decode(format, &bytes).unwrap()).unwrap();
        assert_eq!(
            NativeDocument::snapshot(restored.definitions(), restored.wbs()),
            expected,
            "format {format:?}"
        );

        let mut reopened = App::new(|| {}, |_| {}, project::ProjectState::default());
        let _ = reopened.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::Open,
        )));
        let request = reopened.workspace.native_file.active_request().unwrap();
        let path = PathBuf::from(format!("moved-hierarchy.{extension}"));
        let _ = reopened.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::PickerCompleted(
                request,
                Ok(SelectedFile::new(bytes.clone(), path.clone(), format)),
            ),
        )));
        let document = decode(format, &bytes).unwrap();
        let _ = reopened.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::Decoded(
                request,
                Ok(DecodedDocument {
                    document,
                    path,
                    format,
                }),
            ),
        )));

        assert!(
            reopened.workspace.native_file.error().is_none(),
            "{format:?}: {:?}",
            reopened.workspace.native_file.error()
        );
        assert_eq!(
            reopened.workspace.project.native_document(),
            expected,
            "format {format:?}"
        );
        assert!(!reopened.workspace.native_file.dirty());
        assert!(reopened.workspace.table.drag_presentation().is_none());
    }
}

#[test]
fn root_row_menu_disables_sibling_actions_and_keyboard_skips_them() {
    let mut app = attribute_app();
    let root = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    move_pointer(&mut app, Point::new(180.0, 130.0));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::OpenRowMenu(
        package_id(&app, &root),
    ))));

    assert!(app.workspace.table.row_menu_target_is_root());
    assert_eq!(
        app.workspace.table.row_menu_action(),
        Some(RowMenuAction::NewParent)
    );
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ArrowUp),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(
        app.workspace.table.row_menu_action(),
        Some(RowMenuAction::NewParent)
    );

    let before = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::ContextMenu(
        ContextMenuEvent::Activate(RowMenuAction::AddSiblingBefore),
    ))));
    assert_eq!(app.workspace.project.wbs, before);
    assert!(app.workspace.table.context_menu.is_some());
}

#[test]
fn row_menu_shortcut_without_selection_and_stale_action_are_noops() {
    let mut app = row_insertion_app();
    let before = app.workspace.project.wbs.clone();
    app.workspace.table.selected = None;

    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ContextMenu),
        keyboard::Modifiers::empty(),
    );
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::ContextMenu(
        ContextMenuEvent::Activate(RowMenuAction::AddSiblingAfter),
    ))));

    assert_eq!(app.workspace.project.wbs, before);
    assert!(app.workspace.table.context_menu.is_none());
    assert!(app.workspace.attribute_error.is_none());
}

#[test]
fn import_replaces_package_ids_only_after_success() {
    let mut app = attribute_app();
    let original = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .id();

    app.workspace.apply_import_result(Err("cancelled".into()));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .id(),
        original
    );

    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));
    assert_ne!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .root()
            .content
            .id(),
        original
    );
}

fn move_pointer(app: &mut App, position: Point) {
    let _ = app.update(Message::Event(
        Event::Mouse(mouse::Event::CursorMoved { position }),
        window::Id::unique(),
    ));
}

#[test]
fn nested_table_and_definition_events_preserve_modal_dispatch() {
    use crate::ui::components::stdwidget_wbs_table::Event as TableEvent;
    use crate::view::Event as ViewEvent;

    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
        value: "Updated".into(),
    })));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::SaveAttribute)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Updated")
    );

    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    assert!(app.workspace.shell.attributes_open);
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::OpenRowMenu(
        package_id(&app, &code),
    ))));
    assert!(app.workspace.table.context_menu.is_none());
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert!(!app.workspace.shell.attributes_open);
}

#[test]
fn workspace_messages_respect_definition_modal_and_restore_focus() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();

    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    assert!(app.workspace.shell.attributes_open);
    let _ = app.update(Message::Workspace(workspace::Message::Table(
        TableEvent::EditAttribute {
            package_id: package_id(&app, &code),
            attribute_id: attribute_id(&app, "Abstract"),
        },
    )));
    assert!(app.workspace.value_editor.draft.is_none());

    let _ = app.update(crate::view::route_event(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert!(app.workspace.definitions_draft.is_none());
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::AddAttribute)
    );
}

#[test]
fn about_and_package_modals_block_background_workspace_events() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let package = package_id(&app, &code);
    let attribute = attribute_id(&app, "Abstract");
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package,
        attribute_id: attribute,
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Saved before dialog".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let original = app.workspace.project.wbs.clone();

    move_pointer(&mut app, Point::new(100.0, 100.0));
    let _ = app.update(Message::View(ViewEvent::Table(
        TableEvent::StartColumnResize(1),
    )));
    let widths = app.workspace.table.column_widths.clone();
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::Help,
    ))));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Activate)));
    assert!(app.workspace.shell.about_open);
    move_pointer(&mut app, Point::new(300.0, 100.0));
    assert_eq!(app.workspace.table.column_widths, widths);
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::OpenRowMenu(
        package,
    ))));
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package),
    )));
    let _ = app.update(Message::Undo);
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: package,
        attribute_id: attribute,
        value: "Unexpected".into(),
    })));
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.table.context_menu.is_none());
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(app.workspace.project.wbs, original);
    let _ = app.update(Message::View(ViewEvent::Action(Action::CloseAbout)));

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package),
    )));
    assert!(app.workspace.value_editor.draft.is_some());
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: package,
        attribute_id: attribute,
        value: "Unexpected".into(),
    })));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::SaveAttribute)));
    let _ = app.update(Message::Undo);
    assert!(matches!(
        app.workspace
            .value_editor
            .draft
            .as_ref()
            .map(|editor| &editor.target),
        Some(AttributeTarget::Package { .. })
    ));
    assert_eq!(app.workspace.project.wbs, original);
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Cancel)));
    assert_eq!(
        app.workspace.dialog_feedback,
        Some("Work-package changes cancelled.")
    );
}

#[test]
fn escape_goes_to_active_modal_before_a_stale_table_menu() {
    for about in [true, false] {
        let mut app = attribute_app();
        let code = HierarchyCode::parse("1.2").unwrap();
        if about {
            let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
                MenuId::Help,
            ))));
            let _ = app.update(Message::View(ViewEvent::Action(Action::Activate)));
        } else {
            let _ = app.update(Message::View(ViewEvent::Tree(
                org_chart::Event::EditPackage(package_id(&app, &code)),
            )));
        }
        app.workspace.table.context_menu = Some(wbs_table::Position { x: 1.0, y: 1.0 });
        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Escape),
            keyboard::Modifiers::default(),
        );
        assert!(!app.workspace.shell.about_open);
        assert!(app.workspace.value_editor.draft.is_none());
        assert!(app.workspace.table.context_menu.is_some());
        if !about {
            assert_eq!(
                app.workspace.dialog_feedback,
                Some("Work-package changes cancelled.")
            );
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn import_completion_is_not_dropped_by_about_or_package_modal() {
    for about in [true, false] {
        for succeeds in [true, false] {
            let mut app = attribute_app();
            let _ = app.workspace.import.start();
            let request = app.workspace.import.active_request();
            if about {
                let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
                    MenuId::Help,
                ))));
                let _ = app.update(Message::View(ViewEvent::Action(Action::Activate)));
            } else {
                let code = HierarchyCode::parse("1.2").unwrap();
                let _ = app.update(Message::View(ViewEvent::Tree(
                    org_chart::Event::EditPackage(package_id(&app, &code)),
                )));
                assert!(app.workspace.value_editor.draft.is_some());
            }
            let result = if succeeds {
                Ok(include_bytes!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/test_resources/import_valid.xlsx"
                ))
                .to_vec())
            } else {
                Err("read failed".to_owned())
            };
            let _ = app.update(Message::Workspace(workspace::Message::Import(
                workspace::import::Event::Completed(request, result),
            )));
            assert_eq!(
                app.workspace.import.status,
                if succeeds {
                    ImportStatus::Imported
                } else {
                    ImportStatus::Error
                }
            );
            assert_eq!(app.workspace.shell.about_open, about);
            if !about {
                assert_eq!(app.workspace.value_editor.draft.is_some(), !succeeds);
            }
        }
    }
}

#[test]
fn dialog_feedback_distinguishes_save_cancel_and_failed_save() {
    let mut app = attribute_app();
    let original = app.workspace.project.definitions.clone();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(0, AttributeType::date()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(app.workspace.shell.attributes_open);
    assert_eq!(app.workspace.dialog_feedback, None);
    assert!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .error
            .as_deref()
            .is_some_and(|error| error.contains("converting nonempty values"))
    );
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert_eq!(
        app.workspace.dialog_feedback,
        Some("Attribute changes cancelled.")
    );
    assert_eq!(app.workspace.project.definitions, original);

    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    assert_eq!(app.workspace.dialog_feedback, None);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(app.workspace.dialog_feedback, Some("Attributes saved."));

    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    assert_eq!(app.workspace.dialog_feedback, None);
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(app.workspace.dialog_feedback, Some("Work package saved."));
}

#[cfg(not(target_arch = "wasm32"))]
fn assert_editor_feedback_replaces_mermaid_feedback(save: bool) {
    use crate::app::workspace::export::Completion;

    for definitions in [true, false] {
        let mut app = attribute_app();
        let _ = begin_mermaid_export(&mut app);
        let request = app.workspace.export.active_request().unwrap();
        let _ = app.update(mermaid_completion(request, Ok(Completion::Saved)));
        assert_eq!(
            app.workspace.export.feedback(),
            Some("Mermaid Markdown exported.")
        );

        let expected = if definitions {
            let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
            let event = if save {
                definitions_editor::Event::Save
            } else {
                definitions_editor::Event::Cancel
            };
            let _ = app.update(Message::View(ViewEvent::Definition(event)));
            if save {
                "Attributes saved."
            } else {
                "Attribute changes cancelled."
            }
        } else {
            let code = HierarchyCode::parse("1.2").unwrap();
            let _ = app.update(Message::View(ViewEvent::Tree(
                org_chart::Event::EditPackage(package_id(&app, &code)),
            )));
            let event = if save {
                ValueEvent::Save
            } else {
                ValueEvent::Cancel
            };
            let _ = app.update(Message::View(ViewEvent::ValueEditor(event)));
            if save {
                "Work package saved."
            } else {
                "Work-package changes cancelled."
            }
        };
        assert_eq!(app.workspace.dialog_feedback, Some(expected));
        assert_eq!(app.workspace.export.feedback(), None);

        // A late duplicate completion must not reinstate the old feedback.
        let _ = app.update(mermaid_completion(request, Ok(Completion::Saved)));
        assert_eq!(app.workspace.export.feedback(), None);
        assert_eq!(app.workspace.dialog_feedback, Some(expected));
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn editor_saved_feedback_replaces_mermaid_feedback() {
    assert_editor_feedback_replaces_mermaid_feedback(true);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn editor_cancelled_feedback_replaces_mermaid_feedback() {
    assert_editor_feedback_replaces_mermaid_feedback(false);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn editor_escape_cancellation_replaces_mermaid_feedback() {
    use crate::app::workspace::export::Completion;

    for definitions in [true, false] {
        let mut app = attribute_app();
        let _ = begin_mermaid_export(&mut app);
        let request = app.workspace.export.active_request().unwrap();
        let _ = app.update(mermaid_completion(request, Ok(Completion::Saved)));

        if definitions {
            let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
        } else {
            let code = HierarchyCode::parse("1.2").unwrap();
            let _ = app.update(Message::View(ViewEvent::Tree(
                org_chart::Event::EditPackage(package_id(&app, &code)),
            )));
        }

        let _ = app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Escape),
            keyboard::Modifiers::empty(),
        );

        assert_eq!(
            app.workspace.dialog_feedback,
            Some(if definitions {
                "Attribute changes cancelled."
            } else {
                "Work-package changes cancelled."
            })
        );
        assert_eq!(app.workspace.export.feedback(), None);
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn native_file_save_feedback_replaces_mermaid_feedback() {
    use crate::app::workspace::export::Completion;
    use crate::app::workspace::native_file::{
        Event as NativeFileEvent, FileAssociation, SaveCompletion,
    };
    use std::path::PathBuf;
    use wbs_builder_core::persistence::NativeFileFormat;

    for (completion, expected) in [
        (
            SaveCompletion::Verified(FileAssociation::native(
                PathBuf::from("saved.json"),
                NativeFileFormat::Json,
            )),
            "File saved.",
        ),
        (SaveCompletion::HandedOff, "Download handed to the browser."),
    ] {
        let mut app = attribute_app();
        let _ = begin_mermaid_export(&mut app);
        let mermaid_request = app.workspace.export.active_request().unwrap();
        let _ = app.update(mermaid_completion(mermaid_request, Ok(Completion::Saved)));

        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::SaveAs,
        )));
        let save_request = app.workspace.native_file.active_request().unwrap();
        let _ = app.update(Message::Workspace(workspace::Message::NativeFile(
            NativeFileEvent::SaveCompleted(save_request, completion),
        )));

        assert_eq!(app.workspace.dialog_feedback, Some(expected));
        assert_eq!(app.workspace.export.feedback(), None);
        let _ = app.update(mermaid_completion(mermaid_request, Ok(Completion::Saved)));
        assert_eq!(app.workspace.dialog_feedback, Some(expected));
        assert_eq!(app.workspace.export.feedback(), None);
    }
}

#[cfg(target_os = "windows")]
#[test]
fn definition_modal_blocks_window_messages_until_closed() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let original_window = window::Id::unique();
    let replacement_window = window::Id::unique();
    app.window_id = Some(original_window);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));

    let _ = app.update(Message::View(ViewEvent::Menu(
        crate::ui::components::stdwidget_menu_bar::Message::WindowControl(WindowControl::Close),
    )));
    let _ = app.update(Message::MaximizedChanged(true));
    let _ = app.update(Message::WindowIdentified(Some(replacement_window)));
    assert_eq!(app.window_id, Some(original_window));
    assert!(!app.maximized);
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::AttributesClose)
    );

    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    let _ = app.update(Message::MaximizedChanged(true));
    let _ = app.update(Message::WindowIdentified(Some(replacement_window)));
    assert!(app.maximized);
    assert_eq!(app.window_id, Some(replacement_window));
}

#[test]
fn nested_tree_and_value_editor_events_edit_a_package() {
    use crate::view::{Event as ViewEvent, org_chart};

    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        value_editor::Event::PackageInput {
            attribute_id: attribute_id_at(&app, 0),
            value: "Updated".into(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        value_editor::Event::Save,
    )));
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Updated")
    );
}

#[test]
fn tree_event_tracks_package_after_hierarchy_changes() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let id = package_id(&app, &code);
    app.workspace
        .project
        .wbs
        .as_mut()
        .unwrap()
        .insert_parent(&code)
        .unwrap();

    let _ = app.update(Message::Workspace(workspace::Message::Tree(
        org_chart::Event::EditPackage(id),
    )));
    assert!(matches!(
        &app.workspace.value_editor.draft,
        Some(AttributeEditor {
            target: AttributeTarget::Package { code, .. },
            ..
        }) if *code == HierarchyCode::parse("1.2.1").unwrap()
    ));
}

#[test]
fn stale_tree_event_cannot_edit_reimported_package() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let old_id = package_id(&app, &code);
    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));

    let _ = app.update(Message::Workspace(workspace::Message::Tree(
        org_chart::Event::EditPackage(old_id),
    )));
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(
        app.workspace.attribute_error.as_deref(),
        Some("The work package is no longer available.")
    );
}

#[test]
fn table_event_tracks_renumbered_package_and_renamed_attribute() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let event = TableEvent::CellInput {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
        value: "Updated".into(),
    };
    app.workspace
        .project
        .wbs
        .as_mut()
        .unwrap()
        .insert_parent(&code)
        .unwrap();
    let mut definitions = app.workspace.project.definitions.clone();
    let names = definitions
        .as_slice()
        .iter()
        .map(|definition| {
            if definition.name == "Abstract" {
                "Heading".to_owned()
            } else {
                definition.name.clone()
            }
        })
        .collect::<Vec<_>>();
    definitions.rename_all(&names).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();

    let _ = app.update(Message::Workspace(workspace::Message::Table(event)));
    let _ = app.update(Message::Workspace(workspace::Message::Table(
        TableEvent::SaveAttribute,
    )));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&HierarchyCode::parse("1.2.1").unwrap(), "Heading"),
        Some("Updated")
    );
}

#[test]
fn stale_table_events_cannot_edit_replaced_packages_or_attributes() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let old_package = package_id(&app, &code);
    let old_attribute = attribute_id(&app, "Abstract");
    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));

    let _ = app.update(Message::Workspace(workspace::Message::Table(
        TableEvent::EditAttribute {
            package_id: old_package,
            attribute_id: old_attribute,
        },
    )));
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(
        app.workspace.attribute_error.as_deref(),
        Some("The work package is no longer available.")
    );

    let mut definitions = app.workspace.project.definitions.clone();
    let index = definitions
        .as_slice()
        .iter()
        .position(|definition| definition.id == old_attribute)
        .unwrap();
    definitions.remove(index).unwrap();
    definitions.insert_text(index, "Abstract").unwrap();
    app.workspace
        .apply_definitions(definitions, &[old_attribute])
        .unwrap();
    let _ = app.update(Message::Workspace(workspace::Message::Table(
        TableEvent::EditAttribute {
            package_id: package_id(&app, &code),
            attribute_id: old_attribute,
        },
    )));
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(
        app.workspace.attribute_error.as_deref(),
        Some("The attribute is no longer available.")
    );
}

#[test]
fn inserting_parent_commits_draft_and_undo_tracks_moved_node() {
    let mut app = attribute_app();
    let root = HierarchyCode::parse("1.2").unwrap();
    let child = HierarchyCode::parse("1.2.1").unwrap();
    let moved = HierarchyCode::parse("1.2.1.1").unwrap();
    let widths = app.workspace.table.column_widths.clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &child),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Updated".to_owned()),
    )));
    move_pointer(&mut app, Point::new(220.0, 170.0));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::OpenRowMenu(
        package_id(&app, &root),
    ))));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&root));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::ContextMenu(
        ContextMenuEvent::Activate(RowMenuAction::NewParent),
    ))));
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.table.context_menu.is_none());
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&root));
    assert_eq!(app.workspace.table.column_widths, widths);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&moved, "Abstract"),
        Some("Updated")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&moved, "Abstract"),
        Some("Analysis")
    );
}

#[test]
fn chart_last_child_preserves_existing_children_and_prior_undo() {
    let mut app = chart_children_app(5);
    let root = HierarchyCode::parse("1.2").unwrap();
    let existing_child = HierarchyCode::parse("1.2.5").unwrap();
    let detail = HierarchyCode::parse("1.2.5.3").unwrap();
    let new_child = HierarchyCode::parse("1.2.6").unwrap();
    let before_ids: Vec<_> = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .iter()
        .map(|node| (node.content.hierarchy_code.clone(), node.content.id()))
        .collect();

    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &detail),
        attribute_id: attribute_id(&app, "Name"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Changed".to_owned()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(package_id(&app, &root)),
    )));
    assert!(
        app.workspace.table.context_menu.is_none(),
        "the chart menu must not reuse WbsTable context-menu state"
    );

    let activation = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );

    assert_eq!(app.workspace.table.selected.as_ref(), Some(&new_child));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&new_child, "Name"),
        Some("")
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&existing_child, "Name"),
        Some("Last")
    );
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(
        wbs.child_codes(&root)
            .unwrap()
            .iter()
            .map(|code| code.to_string())
            .collect::<Vec<_>>(),
        ["1.2.2", "1.2.5", "1.2.6"]
    );
    for (code, id) in before_ids {
        assert_eq!(wbs.node(&code).unwrap().content.id(), id);
    }
    assert_eq!(wbs.attribute(&detail, "Name"), Some("Changed"));
    assert!(app.workspace.native_file.dirty());
    assert!(app.workspace.project.can_undo());
    assert!(activation.units() > 0);

    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&detail, "Name"),
        Some("Detail")
    );
    assert!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .node(&new_child)
            .is_some()
    );
}

#[test]
fn grid_first_child_insertion_keeps_existing_first_child_semantics() {
    let mut app = chart_children_app(5);
    app.workspace.shell.view_mode = ViewMode::Grid;
    let parent = HierarchyCode::parse("1.2").unwrap();
    let existing = HierarchyCode::parse("1.2.2").unwrap();
    let existing_id = package_id(&app, &existing);
    app.workspace.table.selected = Some(parent.clone());

    Workspace::insert_row(&mut app.workspace, RowInsertion::AddFirstChild).unwrap();

    let inserted = HierarchyCode::parse("1.2.1").unwrap();
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&inserted));
    assert_eq!(wbs.attribute(&inserted, "Name"), Some(""));
    assert_eq!(wbs.node(&existing).unwrap().content.id(), existing_id);
    assert_eq!(
        wbs.child_codes(&parent)
            .unwrap()
            .iter()
            .map(|code| code.to_string())
            .collect::<Vec<_>>(),
        ["1.2.1", "1.2.2", "1.2.5"]
    );
    assert!(app.workspace.native_file.dirty());
}

#[test]
fn chart_last_child_can_use_maximum_segment() {
    let mut app = chart_children_app(u32::MAX - 1);
    let parent = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(package_id(&app, &parent)),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );
    let inserted = HierarchyCode::parse("1.2.4294967295").unwrap();
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&inserted));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&inserted, "Name"),
        Some("")
    );
    assert!(app.workspace.attribute_error.is_none());
}

#[test]
fn chart_last_child_overflow_preserves_valid_draft_history_and_project() {
    let mut app = chart_children_app(u32::MAX);
    let target = HierarchyCode::parse("1.2").unwrap();
    let target_id = package_id(&app, &target);
    app.workspace
        .project
        .save_edit(&project::Edit::Single {
            code: target.clone(),
            name: "Name".into(),
            value: "Prior".into(),
        })
        .unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: target_id,
        attribute_id: attribute_id(&app, "Name"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Pending".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(target_id),
    )));
    let before = app.workspace.project.wbs.clone();
    let dirty = app.workspace.native_file.dirty();
    let task = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(app.workspace.project.wbs, before);
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "Pending"
    );
    assert_eq!(app.workspace.native_file.dirty(), dirty);
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&target));
    assert!(app.workspace.attribute_error.is_some());
    assert!(task.units() > 0);
    assert!(app.workspace.project.undo().unwrap());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&target, "Name"),
        Some("Parent")
    );
    assert!(!app.workspace.project.can_undo());
}

#[test]
fn failed_chart_add_child_preserves_draft_project_history_and_restores_origin_focus() {
    let mut app = row_insertion_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let target = HierarchyCode::parse("1.2").unwrap();
    let target_id = package_id(&app, &target);
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: target_id,
        attribute_id: app.workspace.project.definitions.as_slice()[0].id,
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("too-long".to_owned()),
    )));
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::OpenContextMenu(target_id),
    )));
    let before = app.workspace.project.wbs.clone();
    let dirty_before = app.workspace.native_file.dirty();
    let failure = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(app.workspace.project.wbs, before);
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "too-long"
    );
    assert_eq!(app.workspace.native_file.dirty(), dirty_before);
    assert!(app.workspace.table.context_menu.is_none());
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&target));
    assert!(
        app.workspace
            .attribute_error
            .as_deref()
            .unwrap()
            .contains("characters")
    );
    assert!(!app.workspace.project.undo_history.can_undo());
    assert!(failure.units() > 0);
}

#[test]
fn dismissing_row_menu_preserves_draft_and_import_resets_selection() {
    let mut app = attribute_app();
    let root = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &root),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Draft".to_owned()),
    )));
    move_pointer(&mut app, Point::new(100.25, 180.75));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::OpenRowMenu(
        package_id(&app, &root),
    ))));
    assert_eq!(
        app.workspace.table.context_menu,
        Some(wbs_table::Position {
            x: 100.25,
            y: 180.75
        })
    );
    move_pointer(&mut app, Point::new(300.0, 400.0));
    assert_eq!(
        app.workspace.table.context_menu,
        Some(wbs_table::Position {
            x: 100.25,
            y: 180.75
        })
    );
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&root));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::default(),
    );
    assert!(app.workspace.table.context_menu.is_none());
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "Draft"
    );
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::OpenRowMenu(
        package_id(&app, &root),
    ))));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::ContextMenu(
        ContextMenuEvent::Dismiss,
    ))));
    assert!(app.workspace.table.context_menu.is_none());
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "Draft"
    );
    let replacement = app.workspace.project.wbs.clone().unwrap();
    app.workspace
        .apply_import_result(Err("cancelled".to_owned()));
    assert!(app.workspace.table.selected.is_some());
    app.workspace.apply_imported_wbs(replacement).unwrap();
    assert!(app.workspace.table.selected.is_none());
    assert!(app.workspace.table.context_menu.is_none());
}

#[test]
fn opening_row_menu_without_pointer_preserves_selection() {
    let mut app = attribute_app();
    let selected = HierarchyCode::parse("1.2.1").unwrap();
    app.workspace.table.selected = Some(selected.clone());

    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::OpenRowMenu(
        package_id(&app, &HierarchyCode::parse("1.2").unwrap()),
    ))));

    assert_eq!(app.workspace.table.selected, Some(selected));
    assert!(app.workspace.table.context_menu.is_none());
    assert_eq!(
        app.workspace.attribute_error.as_deref(),
        Some("The pointer position is not available.")
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn import_request_task_and_completion_route_through_workspace() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(crate::view::route_event(ViewEvent::Menu(
        crate::ui::components::stdwidget_menu_bar::Message::Action(Action::Toggle(MenuId::File)),
    )));
    let request = app.update(crate::view::route_event(ViewEvent::Menu(
        crate::ui::components::stdwidget_menu_bar::Message::Action(Action::Execute(
            CommandId::Import,
        )),
    )));
    assert_eq!(request.units(), 1);
    assert_eq!(app.workspace.import.status, ImportStatus::Idle);

    let picker = app.update(Message::Workspace(workspace::Message::OpenImport));
    assert_eq!(picker.units(), 1);
    assert_eq!(app.workspace.import.status, ImportStatus::Reading);
    let request = app.workspace.import.active_request();
    let _ = app.update(Message::Workspace(workspace::Message::Import(
        workspace::import::Event::Completed(request, Err("No workbook was selected.".into())),
    )));
    assert_eq!(app.workspace.import.status, ImportStatus::Error);
    assert_eq!(
        app.workspace.import.error.as_deref(),
        Some("No workbook was selected.")
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn import_ignores_stale_completions_while_a_new_request_is_active() {
    let mut app = attribute_app();
    let original = app.workspace.project.wbs.clone();
    let _ = app.workspace.import.start();
    let first = app.workspace.import.active_request();
    assert!(app.workspace.import.start().is_none());
    let _ = app.update(Message::Workspace(workspace::Message::Import(
        workspace::import::Event::Completed(first, Err("cancelled".into())),
    )));
    let _ = app.workspace.import.start();
    let second = app.workspace.import.active_request();
    assert_ne!(first, second);

    let _ = app.update(Message::Workspace(workspace::Message::Import(
        workspace::import::Event::Completed(
            first,
            Ok(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/test_resources/import_valid.xlsx"
            ))
            .to_vec()),
        ),
    )));
    assert_eq!(app.workspace.project.wbs, original);
    assert_eq!(app.workspace.import.status, ImportStatus::Reading);
    assert_eq!(app.workspace.import.active_request(), second);

    let _ = app.update(Message::Workspace(workspace::Message::Import(
        workspace::import::Event::Completed(second, Err("read failed".into())),
    )));
    assert_eq!(app.workspace.import.error.as_deref(), Some("read failed"));
    assert_eq!(app.workspace.project.wbs, original);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn import_completion_is_not_dropped_by_definition_modal() {
    let mut app = attribute_app();
    let _ = app.workspace.import.start();
    let request = app.workspace.import.active_request();
    app.workspace.shell.attributes_open = true;
    let _ = app.update(Message::Workspace(workspace::Message::Import(
        workspace::import::Event::Completed(request, Err("cancelled".into())),
    )));
    assert_eq!(app.workspace.import.status, ImportStatus::Error);
    assert_eq!(app.workspace.import.error.as_deref(), Some("cancelled"));
}

#[test]
fn definition_focus_and_pointer_release_tasks_reach_app() {
    let mut app = attribute_app();
    let _ = app.update(crate::view::route_event(ViewEvent::OpenAddAttribute));
    let insert = crate::view::route_event(ViewEvent::Definition(definitions_editor::Event::Insert));
    assert!(matches!(
        &insert,
        Message::Workspace(workspace::Message::Definition(
            definitions_editor::Event::Insert
        ))
    ));
    assert_eq!(app.update(insert).units(), 2);
    assert_eq!(
        app.update(Message::Workspace(workspace::Message::PointerReleased))
            .units(),
        1
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_file_selection_imports_and_preserves_the_wbs_on_cancel_or_failure() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.workspace.import.start();
    let request = app.workspace.import.active_request();
    let _ = app.update(Message::Workspace(workspace::Message::Import(
        workspace::import::Event::Completed(
            request,
            Ok(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/test_resources/import_valid.xlsx"
            ))
            .to_vec()),
        ),
    )));
    assert_eq!(app.workspace.import.status, ImportStatus::Imported);
    assert_eq!(
        app.workspace.project.wbs.as_ref().unwrap().iter().count(),
        2
    );
    let before = app.workspace.project.wbs.clone();
    for error in [
        "No workbook was selected.",
        "The selected workbook could not be read.",
    ] {
        let _ = app.workspace.import.start();
        let request = app.workspace.import.active_request();
        let _ = app.update(Message::Workspace(workspace::Message::Import(
            workspace::import::Event::Completed(request, Err(error.to_owned())),
        )));
        assert_eq!(app.workspace.project.wbs, before);
        assert_eq!(app.workspace.import.status, ImportStatus::Error);
        assert_eq!(app.workspace.import.error.as_deref(), Some(error));
    }
}

#[test]
fn attribute_editor_adds_and_edits_values_only_on_save() {
    let mut app = attribute_app();
    let before = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, " Owner ".to_owned()),
    )));
    assert_eq!(app.workspace.project.wbs, before);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.attribute_error.is_none());
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute_names(), ["Abstract", "Description", "Owner"]);
    assert!(
        wbs.iter()
            .all(|node| wbs.attribute(&node.content.hierarchy_code, "Owner") == Some(""))
    );
    let code = wbs.root().children()[0].content.hierarchy_code.clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Owner"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Team".to_owned()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&code, "Owner"), Some("Team"));
    assert_eq!(
        wbs.attribute(&wbs.root().content.hierarchy_code, "Owner"),
        Some("")
    );
    assert!(std::ptr::eq(wbs.parent(&code).unwrap(), wbs.root()));
    assert!(app.workspace.value_editor.draft.is_none());
}

#[test]
fn switching_cells_commits_draft_and_escape_cancels_the_new_draft() {
    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let edited_package = package_id(&app, &code);
    let edited_attribute = attribute_id(&app, "Abstract");
    let edit = || {
        Message::View(ViewEvent::Table(TableEvent::EditAttribute {
            package_id: edited_package,
            attribute_id: edited_attribute,
        }))
    };
    let _ = app.update(edit());
    let original = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .attribute(&code, "Abstract")
        .unwrap()
        .to_owned();
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Draft".to_owned()),
    )));
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Description"),
    })));
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "Project description"
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Draft")
    );
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Discard".to_owned()),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::default(),
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Draft")
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Description"),
        Some("Project description")
    );
    assert!(app.workspace.value_editor.draft.is_none());

    let _ = app.update(edit());
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput(original.clone()),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::default(),
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some(original.as_str())
    );
    assert!(app.workspace.value_editor.draft.is_none());
}

#[test]
fn undo_distinguishes_draft_from_committed_edits() {
    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let edited_package = package_id(&app, &code);
    let edited_attribute = attribute_id(&app, "Abstract");
    let edit = || {
        Message::View(ViewEvent::Table(TableEvent::EditAttribute {
            package_id: edited_package,
            attribute_id: edited_attribute,
        }))
    };
    let undo = |app: &mut App| {
        let _ = app.handle_key(
            keyboard::Key::Character("z".into()),
            keyboard::Modifiers::CTRL,
        );
    };
    let _ = app.update(edit());
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("First".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let _ = app.update(edit());
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Second".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Third".into()),
    )));
    undo(&mut app);
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "Second"
    );
    undo(&mut app);
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "First"
    );
    undo(&mut app);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("First")
    );
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    undo(&mut app);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Project")
    );
    assert!(!app.workspace.can_undo());
}

#[test]
fn tab_commits_current_cell_before_selecting_the_next() {
    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Changed".into()),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Tab),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Changed")
    );
    assert!(app.workspace.editing_attribute(&code, "Description"));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Draft".into()),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Tab),
        keyboard::Modifiers::SHIFT,
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Description"),
        Some("Draft")
    );
    assert!(app.workspace.editing_attribute(&code, "Abstract"));
}

#[test]
fn input_from_another_cell_cannot_overwrite_the_active_cell() {
    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Changed".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Description"),
        value: "New description".into(),
    })));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Changed")
    );
    assert!(app.workspace.editing_attribute(&code, "Description"));
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "New description"
    );
}

#[test]
fn undo_menu_restores_commits_in_order_and_failed_import_keeps_history() {
    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    for value in ["First", "Second"] {
        let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
            package_id: package_id(&app, &code),
            attribute_id: attribute_id(&app, "Abstract"),
        })));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::AttributeInput(value.into()),
        )));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    }
    app.workspace.apply_import_result(Err("Cancelled".into()));
    for expected in ["First", "Project"] {
        let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
            MenuId::Edit,
        ))));
        let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
            CommandId::Undo,
        ))));
        assert_eq!(
            app.workspace
                .project
                .wbs
                .as_ref()
                .unwrap()
                .attribute(&code, "Abstract"),
            Some(expected)
        );
    }
    assert!(!app.workspace.can_undo());
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("New".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));
    assert!(!app.workspace.can_undo());
}

#[test]
fn failed_undo_reports_error_and_keeps_history() {
    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Saved".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    app.workspace
        .project
        .wbs
        .as_mut()
        .unwrap()
        .set_attribute(&code, "Abstract", "Other".into())
        .unwrap();
    let _ = app.workspace.undo();
    assert!(
        app.workspace
            .attribute_error
            .as_deref()
            .unwrap()
            .contains("Cannot undo")
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Other")
    );
    assert!(app.workspace.can_undo());
}

#[test]
fn package_edit_undo_restores_all_changed_fields_together() {
    let mut app = attribute_app();
    let before = app.workspace.project.wbs.clone();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    for index in 0..2 {
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::PackageInput {
                attribute_id: attribute_id_at(&app, index),
                value: format!("New {index}"),
            },
        )));
    }
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let _ = app.workspace.undo();
    assert_eq!(app.workspace.project.wbs, before);
}

#[test]
fn resizing_columns_clamps_widths_and_stops_on_release_or_focus_loss() {
    let mut app = attribute_app();
    let event = |event| Message::Event(Event::Mouse(event), window::Id::unique());
    let move_to = |x| {
        event(mouse::Event::CursorMoved {
            position: Point::new(x, 100.0),
        })
    };
    let before = app.workspace.table.column_widths.clone();
    let _ = app.update(move_to(100.0));
    let _ = app.update(Message::View(ViewEvent::Table(
        TableEvent::StartColumnResize(1),
    )));
    for (x, width) in [(210.0, 350.0), (-500.0, 80.0), (150.0, 290.0)] {
        let _ = app.update(move_to(x));
        assert_eq!(app.workspace.table.column_widths[1], width);
        assert_eq!(app.workspace.table.column_widths[0], before[0]);
        assert_eq!(app.workspace.table.column_widths[2], before[2]);
    }
    let _ = app.update(event(mouse::Event::ButtonReleased(mouse::Button::Left)));
    let _ = app.update(move_to(300.0));
    assert_eq!(app.workspace.table.column_widths[1], 290.0);
    for end in [
        event(mouse::Event::CursorLeft),
        Message::Event(
            Event::Window(window::Event::Unfocused),
            window::Id::unique(),
        ),
    ] {
        let _ = app.update(Message::View(ViewEvent::Table(
            TableEvent::StartColumnResize(0),
        )));
        let _ = app.update(end);
        let _ = app.update(move_to(400.0));
        assert_eq!(app.workspace.table.column_widths[0], before[0]);
    }
}

#[test]
fn resizing_saves_valid_inline_edits_and_preserves_invalid_drafts() {
    let mut app = attribute_app();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, "Count".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(2, AttributeType::integer()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(app.workspace.attribute_error.is_none());
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let original = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .attribute(&code, "Count")
        .unwrap()
        .to_owned();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Count"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("not an integer".into()),
    )));
    move_pointer(&mut app, Point::new(100.0, 100.0));
    let before = app.workspace.table.column_widths[3];
    let _ = app.update(Message::View(ViewEvent::Table(
        TableEvent::StartColumnResize(3),
    )));
    move_pointer(&mut app, Point::new(130.0, 100.0));
    assert_eq!(app.workspace.table.column_widths[3], before);
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "not an integer"
    );
    assert!(app.workspace.attribute_error.is_some());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Count"),
        Some(original.as_str())
    );

    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("3".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Table(
        TableEvent::StartColumnResize(3),
    )));
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Count"),
        Some("3")
    );
    move_pointer(&mut app, Point::new(160.0, 100.0));
    assert_eq!(app.workspace.table.column_widths[3], before + 30.0);
    let _ = app.update(Message::Event(
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        window::Id::unique(),
    ));
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Count"),
        Some(original.as_str())
    );
}

#[test]
fn column_widths_survive_view_switches_additions_and_failed_imports() {
    let mut app = attribute_app();
    let defaults = app.workspace.table.column_widths.clone();
    app.workspace.table.column_widths[0] = 500.0;
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::View,
    ))));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::ToggleTree,
    ))));
    assert_eq!(app.workspace.table.column_widths[0], 500.0);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, "Owner".to_owned()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(
        app.workspace.table.column_widths,
        [500.0, 240.0, 240.0, 240.0]
    );
    app.workspace
        .apply_import_result(Err("Cancelled".to_owned()));
    assert_eq!(
        app.workspace.table.column_widths,
        [500.0, 240.0, 240.0, 240.0]
    );
    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));
    assert_eq!(
        app.workspace.table.column_widths,
        [defaults[0], defaults[1], defaults[2], 240.0]
    );
    assert_eq!(app.workspace.shell.view_mode, ViewMode::Tree);
}

#[test]
fn package_editor_escape_discards_all_drafts() {
    let mut app = attribute_app();
    let before = app.workspace.project.wbs.clone();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    for index in 0..2 {
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::PackageInput {
                attribute_id: attribute_id_at(&app, index),
                value: "Discard".to_owned(),
            },
        )));
    }
    let key = keyboard::Key::Named(keyboard::key::Named::Escape);
    let _ = app.update(Message::Event(
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        }),
        window::Id::unique(),
    ));
    assert_eq!(app.workspace.project.wbs, before);
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        &app.workspace.project.definitions,
        before.as_ref().unwrap().definitions()
    );
}

#[test]
fn hierarchy_only_package_can_open_and_save_without_changing_its_code() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let code = HierarchyCode::parse("1.2").unwrap();
    app.workspace.project.wbs = Some(
        WorkBreakdownStructure::new(
            tree_struct::NodeBuilder::new(crate::model::WorkPackageSeed::new(code.clone(), vec![]))
                .build(),
            vec![],
        )
        .unwrap(),
    );
    let before = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    assert!(app.workspace.value_editor.draft.is_some());
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(app.workspace.project.wbs, before);
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.attribute_error.is_none());
}

#[test]
fn package_editor_saves_all_fields_and_cancel_discards_them() {
    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let before = app.workspace.project.wbs.clone();
    for cancel in [true, false] {
        let _ = app.update(Message::View(ViewEvent::Tree(
            org_chart::Event::EditPackage(package_id(&app, &code)),
        )));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::PackageInput {
                attribute_id: attribute_id_at(&app, 0),
                value: "Changed".to_owned(),
            },
        )));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::PackageInput {
                attribute_id: attribute_id_at(&app, 1),
                value: String::new(),
            },
        )));
        assert_eq!(app.workspace.project.wbs, before);
        let _ = app.update(if cancel {
            Message::View(ViewEvent::ValueEditor(ValueEvent::Cancel))
        } else {
            Message::View(ViewEvent::ValueEditor(ValueEvent::Save))
        });
        assert!(app.workspace.value_editor.draft.is_none());
        if cancel {
            assert_eq!(app.workspace.project.wbs, before);
        }
    }
    assert_eq!(
        app.workspace.project.wbs.as_ref().unwrap().ordered_values(
            &app.workspace
                .project
                .wbs
                .as_ref()
                .unwrap()
                .node(&code)
                .unwrap()
                .content
        ),
        ["Changed", ""]
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .child_codes(&code),
        before.as_ref().unwrap().child_codes(&code)
    );
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    let saved = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: crate::model::AttributeId::new(),
            value: "Invalid".to_owned(),
        },
    )));
    assert!(app.workspace.attribute_error.is_some());
    assert_eq!(app.workspace.project.wbs, saved);
}

#[test]
fn hyperlink_child_stages_until_atomic_package_save_and_undo() {
    use crate::model::{AttributeDefinition, HyperlinkValue};
    use crate::ui::components::stdwidget_hyperlink_editor::Event as LinkEvent;

    let mut app = attribute_app();
    let mut definitions = app.workspace.project.definitions.clone();
    definitions.set_text_settings(0, None, Some(100)).unwrap();
    let mut link = AttributeDefinition::text("Docs".into());
    link.change_type(AttributeType::Hyperlink);
    let link_id = link.id;
    let mut rows = definitions.as_slice().to_vec();
    rows.push(link);
    definitions.replace_all(rows).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let before = app.workspace.project.wbs.clone();
    let text_id = attribute_id_at(&app, 0);
    let open = |app: &mut App| {
        let _ = app.update(Message::View(ViewEvent::Tree(
            org_chart::Event::EditPackage(package_id(app, &code)),
        )));
    };
    let send = |app: &mut App, event| {
        let _ = app.update(Message::View(ViewEvent::ValueEditor(event)));
    };
    open(&mut app);
    send(&mut app, ValueEvent::OpenHyperlink(link_id));
    assert!(app.workspace.value_editor.hyperlink_open());
    send(
        &mut app,
        ValueEvent::Hyperlink(LinkEvent::Description("discard".into())),
    );
    send(&mut app, ValueEvent::Save);
    assert!(app.workspace.value_editor.hyperlink_open());
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    assert!(!app.workspace.value_editor.hyperlink_open());
    send(&mut app, ValueEvent::Cancel);
    assert_eq!(app.workspace.project.wbs, before);

    open(&mut app);
    send(&mut app, ValueEvent::OpenHyperlink(link_id));
    send(
        &mut app,
        ValueEvent::Hyperlink(LinkEvent::Description("Notes".into())),
    );
    send(
        &mut app,
        ValueEvent::Hyperlink(LinkEvent::Url("example.com".into())),
    );
    send(&mut app, ValueEvent::Hyperlink(LinkEvent::Save));
    assert!(!app.workspace.value_editor.hyperlink_open());
    assert_eq!(app.workspace.project.wbs, before);
    send(&mut app, ValueEvent::Cancel);
    assert_eq!(app.workspace.project.wbs, before);

    open(&mut app);
    send(&mut app, ValueEvent::OpenHyperlink(link_id));
    send(
        &mut app,
        ValueEvent::Hyperlink(LinkEvent::Description("Notes".into())),
    );
    send(
        &mut app,
        ValueEvent::Hyperlink(LinkEvent::Url("example.com".into())),
    );
    send(&mut app, ValueEvent::Hyperlink(LinkEvent::Save));
    send(
        &mut app,
        ValueEvent::PackageInput {
            attribute_id: text_id,
            value: "x".repeat(101),
        },
    );
    send(&mut app, ValueEvent::Save);
    assert!(app.workspace.value_editor.draft.is_some());
    assert!(app.workspace.attribute_error.is_some());
    assert_eq!(app.workspace.project.wbs, before);
    send(
        &mut app,
        ValueEvent::PackageInput {
            attribute_id: text_id,
            value: "Valid".into(),
        },
    );
    send(&mut app, ValueEvent::Save);
    assert!(app.workspace.value_editor.draft.is_none());
    let value = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .attribute(&code, "Docs")
        .unwrap();
    assert_eq!(
        HyperlinkValue::decode(value).unwrap(),
        HyperlinkValue::new("Notes".into(), "https://example.com".into()).unwrap()
    );
    let _ = app.update(Message::Undo);
    assert_eq!(app.workspace.project.wbs, before);
}

fn hyperlink_clipboard_app() -> (App, crate::model::AttributeId, HierarchyCode) {
    use crate::model::AttributeDefinition;

    let mut app = attribute_app();
    let mut link = AttributeDefinition::text("Docs".into());
    link.change_type(AttributeType::Hyperlink);
    let attribute_id = link.id;
    let mut definitions = app.workspace.project.definitions.clone();
    let mut rows = definitions.as_slice().to_vec();
    rows.push(link);
    definitions.replace_all(rows).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    (app, attribute_id, HierarchyCode::parse("1.2").unwrap())
}

fn open_hyperlink_clipboard_flow(
    app: &mut App,
    attribute_id: crate::model::AttributeId,
    code: &HierarchyCode,
    nested: bool,
) {
    let package_id = package_id(app, code);
    if nested {
        let _ = app.update(crate::view::route_event(ViewEvent::Tree(
            org_chart::Event::EditPackage(package_id),
        )));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::OpenHyperlink(attribute_id),
        )));
    } else {
        let _ = app.update(crate::view::route_event(ViewEvent::Table(
            TableEvent::EditAttribute {
                package_id,
                attribute_id,
            },
        )));
    }
    assert!(app.workspace.value_editor.hyperlink_open());
}

fn deliver_hyperlink_clipboard_completion(
    app: &mut App,
    session: crate::model::AttributeId,
    value: &str,
) {
    let _ = app.update(Message::Workspace(
        crate::app::workspace::Message::ValueEditor(ValueEvent::Hyperlink(
            crate::ui::components::stdwidget_hyperlink_editor::Event::ClipboardRead {
                session,
                value: Some(value.to_owned()),
            },
        )),
    ));
}

fn clipboard_completion_after_reopen_is_session_scoped(nested: bool) {
    use crate::ui::components::stdwidget_hyperlink_editor::Event as LinkEvent;

    let (mut app, attribute_id, code) = hyperlink_clipboard_app();
    let original_project = app.workspace.project.wbs.clone();
    open_hyperlink_clipboard_flow(&mut app, attribute_id, &code, nested);
    let (old_session, _) = app
        .workspace
        .value_editor
        .hyperlink_clipboard_test_state()
        .unwrap();

    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::Hyperlink(LinkEvent::Cancel),
    )));
    assert!(!app.workspace.value_editor.hyperlink_open());
    if nested {
        assert!(app.workspace.value_editor.draft.is_some());
    } else {
        assert!(app.workspace.value_editor.draft.is_none());
    }

    open_hyperlink_clipboard_flow(&mut app, attribute_id, &code, nested);
    let (new_session, initial_url) = app
        .workspace
        .value_editor
        .hyperlink_clipboard_test_state()
        .expect("reopened hyperlink child");
    assert_ne!(new_session, old_session);
    assert!(initial_url.is_empty());

    // A completion from the closed child must not update the reopened draft.
    deliver_hyperlink_clipboard_completion(&mut app, old_session, "https://stale.example/");
    let (session, url) = app
        .workspace
        .value_editor
        .hyperlink_clipboard_test_state()
        .expect("reopened hyperlink child");
    assert_eq!(session, new_session);
    assert!(url.is_empty());
    assert_eq!(app.workspace.project.wbs, original_project);

    // The completion delivered through the app root updates only this session.
    deliver_hyperlink_clipboard_completion(&mut app, new_session, "https://current.example/");
    let (_, url) = app
        .workspace
        .value_editor
        .hyperlink_clipboard_test_state()
        .expect("current hyperlink child");
    assert_eq!(url, "https://current.example/");
    assert_eq!(app.workspace.project.wbs, original_project);
}

#[test]
fn direct_hyperlink_clipboard_completion_routes_and_rejects_closed_session() {
    clipboard_completion_after_reopen_is_session_scoped(false);
}

#[test]
fn nested_hyperlink_clipboard_completion_routes_and_rejects_closed_session() {
    clipboard_completion_after_reopen_is_session_scoped(true);
}

#[test]
fn hyperlink_open_selects_target_and_preserves_invalid_inline_drafts() {
    use crate::model::AttributeDefinition;

    let mut app = attribute_app();
    let mut definitions = app.workspace.project.definitions.clone();
    definitions.set_text_settings(0, None, Some(100)).unwrap();
    let mut link = AttributeDefinition::text("Docs".into());
    link.change_type(AttributeType::Hyperlink);
    let id = link.id;
    let mut rows = definitions.as_slice().to_vec();
    rows.push(link);
    definitions.replace_all(rows).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    let first = HierarchyCode::parse("1.2").unwrap();
    let target = HierarchyCode::parse("1.2.1").unwrap();
    let first_id = package_id(&app, &first);
    let target_id = package_id(&app, &target);
    let before = app.workspace.project.wbs.clone();

    for mode in [ViewMode::Grid, ViewMode::Tree] {
        app.workspace.shell.view_mode = mode;
        app.workspace.table.selected = Some(first.clone());
        let event = match mode {
            ViewMode::Grid => ViewEvent::Table(TableEvent::OpenHyperlink {
                package_id: target_id,
                attribute_id: id,
            }),
            ViewMode::Tree => ViewEvent::Tree(org_chart::Event::OpenHyperlink {
                package_id: target_id,
                attribute_id: id,
            }),
        };
        let _ = app.update(crate::view::route_event(event));
        assert_eq!(app.workspace.table.selected.as_ref(), Some(&target));
        assert!(!app.workspace.value_editor.hyperlink_open());
        assert_eq!(
            app.workspace.attribute_error.as_deref(),
            Some("No URL is set.")
        );
        assert_eq!(app.workspace.project.wbs, before);
    }

    app.workspace.shell.view_mode = ViewMode::Grid;
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::EditAttribute {
            package_id: first_id,
            attribute_id: attribute_id_at(&app, 0),
        },
    )));
    let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("x".repeat(101)),
    )));
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::OpenHyperlink {
            package_id: target_id,
            attribute_id: id,
        },
    )));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&first));
    assert!(app.workspace.value_editor.draft.is_some());
    assert!(!app.workspace.value_editor.hyperlink_open());
    assert!(app.workspace.attribute_error.is_some());
    assert_eq!(app.workspace.project.wbs, before);
}

#[test]
fn hyperlink_context_menus_offer_hidden_links_and_preserve_same_row_drafts() {
    use crate::model::AttributeDefinition;

    for mode in [ViewMode::Grid, ViewMode::Tree] {
        let mut app = attribute_app();
        let mut definitions = app.workspace.project.definitions.clone();
        definitions.set_text_settings(0, None, Some(100)).unwrap();
        let mut visible = AttributeDefinition::text("Docs".into());
        visible.change_type(AttributeType::Hyperlink);
        let mut hidden = AttributeDefinition::text("Hidden link".into());
        hidden.change_type(AttributeType::Hyperlink);
        hidden.visible = false;
        let hidden_id = hidden.id;
        let mut rows = definitions.as_slice().to_vec();
        rows.extend([visible, hidden]);
        definitions.replace_all(rows).unwrap();
        app.workspace.apply_definitions(definitions, &[]).unwrap();

        let code = HierarchyCode::parse("1.2").unwrap();
        let target = package_id(&app, &code);
        let before = app.workspace.project.wbs.clone();
        let _ = app.update(crate::view::route_event(ViewEvent::Table(
            TableEvent::EditAttribute {
                package_id: target,
                attribute_id: attribute_id_at(&app, 0),
            },
        )));
        let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
            ValueEvent::AttributeInput("x".repeat(101)),
        )));
        app.workspace.shell.view_mode = mode;
        let other = package_id(&app, &HierarchyCode::parse("1.2.1").unwrap());
        move_pointer(&mut app, Point::new(200.0, 150.0));
        let event = match mode {
            ViewMode::Grid => ViewEvent::Table(TableEvent::OpenRowMenu(other)),
            ViewMode::Tree => ViewEvent::Tree(org_chart::Event::OpenContextMenu(other)),
        };
        let _ = app.update(crate::view::route_event(event));
        assert!(app.workspace.table.context_menu.is_none());
        assert!(!app.workspace.chart.menu_is_open());
        assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));
        assert!(app.workspace.value_editor.draft.is_some());
        match mode {
            ViewMode::Grid => {
                let _ = app.update(crate::view::route_event(ViewEvent::Table(
                    TableEvent::OpenRowMenu(target),
                )));
                for _ in 0..3 {
                    let _ = app.update(crate::view::route_event(ViewEvent::Table(
                        TableEvent::ContextMenu(ContextMenuEvent::Next),
                    )));
                }
                let open = app.workspace.table.row_menu_active_event().unwrap();
                let _ = app.update(crate::view::route_event(ViewEvent::Table(
                    TableEvent::ContextMenu(open),
                )));
                let _ = app.update(crate::view::route_event(ViewEvent::Table(
                    TableEvent::ContextMenu(ContextMenuEvent::Next),
                )));
                let choice = app.workspace.table.row_menu_active_event().unwrap();
                assert!(
                    matches!(choice, ContextMenuEvent::ChooseLink { attribute_id, .. } if attribute_id == hidden_id)
                );
                let _ = app.update(crate::view::route_event(ViewEvent::Table(
                    TableEvent::ContextMenu(choice),
                )));
            }
            ViewMode::Tree => {
                let _ = app.update(crate::view::route_event(ViewEvent::Tree(
                    org_chart::Event::OpenContextMenu(target),
                )));
                let _ = app.update(crate::view::route_event(ViewEvent::Tree(
                    org_chart::Event::ContextMenu(org_chart::ContextMenuEvent::Next),
                )));
                let open = app.workspace.chart.menu_state().active_event().unwrap();
                let _ = app.update(crate::view::route_event(ViewEvent::Tree(
                    org_chart::Event::ContextMenu(open),
                )));
                let _ = app.update(crate::view::route_event(ViewEvent::Tree(
                    org_chart::Event::ContextMenu(org_chart::ContextMenuEvent::Next),
                )));
                let choice = app.workspace.chart.menu_state().active_event().unwrap();
                assert!(
                    matches!(choice, org_chart::ContextMenuEvent::ChooseLink { attribute_id, .. } if attribute_id == hidden_id)
                );
                let _ = app.update(crate::view::route_event(ViewEvent::Tree(
                    org_chart::Event::ContextMenu(choice),
                )));
            }
        }
        assert_eq!(
            app.workspace.attribute_error.as_deref(),
            Some("No URL is set.")
        );
        assert!(app.workspace.value_editor.draft.is_some());
        assert_eq!(app.workspace.project.wbs, before);
    }
}

#[test]
fn direct_hyperlink_editor_commits_one_pair_and_cancels_without_changes() {
    use crate::model::{AttributeDefinition, HyperlinkValue};
    use crate::ui::components::stdwidget_hyperlink_editor::Event as LinkEvent;

    let mut app = attribute_app();
    let mut link = AttributeDefinition::text("Docs".into());
    link.change_type(AttributeType::Hyperlink);
    let id = link.id;
    let mut definitions = app.workspace.project.definitions.clone();
    let mut rows = definitions.as_slice().to_vec();
    rows.push(link);
    definitions.replace_all(rows).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    let code = HierarchyCode::parse("1.2.1").unwrap();
    let package = package_id(&app, &code);
    let before = app.workspace.project.wbs.clone();
    let open = |app: &mut App| {
        let _ = app.update(crate::view::route_event(ViewEvent::Table(
            TableEvent::EditAttribute {
                package_id: package,
                attribute_id: id,
            },
        )));
    };
    let send = |app: &mut App, event| {
        let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
            ValueEvent::Hyperlink(event),
        )));
    };

    let focus = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::SelectRow {
            package_id: package,
            clicked_attribute_id: Some(id),
            focus_after: true,
        },
    )));
    assert!(focus.units() > 0);
    assert!(!app.workspace.value_editor.hyperlink_open());
    open(&mut app);
    assert!(app.workspace.modal_editor_open());
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));
    let navigation = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Tab),
        keyboard::Modifiers::empty(),
    );
    assert!(navigation.units() > 0);
    let other = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::SelectRow {
            package_id: package_id(&app, &other),
            clicked_attribute_id: None,
            focus_after: false,
        },
    )));
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));
    send(&mut app, LinkEvent::Url("https://example.com".into()));
    send(&mut app, LinkEvent::Save);
    assert!(app.workspace.value_editor.hyperlink_open());
    assert_eq!(app.workspace.project.wbs, before);
    send(&mut app, LinkEvent::Description("Notes".into()));
    let focus = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    assert!(focus.units() > 0);
    assert!(!app.workspace.modal_editor_open());
    assert_eq!(app.workspace.project.wbs, before);

    open(&mut app);
    send(&mut app, LinkEvent::Description("Notes".into()));
    send(&mut app, LinkEvent::Url("example.com".into()));
    send(&mut app, LinkEvent::Save);
    assert!(!app.workspace.modal_editor_open());
    let saved = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .attribute(&code, "Docs")
        .unwrap();
    assert_eq!(
        HyperlinkValue::decode(saved).unwrap(),
        HyperlinkValue::new("Notes".into(), "https://example.com".into()).unwrap()
    );
    let _ = app.update(Message::Undo);
    assert_eq!(app.workspace.project.wbs, before);
}

#[test]
fn direct_hyperlink_preserves_invalid_inline_and_rejects_intervening_edit() {
    use crate::model::{AttributeDefinition, HyperlinkValue};
    use crate::ui::components::stdwidget_hyperlink_editor::Event as LinkEvent;

    let mut app = attribute_app();
    let mut definitions = app.workspace.project.definitions.clone();
    definitions.set_text_settings(0, None, Some(100)).unwrap();
    let mut link = AttributeDefinition::text("Docs".into());
    link.change_type(AttributeType::Hyperlink);
    let id = link.id;
    let mut rows = definitions.as_slice().to_vec();
    rows.push(link);
    definitions.replace_all(rows).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    let code = HierarchyCode::parse("1.2").unwrap();
    let target = HierarchyCode::parse("1.2.1").unwrap();
    let root_id = package_id(&app, &code);
    let target_id = package_id(&app, &target);
    let text_id = attribute_id_at(&app, 0);
    let _ = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::EditAttribute {
            package_id: root_id,
            attribute_id: text_id,
        },
    )));
    let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("x".repeat(101)),
    )));
    let click = || {
        crate::view::route_event(ViewEvent::Table(TableEvent::EditAttribute {
            package_id: target_id,
            attribute_id: id,
        }))
    };
    let _ = app.update(click());
    assert!(!app.workspace.value_editor.hyperlink_open());
    assert!(app.workspace.attribute_error.is_some());
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));

    let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Valid".into()),
    )));
    let _ = app.update(click());
    assert!(app.workspace.value_editor.hyperlink_open());
    let changed = HyperlinkValue::new("Other".into(), "https://example.org".into()).unwrap();
    app.workspace
        .project
        .save_edit(&project::Edit::Single {
            code: target.clone(),
            name: "Docs".into(),
            value: changed.encode(),
        })
        .unwrap();
    let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
        ValueEvent::Hyperlink(LinkEvent::Description("New".into())),
    )));
    let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
        ValueEvent::Hyperlink(LinkEvent::Save),
    )));
    assert!(app.workspace.value_editor.hyperlink_open());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&target, "Docs"),
        Some(changed.encode().as_str())
    );
    let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
        ValueEvent::Hyperlink(LinkEvent::Cancel),
    )));
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&target, "Docs"),
        Some("")
    );
}

#[test]
fn direct_tree_hyperlink_commits_as_one_undoable_edit() {
    use crate::model::{AttributeDefinition, HyperlinkValue};
    use crate::ui::components::stdwidget_hyperlink_editor::Event as LinkEvent;

    let mut app = attribute_app();
    app.workspace.shell.view_mode = ViewMode::Tree;
    let mut definitions = app.workspace.project.definitions.clone();
    for index in 0..definitions.as_slice().len() {
        definitions.set_visible(index, false).unwrap();
    }
    let mut link = AttributeDefinition::text("Docs".into());
    link.change_type(AttributeType::Hyperlink);
    let attribute_id = link.id;
    let mut rows = definitions.as_slice().to_vec();
    rows.push(link);
    definitions.replace_all(rows).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    let code = HierarchyCode::parse("1.2").unwrap();
    let package_id = package_id(&app, &code);
    let before = app.workspace.project.wbs.clone();

    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::CardPressed(package_id),
    )));
    assert!(app.workspace.chart.has_pending_hold());
    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::EditHyperlink {
            package_id,
            attribute_id,
        },
    )));
    assert!(!app.workspace.chart.has_pending_hold());
    assert!(app.workspace.value_editor.hyperlink_open());
    assert_eq!(app.workspace.table.selected.as_ref(), Some(&code));

    let send = |app: &mut App, event| {
        let _ = app.update(crate::view::route_event(ViewEvent::ValueEditor(
            ValueEvent::Hyperlink(event),
        )));
    };
    send(&mut app, LinkEvent::Cancel);
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(app.workspace.project.wbs, before);
    let _ = app.update(crate::view::route_event(ViewEvent::Tree(
        org_chart::Event::EditHyperlink {
            package_id,
            attribute_id,
        },
    )));
    assert!(app.workspace.value_editor.hyperlink_open());
    send(&mut app, LinkEvent::Description("Notes".into()));
    send(&mut app, LinkEvent::Url("https://example.com".into()));
    send(&mut app, LinkEvent::Save);
    assert!(app.workspace.value_editor.draft.is_none());
    let saved = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .attribute(&code, "Docs")
        .unwrap();
    assert_eq!(
        HyperlinkValue::decode(saved).unwrap(),
        HyperlinkValue::new("Notes".into(), "https://example.com".into()).unwrap()
    );
    let _ = app.update(Message::Undo);
    assert_eq!(app.workspace.project.wbs, before);
}

#[test]
fn package_validation_routes_blur_and_preserves_atomic_save() {
    let mut app = attribute_app();
    let mut definitions = app.workspace.project.definitions.clone();
    for index in 0..2 {
        definitions
            .set_text_settings(index, None, Some(100))
            .unwrap();
    }
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let original = app.workspace.project.wbs.clone();
    let first = attribute_id_at(&app, 0);
    let second = attribute_id_at(&app, 1);
    let open = |app: &mut App| {
        let _ = app.update(Message::View(ViewEvent::Tree(
            org_chart::Event::EditPackage(package_id(app, &code)),
        )));
    };
    open(&mut app);
    let editor_id = app.workspace.value_editor.package_editor_id().unwrap();
    for attribute_id in [first, second] {
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::PackageInput {
                attribute_id,
                value: "x".repeat(101),
            },
        )));
    }
    assert!(
        app.workspace
            .value_editor
            .package_field_error(first)
            .is_none()
    );
    assert_eq!(
        app.handle_key(
            keyboard::Key::Named(keyboard::key::Named::Tab),
            keyboard::Modifiers::empty(),
        )
        .units(),
        2
    );
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageBlur {
            editor_id,
            attribute_id: first,
        },
    )));
    assert!(
        app.workspace
            .value_editor
            .package_field_error(first)
            .is_some()
    );
    assert!(
        app.workspace
            .value_editor
            .package_field_error(second)
            .is_none()
    );
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert!(
        app.workspace
            .value_editor
            .package_field_error(second)
            .is_some()
    );
    assert!(app.workspace.attribute_error.is_some());
    assert_eq!(app.workspace.project.wbs, original);
    for attribute_id in [first, second] {
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::PackageInput {
                attribute_id,
                value: "valid".into(),
            },
        )));
        assert!(
            app.workspace
                .value_editor
                .package_field_error(attribute_id)
                .is_none()
        );
    }
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert!(app.workspace.value_editor.draft.is_none());
    let saved = app.workspace.project.wbs.clone();
    assert_eq!(
        saved.as_ref().unwrap().attribute(&code, "Abstract"),
        Some("valid")
    );
    open(&mut app);
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: first,
            value: "x".repeat(101),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageBlur {
            editor_id,
            attribute_id: first,
        },
    )));
    assert!(
        app.workspace
            .value_editor
            .package_field_error(first)
            .is_none()
    );
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Cancel)));
    assert_eq!(app.workspace.project.wbs, saved);
}

#[test]
fn invalid_attribute_names_keep_the_editor_open_and_preserve_data() {
    let mut app = attribute_app();
    let before = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    for name in [" ", "Abstract"] {
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::Name(2, name.to_owned()),
        )));
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::Save,
        )));
        assert!(
            app.workspace
                .definitions_draft
                .as_ref()
                .unwrap()
                .name_error(2)
                .is_some()
        );
        assert!(app.workspace.shell.attributes_open);
        assert_eq!(app.workspace.project.wbs, before);
    }
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, "Cost".to_owned()),
    )));
    assert!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .error
            .is_none()
    );
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute_names(),
        ["Abstract", "Description", "Cost"]
    );
}

#[test]
fn cancelling_attribute_edits_does_not_change_data() {
    let mut app = attribute_app();
    let before = app.workspace.project.wbs.clone();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        "Project"
    );
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Discard this".to_owned()),
    )));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::Help,
    ))));
    assert_eq!(app.workspace.shell.menu.open_menu, Some(MenuId::Help));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Cancel)));
    assert_eq!(app.workspace.project.wbs, before);
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(app.workspace.attribute_error.is_none());
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, "Discard this too".to_owned()),
    )));
    let key = keyboard::Key::Named(keyboard::key::Named::Escape);
    let _ = app.update(Message::Event(
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        }),
        window::Id::unique(),
    ));
    assert_eq!(app.workspace.project.wbs, before);
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        &app.workspace.project.definitions,
        before.as_ref().unwrap().definitions()
    );
}

#[test]
fn attribute_definitions_can_be_saved_without_a_workbook() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Owner".to_owned()),
    )));
    assert!(app.workspace.project.definitions.as_slice().is_empty());
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].name,
        "Owner"
    );
    assert!(app.workspace.project.wbs.is_none());
    let id = app.workspace.project.definitions.as_slice()[0].id;
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Lead".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(app.workspace.project.definitions.as_slice()[0].name, "Lead");
    assert_eq!(app.workspace.project.definitions.as_slice()[0].id, id);
    assert!(app.workspace.project.wbs.is_none());
}

#[test]
fn inserting_in_middle_preserves_values_widths_and_cell_undo() {
    let mut app = attribute_app();
    let original = app.workspace.project.definitions.clone();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Updated".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    app.workspace.table.column_widths = vec![320.0, 180.0, 270.0];
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Select(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(1, "Owner".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute_names(), ["Abstract", "Owner", "Description"]);
    assert_eq!(wbs.attribute(&code, "Abstract"), Some("Updated"));
    assert_eq!(wbs.attribute(&code, "Owner"), Some(""));
    assert_eq!(
        wbs.attribute(&code, "Description"),
        Some("Project description")
    );
    assert_eq!(
        app.workspace.table.column_widths,
        [320.0, 180.0, 240.0, 270.0]
    );
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].id,
        original.as_slice()[0].id
    );
    assert_eq!(
        app.workspace.project.definitions.as_slice()[2].id,
        original.as_slice()[1].id
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Project")
    );
}

#[test]
fn removing_definition_is_staged_and_preserves_other_values_links_and_undo() {
    let mut app = attribute_app();
    let root = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let removed_id = app.workspace.project.definitions.as_slice()[0].id;
    let kept_id = app.workspace.project.definitions.as_slice()[1].id;
    let children: Vec<_> = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .child_codes(&root)
        .unwrap()
        .into_iter()
        .cloned()
        .collect();
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &root)),
    )));
    for (index, value) in [(0, "New title"), (1, "New details")] {
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::PackageInput {
                attribute_id: attribute_id_at(&app, index),
                value: value.into(),
            },
        )));
    }
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let before = app.workspace.project.wbs.clone();
    app.workspace.table.column_widths = vec![320.0, 170.0, 260.0];
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenMenu(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Remove,
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(app.workspace.project.wbs, before);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Select(0),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::F4),
        keyboard::Modifiers::empty(),
    );
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Enter),
        keyboard::Modifiers::empty(),
    );
    assert_eq!(app.workspace.project.wbs, before);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert_eq!(app.workspace.project.wbs, before);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Select(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Remove,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::ConfirmRemove,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, " ".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(app.workspace.project.wbs, before);
    assert!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .name_error(0)
            .is_some()
    );
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Description".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute_names(), ["Description"]);
    assert_eq!(wbs.definitions().as_slice()[0].id, kept_id);
    assert_eq!(wbs.attribute(&root, "Description"), Some("New details"));
    assert!(
        wbs.iter()
            .all(|node| !node.content.attributes().contains_key(&removed_id))
    );
    assert_eq!(
        wbs.child_codes(&root).unwrap(),
        children.iter().collect::<Vec<_>>()
    );
    assert_eq!(app.workspace.table.column_widths, [320.0, 260.0]);
    let _ = app.update(Message::Undo);
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(
        wbs.attribute(&root, "Description"),
        Some("Project description")
    );
    assert!(
        wbs.iter()
            .all(|node| !node.content.attributes().contains_key(&removed_id))
    );
    assert!(!app.workspace.can_undo());
}

#[test]
fn removing_last_definition_discards_its_history_and_works_without_a_workbook() {
    let mut app = attribute_app();
    let root = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &root),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Updated".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for _ in 0..2 {
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::Select(0),
        )));
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::Remove,
        )));
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::ConfirmRemove,
        )));
    }
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(app.workspace.project.definitions.as_slice().is_empty());
    assert!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .iter()
            .all(|node| node.content.attributes().is_empty())
    );
    assert!(!app.workspace.can_undo());
    assert_eq!(app.workspace.table.column_widths.len(), 1);

    let mut empty_app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = empty_app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = empty_app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Owner".into()),
    )));
    let _ = empty_app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let _ = empty_app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = empty_app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Select(0),
    )));
    let _ = empty_app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Remove,
    )));
    let _ = empty_app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::ConfirmRemove,
    )));
    let _ = empty_app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(
        empty_app
            .workspace
            .project
            .definitions
            .as_slice()
            .is_empty()
    );
    assert!(empty_app.workspace.project.wbs.is_none());
}

#[test]
fn visibility_stages_and_preserves_values_and_column_widths() {
    let mut app = attribute_app();
    let root = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let before = app.workspace.project.wbs.clone();
    app.workspace.table.column_widths = vec![320.0, 170.0, 260.0];
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Visible(0, false),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert_eq!(app.workspace.project.wbs, before);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Visible(0, false),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&root, "Abstract"), Some("Project"));
    let model = wbs_table::TableModel::new(wbs, &app.workspace.table.column_widths, None, None);
    assert_eq!(
        model
            .columns
            .iter()
            .map(|column| (&*column.name, column.width, column.width_index))
            .collect::<Vec<_>>(),
        [("Hierarchy Code", 320.0, 0), ("Description", 260.0, 2)]
    );
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Visible(1, false),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let model = wbs_table::TableModel::new(
        app.workspace.project.wbs.as_ref().unwrap(),
        &app.workspace.table.column_widths,
        None,
        None,
    );
    assert_eq!(model.columns.len(), 1);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Visible(0, true),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Abstract"),
        Some("Project")
    );
    assert_eq!(app.workspace.table.column_widths, [320.0, 170.0, 260.0]);
}

#[test]
fn yes_no_checkbox_edits_and_undo_work_in_both_editors() {
    let mut app = attribute_app();
    let codes: Vec<_> = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .iter()
        .map(|node| node.content.hierarchy_code.clone())
        .collect();
    for code in &codes {
        app.workspace
            .project
            .wbs
            .as_mut()
            .unwrap()
            .set_attribute(code, "Abstract", "0".into())
            .unwrap();
    }
    let root = codes[0].clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &root),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("1".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(0, AttributeType::yes_no()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Abstract"),
        Some("Yes")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Abstract"),
        Some("No")
    );
    let task = app.update(crate::view::route_event(ViewEvent::Table(
        TableEvent::ToggleAttribute {
            package_id: package_id(&app, &root),
            attribute_id: attribute_id(&app, "Abstract"),
            value: true,
        },
    )));
    assert_eq!(task.units(), 1);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Abstract"),
        Some("Yes")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Abstract"),
        Some("No")
    );
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &root)),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: attribute_id_at(&app, 0),
            value: "Yes".into(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Abstract"),
        Some("Yes")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Abstract"),
        Some("No")
    );
}

#[test]
fn choice_editors_clear_stage_and_undo_without_losing_invalid_drafts() {
    use crate::ui::components::stdwidget_choice_settings as choice_settings;

    let mut app = attribute_app();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::Insert,
        definitions_editor::Event::Name(2, "Status".into()),
        definitions_editor::Event::Kind(2, AttributeType::choice()),
        definitions_editor::Event::OpenTypeSettings(2),
        definitions_editor::Event::ChoiceSettings(choice_settings::Event::Choices(
            "Open, Done".into(),
        )),
        definitions_editor::Event::ChoiceSettings(choice_settings::Event::Dialog(
            DialogAction::Save,
        )),
        definitions_editor::Event::Insert,
        definitions_editor::Event::Name(3, "Amount".into()),
        definitions_editor::Event::Kind(3, AttributeType::integer()),
        definitions_editor::Event::Save,
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    assert!(!app.workspace.shell.attributes_open);
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let selected_package = package_id(&app, &code);
    let selected_attribute = attribute_id(&app, "Status");
    let select = |value: &str| {
        Message::View(ViewEvent::Table(TableEvent::ChooseAttribute {
            package_id: selected_package,
            attribute_id: selected_attribute,
            value: value.into(),
        }))
    };
    assert_eq!(app.update(select("Open")).units(), 1);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("Open")
    );
    let _ = app.update(select(""));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("Open")
    );

    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Amount"),
        value: "invalid".into(),
    })));
    assert_eq!(app.update(select("Done")).units(), 1);
    assert!(app.workspace.attribute_error.is_some());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("Open")
    );
    assert!(app.workspace.editing_attribute(&code, "Amount"));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Cancel)));

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: attribute_id_at(&app, 2),
            value: "".into(),
        },
    )));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("Open")
    );
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Cancel)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("Open")
    );
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: attribute_id_at(&app, 2),
            value: "Done".into(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("Done")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Status"),
        Some("Open")
    );
}

#[test]
fn currency_values_work_in_both_editors_and_undo() {
    let mut app = attribute_app();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::Insert,
        definitions_editor::Event::Name(2, "Cost".into()),
        definitions_editor::Event::Kind(2, AttributeType::currency()),
        definitions_editor::Event::Save,
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    assert!(!app.workspace.shell.attributes_open);
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let kind = app.workspace.project.definitions.as_slice()[2].kind.clone();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::CellInput {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Cost"),
        value: crate::ui::number_locale::display(&kind, "1.235").unwrap(),
    })));
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::SaveAttribute)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Cost"),
        Some("1.24")
    );
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: attribute_id_at(&app, 2),
            value: crate::ui::number_locale::display(&kind, "-2.345").unwrap(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Cost"),
        Some("-2.35")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Cost"),
        Some("1.24")
    );
}

#[test]
fn number_values_work_in_both_editors_and_undo() {
    use crate::ui::components::stdwidget_number_settings as number_settings;

    let mut app = attribute_app();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, "Amount".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(2, AttributeType::number()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(app.workspace.attribute_error.is_none());
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let kind = app.workspace.project.definitions.as_slice()[2].kind.clone();
    let localized = crate::ui::number_locale::display(&kind, "1.235").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Amount"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput(localized),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Amount"),
        Some("1.24")
    );
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: attribute_id_at(&app, 2),
            value: crate::ui::number_locale::display(&kind, "-2.345").unwrap(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Amount"),
        Some("-2.35")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Amount"),
        Some("1.24")
    );
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(2),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::NumberSettings(number_settings::Event::Minimum(
            crate::ui::number_locale::display(&kind, "1.234").unwrap(),
        )),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::NumberSettings(number_settings::Event::Dialog(
            DialogAction::Save,
        )),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert!(!app.workspace.shell.attributes_open);
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Amount"),
    })));
    let invalid = crate::ui::number_locale::display(&kind, "1.234").unwrap();
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput(invalid.clone()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(
        app.workspace.value_editor.draft.as_ref().unwrap().value,
        invalid
    );
    assert!(
        app.workspace
            .attribute_error
            .as_deref()
            .unwrap()
            .contains("rounded")
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Amount"),
        Some("1.24")
    );
}

#[test]
fn integer_editor_validates_bounds_and_undo_uses_normalized_value() {
    use crate::ui::components::stdwidget_integer_settings as integer_settings;

    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, "Count".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(2, AttributeType::integer()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::OpenTypeSettings(2),
    )));
    for event in [
        integer_settings::Event::Minimum("-2".into()),
        integer_settings::Event::Maximum("5".into()),
        integer_settings::Event::Default("0".into()),
        integer_settings::Event::Dialog(DialogAction::Save),
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(
            definitions_editor::Event::IntegerSettings(event),
        )));
    }
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let root = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Count"),
        Some("0")
    );
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &root),
        attribute_id: attribute_id(&app, "Count"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("006".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert!(app.workspace.attribute_error.is_some());
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("003".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Count"),
        Some("3")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Count"),
        Some("0")
    );
}

#[test]
fn reordering_definitions_moves_widths_without_moving_values() {
    let mut app = attribute_app();
    let before = app.workspace.project.wbs.clone().unwrap();
    let root = before.root().content.hierarchy_code.clone();
    let ids: Vec<_> = app
        .workspace
        .project
        .definitions
        .as_slice()
        .iter()
        .map(|d| d.id)
        .collect();
    app.workspace.table.column_widths = vec![320.0, 170.0, 260.0];
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Select(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Reorder(false),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert_eq!(app.workspace.project.wbs.as_ref().unwrap(), &before);
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::DragStart(0),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Drop(1),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute_names(), ["Description", "Abstract"]);
    assert_eq!(wbs.definitions().as_slice()[0].id, ids[1]);
    assert_eq!(wbs.attribute(&root, "Abstract"), Some("Project"));
    assert_eq!(
        wbs.attribute(&root, "Description"),
        Some("Project description")
    );
    assert_eq!(app.workspace.table.column_widths, [320.0, 260.0, 170.0]);
}

#[test]
fn renaming_swapped_definitions_preserves_values_and_undo_by_id() {
    let mut app = attribute_app();
    let root = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let ids = app
        .workspace
        .project
        .definitions
        .as_slice()
        .iter()
        .map(|d| d.id)
        .collect::<Vec<_>>();
    for (name, value) in [
        ("Abstract", "Updated title"),
        ("Description", "Updated details"),
    ] {
        let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
            package_id: package_id(&app, &root),
            attribute_id: attribute_id(&app, name),
        })));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::AttributeInput(value.into()),
        )));
        let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    }
    app.workspace.table.column_widths = vec![320.0, 170.0, 260.0];
    let before = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Description".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(1, "Abstract".into()),
    )));
    assert_eq!(app.workspace.project.wbs, before);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute_names(), ["Description", "Abstract"]);
    assert_eq!(
        wbs.definitions()
            .as_slice()
            .iter()
            .map(|d| d.id)
            .collect::<Vec<_>>(),
        ids
    );
    assert_eq!(wbs.attribute(&root, "Description"), Some("Updated title"));
    assert_eq!(wbs.attribute(&root, "Abstract"), Some("Updated details"));
    assert_eq!(wbs.root().content.attributes()[&ids[0]], "Updated title");
    assert_eq!(app.workspace.table.column_widths, [320.0, 170.0, 260.0]);
    let model = wbs_table::TableModel::new(wbs, &app.workspace.table.column_widths, None, None);
    assert_eq!(
        model
            .columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>(),
        ["Hierarchy Code", "Description", "Abstract"]
    );

    let saved = app.workspace.project.wbs.clone();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Discard".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert_eq!(app.workspace.project.wbs, saved);
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].name,
        "Description"
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Abstract"),
        Some("Project description")
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Description"),
        Some("Updated title")
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&root, "Description"),
        Some("Project")
    );
}

#[test]
fn workbook_import_matches_current_names_after_rename() {
    let mut app = attribute_app();
    let renamed_id = app.workspace.project.definitions.as_slice()[0].id;
    let unchanged_id = app.workspace.project.definitions.as_slice()[1].id;
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Title".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    app.workspace.apply_import_result(Ok(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec()));
    assert_eq!(app.workspace.import.status, ImportStatus::Imported);
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute_names(), ["Title", "Description", "Abstract"]);
    assert_eq!(wbs.definitions().as_slice()[0].id, renamed_id);
    assert_eq!(wbs.definitions().as_slice()[1].id, unchanged_id);
    assert_ne!(wbs.definitions().as_slice()[2].id, renamed_id);
    let root = &wbs.root().content.hierarchy_code;
    assert_eq!(wbs.attribute(root, "Title"), Some(""));
    assert_eq!(
        wbs.attribute(root, "Description"),
        Some("Project description")
    );
    assert_eq!(wbs.attribute(root, "Abstract"), Some("Project"));
}

#[test]
fn package_edit_undo_survives_a_definition_rename() {
    let mut app = attribute_app();
    let code = app
        .workspace
        .project
        .wbs
        .as_ref()
        .unwrap()
        .root()
        .content
        .hierarchy_code
        .clone();
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id(&app, &code)),
    )));
    for (index, value) in [(0, "New title"), (1, "New details")] {
        let _ = app.update(Message::View(ViewEvent::ValueEditor(
            ValueEvent::PackageInput {
                attribute_id: attribute_id_at(&app, index),
                value: value.into(),
            },
        )));
    }
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Title".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let _ = app.update(Message::Undo);
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&code, "Title"), Some("Project"));
    assert_eq!(
        wbs.attribute(&code, "Description"),
        Some("Project description")
    );
    assert!(!app.workspace.can_undo());
}

#[test]
fn definition_keyboard_shortcuts_select_insert_and_save() {
    let mut app = attribute_app();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::ArrowDown),
        keyboard::Modifiers::CTRL,
    );
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::F2),
        keyboard::Modifiers::empty(),
    );
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(1, "Owner".into()),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::F9),
        keyboard::Modifiers::empty(),
    );
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute_names(),
        ["Abstract", "Owner", "Description"]
    );
}

#[test]
fn captured_definition_shortcut_reaches_component_update() {
    let mut app = attribute_app();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let key = keyboard::Key::Character("i".into());
    let event = Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyI),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::CTRL,
        text: None,
        repeat: false,
    });
    let message =
        forward_definitions_key(event, iced::event::Status::Captured, window::Id::unique())
            .expect("captured insert shortcut is forwarded");
    let _ = app.update(message);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(2, "Owner".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute_names(),
        ["Abstract", "Description", "Owner"]
    );
}

#[test]
fn attributes_help_f1_captured_forwarding_is_definitions_modal_only() {
    // Arrange a captured F1 and confirm the subscription is modal-only.
    let mut app = attribute_app();
    let key = keyboard::Key::Named(keyboard::key::Named::F1);
    let event = Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::F1),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    });
    let window = window::Id::unique();
    assert!(!app.workspace.listens_for_definition_keys());
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    assert!(app.workspace.listens_for_definition_keys());

    // Act: captured and ignored events take mutually exclusive forwarding paths.
    assert!(forward_event(event.clone(), iced::event::Status::Captured, window).is_none());
    assert!(forward_definitions_key(event.clone(), iced::event::Status::Ignored, window).is_none());
    assert!(forward_event(event.clone(), iced::event::Status::Ignored, window).is_some());
    let message = forward_definitions_key(event, iced::event::Status::Captured, window)
        .expect("captured F1 is forwarded while Definitions is active");
    let _ = app.update(message);

    // Assert the forwarded key opens help: Escape dismisses it before cancelling.
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    assert!(app.workspace.shell.attributes_open);
    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::empty(),
    );
    assert!(!app.workspace.shell.attributes_open);
    assert!(!app.workspace.listens_for_definition_keys());
}

#[test]
fn rejected_definition_save_keeps_draft_until_cancelled() {
    let mut app = attribute_app();
    let original_wbs = app.workspace.project.wbs.clone();
    let original_definitions = app.workspace.project.definitions.clone();
    let widths = app.workspace.table.column_widths.clone();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Kind(0, AttributeType::date()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));

    assert!(app.workspace.shell.attributes_open);
    assert!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .error
            .as_deref()
            .is_some_and(|error| error.contains("converting nonempty values"))
    );
    assert_eq!(app.workspace.project.wbs, original_wbs);
    assert_eq!(app.workspace.project.definitions, original_definitions);
    assert_eq!(app.workspace.table.column_widths, widths);

    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert!(!app.workspace.shell.attributes_open);
    assert!(app.workspace.definitions_draft.is_none());
    assert_eq!(app.workspace.project.wbs, original_wbs);
    assert_eq!(app.workspace.project.definitions, original_definitions);
    assert_eq!(app.workspace.table.column_widths, widths);
}

#[test]
fn workbook_import_reconciles_preexisting_definitions_and_reuses_ids() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(0, "Description".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Insert,
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Name(1, "Owner".into()),
    )));
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Save,
    )));
    let retained_id = app.workspace.project.definitions.as_slice()[0].id;
    let missing_id = app.workspace.project.definitions.as_slice()[1].id;
    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    ))
    .to_vec();
    app.workspace.apply_import_result(Ok(bytes.clone()));
    let ids = app
        .workspace
        .project
        .definitions
        .as_slice()
        .iter()
        .map(|definition| definition.id)
        .collect::<Vec<_>>();
    assert_eq!(ids[0], retained_id);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute_names(),
        ["Description", "Owner", "Abstract"]
    );
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    let root = &wbs.root().content;
    assert_eq!(
        wbs.attribute(&root.hierarchy_code, "Description"),
        Some("Project description")
    );
    assert_eq!(
        wbs.attribute(&root.hierarchy_code, "Abstract"),
        Some("Project")
    );
    assert_eq!(root.attributes()[&retained_id], "Project description");
    assert_eq!(root.attributes()[&missing_id], "");
    assert!(std::ptr::eq(
        wbs.root().children()[0].parent().unwrap(),
        wbs.root()
    ));
    app.workspace.apply_import_result(Ok(bytes));
    assert_eq!(
        app.workspace
            .project
            .definitions
            .as_slice()
            .iter()
            .map(|definition| definition.id)
            .collect::<Vec<_>>(),
        ids
    );
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute_names(),
        ["Description", "Owner", "Abstract"]
    );
}

#[test]
fn nested_menu_messages_reach_workspace_and_respect_import_guard() {
    use crate::ui::components::stdwidget_menu_bar;

    let mut app = attribute_app();
    app.workspace.import.status = ImportStatus::Reading;
    for action in [
        Action::Toggle(MenuId::Edit),
        Action::Execute(CommandId::Attributes),
    ] {
        let event = ViewEvent::Menu(stdwidget_menu_bar::Message::Action(action));
        let _ = app.update(crate::view::route_event(event));
    }

    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(app.workspace.shell.menu.open_menu, Some(MenuId::Edit));
    assert_eq!(
        app.workspace.attribute_error.as_deref(),
        Some("Wait for the workbook import to finish.")
    );

    app.workspace.import.status = ImportStatus::Idle;
    let event = ViewEvent::Menu(stdwidget_menu_bar::Message::Action(Action::Execute(
        CommandId::Attributes,
    )));
    let _ = app.update(crate::view::route_event(event));
    assert!(app.workspace.shell.attributes_open);
    assert!(app.workspace.definitions_draft.is_some());
}

#[test]
fn menus_toggle_switch_and_restore_focus() {
    let mut state = ShellState::default();
    reduce(&mut state, Action::Toggle(MenuId::File));
    assert_eq!(state.menu.open_menu, Some(MenuId::File));
    reduce(&mut state, Action::Toggle(MenuId::Help));
    assert_eq!(state.menu.open_menu, Some(MenuId::Help));
    reduce(&mut state, Action::Toggle(MenuId::Help));
    assert_eq!(state.menu.open_menu, None);
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::Help))
    );
}

#[test]
fn arrow_navigation_wraps_labels_and_commands() {
    let mut state = ShellState::default();
    reduce(&mut state, Action::FocusEntered(false));
    reduce(&mut state, Action::MoveMenu(true));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::Help))
    );
    reduce(&mut state, Action::Toggle(MenuId::File));
    reduce(&mut state, Action::MoveCommand(true));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Command(CommandId::Close))
    );
    reduce(&mut state, Action::MoveCommand(false));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Command(CommandId::New))
    );
}

#[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
#[test]
fn view_menu_supports_keyboard_navigation() {
    let mut state = ShellState::default();
    reduce(&mut state, Action::Toggle(MenuId::Edit));
    reduce(&mut state, Action::MoveMenu(false));
    assert_eq!(state.menu.open_menu, Some(MenuId::View));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Command(CommandId::ToggleTree))
    );
    reduce(&mut state, Action::MoveCommand(false));
    reduce(&mut state, Action::MoveMenu(false));
    assert_eq!(state.menu.open_menu, Some(MenuId::Help));
    reduce(&mut state, Action::Toggle(MenuId::View));
    reduce(&mut state, Action::MoveCommand(true));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Command(CommandId::ToggleTree))
    );
}

#[test]
fn view_switching_preserves_data_and_supports_keyboard_activation() {
    let mut app = attribute_app();
    let before = app.workspace.project.wbs.clone();
    assert_eq!(app.workspace.shell.view_mode, ViewMode::Grid);
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::ToggleTree,
    ))));
    assert_eq!(app.workspace.shell.view_mode, ViewMode::Grid);
    for expected in [ViewMode::Tree, ViewMode::Grid] {
        let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
            MenuId::View,
        ))));
        app.workspace.shell.menu.focused_target = Some(FocusTarget::Command(CommandId::ToggleTree));
        let _ = app.update(Message::View(ViewEvent::Action(Action::Activate)));
        assert_eq!(app.workspace.shell.view_mode, expected);
        assert_eq!(app.workspace.shell.menu.open_menu, None);
        assert_eq!(app.workspace.project.wbs, before);
    }
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::ToggleTree,
    ))));
    assert_eq!(app.workspace.shell.view_mode, ViewMode::Grid);
}

#[test]
fn disabled_and_out_of_context_commands_do_not_change_state() {
    for menu in MenuId::ALL {
        for &command in menu.commands() {
            if command.enabled() {
                continue;
            }
            let mut state = ShellState::default();
            reduce(&mut state, Action::Toggle(menu));
            let before = state;
            reduce(&mut state, Action::Execute(command));
            assert_eq!(state, before);
        }
    }
    let mut state = ShellState::default();
    reduce(&mut state, Action::Execute(CommandId::About));
    assert!(!state.about_open);
}

#[test]
fn about_is_modal_and_restores_help_focus_on_both_close_paths() {
    for close in [Action::Escape, Action::CloseAbout] {
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(MenuId::Help));
        reduce(&mut state, Action::Activate);
        assert!(state.about_open);
        assert_eq!(state.menu.open_menu, None);
        let before = state;
        for action in [
            Action::Toggle(MenuId::File),
            Action::Outside,
            Action::Tab(false),
        ] {
            reduce(&mut state, action);
            assert_eq!(state, before);
        }
        reduce(&mut state, close);
        assert!(!state.about_open);
        assert_eq!(
            state.menu.focused_target,
            Some(FocusTarget::Menu(MenuId::Help))
        );
    }
}

#[test]
fn attributes_dialog_opens_with_or_without_a_workbook_and_is_modal() {
    for mut app in [
        App::new(|| {}, |_| {}, project::ProjectState::default()),
        attribute_app(),
    ] {
        let before = app.workspace.project.wbs.clone();
        let widths = app.workspace.table.column_widths.clone();
        let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
            CommandId::Attributes,
        ))));
        assert!(!app.workspace.shell.attributes_open);

        let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
            MenuId::Edit,
        ))));
        let _ = app.update(Message::View(ViewEvent::Action(Action::MoveCommand(true))));
        let _ = app.update(Message::View(ViewEvent::Action(Action::Activate)));
        assert!(app.workspace.shell.attributes_open);
        assert_eq!(app.workspace.shell.menu.open_menu, None);
        assert_eq!(
            app.workspace.shell.menu.focused_target,
            Some(FocusTarget::AttributesClose)
        );
        assert!(!tab_exits(app.workspace.shell, false));
        assert!(!tab_exits(app.workspace.shell, true));

        let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
            MenuId::View,
        ))));
        let _ = app.update(Message::View(ViewEvent::Action(Action::Tab(false))));
        let _ = app.update(Message::Undo);
        assert!(app.workspace.shell.attributes_open);
        assert_eq!(app.workspace.shell.menu.open_menu, None);
        assert_eq!(app.workspace.project.wbs, before);
        assert_eq!(app.workspace.table.column_widths, widths);

        let _ = app.update(Message::View(ViewEvent::Action(Action::CloseAttributes)));
        assert!(!app.workspace.shell.attributes_open);
        assert_eq!(
            app.workspace.shell.menu.focused_target,
            Some(FocusTarget::Menu(MenuId::Edit))
        );
        assert_eq!(app.workspace.project.wbs, before);
    }
}

#[test]
fn attributes_dialog_commits_inline_edit_and_escape_closes_it() {
    let mut app = attribute_app();
    let code = HierarchyCode::parse("1.2").unwrap();
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id: package_id(&app, &code),
        attribute_id: attribute_id(&app, "Abstract"),
    })));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::AttributeInput("Updated".to_owned()),
    )));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Toggle(
        MenuId::Edit,
    ))));
    let _ = app.update(Message::View(ViewEvent::Action(Action::Execute(
        CommandId::Attributes,
    ))));
    assert!(app.workspace.shell.attributes_open);
    assert!(app.workspace.value_editor.draft.is_none());
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Updated")
    );
    assert!(app.workspace.can_undo());
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Updated")
    );

    let _ = app.handle_key(
        keyboard::Key::Named(keyboard::key::Named::Escape),
        keyboard::Modifiers::default(),
    );
    assert!(!app.workspace.shell.attributes_open);
    assert_eq!(
        app.workspace.shell.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::Edit))
    );
    let _ = app.update(Message::Undo);
    assert_eq!(
        app.workspace
            .project
            .wbs
            .as_ref()
            .unwrap()
            .attribute(&code, "Abstract"),
        Some("Project")
    );
}

#[test]
fn escape_and_outside_close_menu_without_leaving_command_focus() {
    for action in [Action::Escape, Action::Outside] {
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(MenuId::Edit));
        reduce(&mut state, action);
        assert_eq!(state.menu.open_menu, None);
        assert_eq!(
            state.menu.focused_target,
            Some(FocusTarget::Menu(MenuId::Edit))
        );
    }
}

#[test]
fn tab_dismisses_dropdown_and_leaves_shell_at_boundaries() {
    let mut state = ShellState::default();
    reduce(&mut state, Action::Toggle(MenuId::File));
    reduce(&mut state, Action::Tab(false));
    assert_eq!(state.menu.open_menu, None);
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::Edit))
    );
    reduce(&mut state, Action::FocusEntered(true));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::Help))
    );
    reduce(&mut state, Action::Tab(false));
    assert_eq!(state.menu.focused_target, None);
    reduce(&mut state, Action::FocusEntered(false));
    reduce(&mut state, Action::Tab(true));
    assert_eq!(state.menu.focused_target, None);
}

#[cfg(target_os = "windows")]
#[test]
fn window_controls_are_keyboard_accessible_in_both_directions() {
    let mut state = ShellState {
        expanded: true,
        ..ShellState::default()
    };
    reduce(&mut state, Action::Toggle(MenuId::Help));
    reduce(&mut state, Action::Tab(false));
    assert_eq!(state.menu.open_menu, None);
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Window(WindowControl::Minimize))
    );
    reduce(&mut state, Action::Tab(false));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Window(WindowControl::Maximize))
    );
    reduce(&mut state, Action::Tab(false));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Window(WindowControl::Close))
    );
    reduce(&mut state, Action::Tab(true));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Window(WindowControl::Maximize))
    );
    reduce(&mut state, Action::Tab(true));
    reduce(&mut state, Action::Tab(true));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::Help))
    );
}

#[test]
fn browser_tab_is_released_only_at_nonmodal_boundaries() {
    for menu in MenuId::ALL {
        let mut state = ShellState::default();
        reduce(&mut state, Action::Toggle(menu));
        assert_eq!(tab_exits(state, true), menu == MenuId::File);
        assert_eq!(tab_exits(state, false), menu == MenuId::Help);
    }
    let mut state = ShellState::default();
    reduce(&mut state, Action::Toggle(MenuId::Help));
    reduce(&mut state, Action::Activate);
    assert!(!tab_exits(state, true));
    assert!(!tab_exits(state, false));
}

#[test]
fn losing_focus_closes_dropdown_and_regaining_focus_uses_entry_direction() {
    let mut state = ShellState::default();
    reduce(&mut state, Action::Toggle(MenuId::File));
    reduce(&mut state, Action::FocusLeft);
    assert_eq!(state, ShellState::default());
    reduce(&mut state, Action::FocusEntered(true));
    assert_eq!(
        state.menu.focused_target,
        Some(FocusTarget::Menu(MenuId::Help))
    );
}
