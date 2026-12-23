//! Application-level Date definition and editing integration tests.

use super::*;
use crate::model::AttributeType;

#[test]
fn date_settings_save_and_reject_invalid_existing_values_through_application() {
    use crate::model::{AttributeType, DatePresentation};
    use crate::ui::components::stdwidget_date_settings as date_settings;

    let code = HierarchyCode::parse("1.2").unwrap();
    let mut app = attribute_app();
    let mut definitions = app.workspace.project.definitions.clone();
    let index = definitions.as_slice().len();
    definitions.insert_text(index, "Due").unwrap();
    definitions.set_date_settings(index).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    app.workspace
        .project
        .wbs
        .as_mut()
        .unwrap()
        .set_attribute(&code, "Due", "2024-02-29".into())
        .unwrap();

    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::OpenTypeSettings(index),
        definitions_editor::Event::DateSettings(date_settings::Event::Minimum("2024-02-29".into())),
        definitions_editor::Event::DateSettings(date_settings::Event::Maximum("2024-12-31".into())),
        definitions_editor::Event::DateSettings(date_settings::Event::Default("2024-02-29".into())),
        definitions_editor::Event::DateSettings(date_settings::Event::Dialog(DialogAction::Save)),
        definitions_editor::Event::Save,
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    let definition = &app.workspace.project.definitions.as_slice()[index];
    assert_eq!(
        definition.kind,
        AttributeType::Date {
            presentation: DatePresentation::Medium,
            min: Some("2024-02-29".into()),
            max: Some("2024-12-31".into()),
        }
    );
    assert_eq!(definition.default_value, "2024-02-29");
    let original_definitions = app.workspace.project.definitions.clone();
    let original_wbs = app.workspace.project.wbs.clone();

    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::OpenTypeSettings(index),
        definitions_editor::Event::DateSettings(date_settings::Event::Minimum("2024-03-01".into())),
        definitions_editor::Event::DateSettings(date_settings::Event::Default("2024-03-01".into())),
        definitions_editor::Event::DateSettings(date_settings::Event::Dialog(DialogAction::Save)),
        definitions_editor::Event::Save,
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    assert!(app.workspace.shell.attributes_open);
    let error = app
        .workspace
        .definitions_draft
        .as_ref()
        .unwrap()
        .error
        .as_ref()
        .unwrap();
    assert!(error.contains("1.2"), "{error}");
    assert_eq!(app.workspace.project.definitions, original_definitions);
    assert_eq!(app.workspace.project.wbs, original_wbs);
    let _ = app.update(Message::View(ViewEvent::Definition(
        definitions_editor::Event::Cancel,
    )));
    assert_eq!(app.workspace.project.definitions, original_definitions);
    assert_eq!(app.workspace.project.wbs, original_wbs);
}

#[test]
fn date_partial_presentation_preserves_iso_during_package_edits() {
    use crate::model::{AttributeType, DateFormat, DatePresentation};
    use crate::ui::components::stdwidget_date_settings as date_settings;

    let code = HierarchyCode::parse("1.2").unwrap();
    let mut app = attribute_app();
    let mut definitions = app.workspace.project.definitions.clone();
    let index = definitions.as_slice().len();
    definitions.insert_text(index, "Due").unwrap();
    definitions.set_date_settings(index).unwrap();
    app.workspace.apply_definitions(definitions, &[]).unwrap();
    app.workspace
        .project
        .wbs
        .as_mut()
        .unwrap()
        .set_attribute(&code, "Due", "2024-02-29".into())
        .unwrap();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::OpenTypeSettings(index),
        definitions_editor::Event::DateSettings(date_settings::Event::Format(DateFormat::Custom)),
        definitions_editor::Event::DateSettings(date_settings::Event::Pattern("yy".into())),
        definitions_editor::Event::DateSettings(date_settings::Event::Dialog(DialogAction::Save)),
        definitions_editor::Event::Save,
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    let definition = &app.workspace.project.definitions.as_slice()[index];
    assert_eq!(
        definition.kind,
        AttributeType::Date {
            presentation: DatePresentation::Custom("yy".into()),
            min: None,
            max: None,
        }
    );
    assert_eq!(
        crate::ui::number_locale::display(&definition.kind, "2024-02-29").unwrap(),
        "24"
    );
    let package_id = package_id(&app, &code);
    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: attribute_id(&app, "Abstract"),
            value: "Updated".into(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&code, "Due"), Some("2024-02-29"));
    assert_eq!(wbs.attribute(&code, "Abstract"), Some("Updated"));
}

#[test]
fn date_definition_can_be_created_without_a_work_breakdown() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::Name(0, "Due".into()),
        definitions_editor::Event::Kind(0, AttributeType::date()),
        definitions_editor::Event::Save,
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    assert!(!app.workspace.shell.attributes_open);
    assert!(app.workspace.project.wbs.is_none());
    let definition = &app.workspace.project.definitions.as_slice()[0];
    assert_eq!(definition.name, "Due");
    assert!(matches!(
        definition.kind,
        crate::model::AttributeType::Date { .. }
    ));
    assert!(definition.default_value.is_empty());
}

#[test]
fn date_definition_and_guarded_editing_route_through_application() {
    use crate::ui::components::stdwidget_date_settings as date_settings;

    let mut app = attribute_app();
    let index = app.workspace.project.definitions.as_slice().len();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    for event in [
        definitions_editor::Event::Insert,
        definitions_editor::Event::Name(index, "Due".into()),
        definitions_editor::Event::Kind(index, AttributeType::date()),
        definitions_editor::Event::OpenTypeSettings(index),
        definitions_editor::Event::DateSettings(date_settings::Event::Dialog(DialogAction::Save)),
        definitions_editor::Event::Save,
    ] {
        let _ = app.update(Message::View(ViewEvent::Definition(event)));
    }
    assert!(!app.workspace.shell.attributes_open);
    let date_id = attribute_id(&app, "Due");
    let code = HierarchyCode::parse("1.2").unwrap();
    let package_id = package_id(&app, &code);
    let _ = app.update(Message::View(ViewEvent::Table(TableEvent::EditAttribute {
        package_id,
        attribute_id: date_id,
    })));
    assert!(app.workspace.value_editor.draft.is_none());
    assert!(
        app.workspace
            .attribute_error
            .as_ref()
            .unwrap()
            .contains("not yet supported")
    );

    let _ = app.update(Message::View(ViewEvent::Tree(
        org_chart::Event::EditPackage(package_id),
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: date_id,
            value: "2024-01-01".into(),
        },
    )));
    assert!(
        app.workspace
            .attribute_error
            .as_ref()
            .unwrap()
            .contains("not yet supported")
    );
    let _ = app.update(Message::View(ViewEvent::ValueEditor(
        ValueEvent::PackageInput {
            attribute_id: attribute_id(&app, "Abstract"),
            value: "Still editable".into(),
        },
    )));
    let _ = app.update(Message::View(ViewEvent::ValueEditor(ValueEvent::Save)));
    let wbs = app.workspace.project.wbs.as_ref().unwrap();
    assert_eq!(wbs.attribute(&code, "Due"), Some(""));
    assert_eq!(wbs.attribute(&code, "Abstract"), Some("Still editable"));
}
