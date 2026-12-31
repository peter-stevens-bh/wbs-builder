//! Behavioral regressions for the D021 help trigger and Definitions focus tasks.

use super::*;
use crate::ui::components::stdwidget_attribute_editor::DefinitionsEditor;
use crate::ui::components::stdwidget_attribute_editor::{self as definitions, Event as Definition};
use crate::ui::components::stdwidget_choice_settings as choice_settings;
use crate::ui::components::stdwidget_currency_settings as currency_settings;
use crate::ui::components::stdwidget_date_settings as date_settings;
use crate::ui::components::stdwidget_dialog::{self as dialog, DialogHelp, HelpContent, HelpEvent};
use crate::ui::components::stdwidget_integer_settings as integer_settings;
use crate::ui::components::stdwidget_text_settings as text_settings;
use iced::advanced::{
    clipboard,
    widget::{Operation, operation},
};
use iced::futures::StreamExt;
use iced::keyboard::key::{Code, Named, Physical};
use iced::widget::{column, text_input};
use iced::{Element, Size, Theme};
use iced_runtime::user_interface::{Cache, UserInterface};

type Ui = UserInterface<'static, Definition, Theme, ()>;

fn definition_message(event: Definition) -> Message {
    Message::View(ViewEvent::Definition(event))
}

// Keep only the body controls needed to observe the real shared header and
// application focus tasks. The optional Name observer uses the saved field ID.
fn panel(
    open: bool,
    name: &str,
    blur: Option<Definition>,
) -> Element<'static, Definition, Theme, ()> {
    let input: Element<'static, Definition, Theme, ()> = text_input("Attribute name", name)
        .id(definitions::definition_input_id(0))
        .on_input(|name| Definition::Name(0, name))
        .into();
    let input = match blur {
        Some(event) => dialog::observe_blur(input, event),
        None => input,
    };
    dialog::panel_with_help(
        definitions::State::SCOPE,
        480.0,
        520.0,
        "Attributes",
        column![input],
        dialog::save_cancel(Definition::Save, Definition::Cancel),
        Some(DialogHelp::new(
            HelpContent::new("Help: Attributes", vec!["Enter a Name.".into()]),
            open,
            Definition::Help,
        )),
    )
}

fn mount(content: Element<'static, Definition, Theme, ()>, cache: Cache) -> Ui {
    UserInterface::build(content, Size::new(1000.0, 1000.0), cache, &mut ())
}

// Execute chained operations and delegate emitted messages, including mapped
// NameBlur messages. Task unit counts alone would not prove this routing.
fn run(task: iced::Task<Message>, app: &mut App, ui: &mut Ui) -> Vec<Message> {
    let Some(mut stream) = iced_runtime::task::into_stream(task) else {
        return Vec::new();
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let mut emitted = Vec::new();
    while let Some(action) = runtime.block_on(stream.next()) {
        match action {
            iced_runtime::Action::Widget(mut op) => loop {
                ui.operate(&(), op.as_mut());
                match op.finish() {
                    operation::Outcome::Chain(next) => op = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            },
            iced_runtime::Action::Output(message) => {
                emitted.extend(run(app.update(message.clone()), app, ui));
                emitted.push(message);
            }
            other => panic!("unexpected focus-task action: {other:?}"),
        }
    }
    emitted
}

fn count(ui: &mut Ui) -> operation::focusable::Count {
    let mut op = operation::scope(
        iced::widget::Id::new(definitions::State::SCOPE),
        operation::focusable::count(),
    );
    ui.operate(&(), &mut operation::black_box(&mut op));
    let operation::Outcome::Some(count) = op.finish() else {
        panic!("Definitions focus count not returned");
    };
    count
}

fn assert_name_focused(ui: &mut Ui) {
    let mut op = operation::focusable::find_focused();
    ui.operate(&(), &mut operation::black_box(&mut op));
    assert!(
        matches!(
            op.finish(),
            operation::Outcome::Some(id)
                if id == iced::widget::Id::from(definitions::definition_input_id(0))
        ),
        "initial/current focus must be Name, not the help trigger"
    );
}

fn move_focus(app: &mut App, ui: &mut Ui, reverse: bool) -> Vec<Message> {
    let task = app.update(definition_message(Definition::MoveFocus(reverse)));
    run(task, app, ui)
}

fn press(ui: &mut Ui, named: Named, code: Code) -> (Vec<Definition>, iced::event::Status) {
    let key = keyboard::Key::Named(named);
    let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Code(code),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    });
    let mut messages = Vec::new();
    let (_, statuses) = ui.update(
        &[event],
        mouse::Cursor::Unavailable,
        &mut (),
        &mut clipboard::Null,
        &mut messages,
    );
    (messages, statuses[0])
}

fn open(existing: bool) -> (App, Ui) {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    if existing {
        app.workspace
            .project
            .definitions
            .insert_text(0, "First")
            .unwrap();
    }
    let task = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let blur =
        existing.then(|| Definition::NameBlur(app.workspace.project.definitions.as_slice()[0].id));
    let mut ui = mount(
        panel(false, if existing { "First" } else { "" }, blur),
        Cache::new(),
    );
    assert!(run(task, &mut app, &mut ui).is_empty());
    (app, ui)
}

#[test]
fn attributes_help_focus_empty_draft_opens_on_name() {
    // The empty-draft explicit Name task must not land on the new header stop.
    let (app, mut ui) = open(false);
    assert_name_focused(&mut ui);
    assert!(app.workspace.project.definitions.as_slice().is_empty());
    assert_eq!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .name_error(0),
        None
    );
}

#[test]
fn attributes_help_focus_existing_draft_opens_on_first_body_control() {
    // With no selected row, Name is the first enabled body control.
    let (app, mut ui) = open(true);
    assert_name_focused(&mut ui);
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].name,
        "First"
    );
}

#[test]
fn attributes_help_focus_move_reaches_trigger_and_space_toggles_once_with_name_blur() {
    // Arrange an existing Name made invalid without touching the saved model.
    let (mut app, ui) = open(true);
    let id = app.workspace.project.definitions.as_slice()[0].id;
    let _ = app.update(definition_message(Definition::Name(0, String::new())));
    let mut ui = mount(
        panel(false, "", Some(Definition::NameBlur(id))),
        ui.into_cache(),
    );
    assert_name_focused(&mut ui);
    assert_eq!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .name_error(0),
        None
    );

    // Shift+Tab-style traversal leaves Name for the preceding header trigger.
    let emitted = move_focus(&mut app, &mut ui, true);
    assert_eq!(emitted.len(), 1);
    assert!(
        matches!(&emitted[0], Message::Workspace(workspace::Message::Definition(
        Definition::NameBlur(blurred)
    )) if *blurred == id)
    );
    assert_eq!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .name_error(0),
        Some("Attribute name cannot be empty.")
    );

    // A single key press must produce one Toggle, never Cancel or duplicate help.
    let (messages, status) = press(&mut ui, Named::Space, Code::Space);
    assert_eq!(status, iced::event::Status::Captured);
    assert!(
        matches!(messages.as_slice(), [Definition::Help(HelpEvent::Toggle)]),
        "Space on the traversed ? must emit exactly one Toggle; got {messages:?}"
    );
    for message in messages {
        let task = app.update(definition_message(message));
        assert!(run(task, &mut app, &mut ui).is_empty());
    }
    let task = app.handle_key(
        keyboard::Key::Named(Named::Escape),
        keyboard::Modifiers::empty(),
    );
    run(task, &mut app, &mut ui);
    assert!(
        app.workspace.shell.attributes_open,
        "Escape dismisses the opened help, not Definitions"
    );
    assert_eq!(
        app.workspace.project.definitions.as_slice()[0].name,
        "First"
    );
}

#[test]
fn attributes_help_focus_enter_on_trigger_navigates_without_toggling() {
    let (mut app, mut ui) = open(false);
    move_focus(&mut app, &mut ui, true);
    assert_eq!(count(&mut ui).focused, Some(0), "? precedes the Name field");

    // The widget must leave Enter uncaptured for the dialog's navigation route.
    let (messages, status) = press(&mut ui, Named::Enter, Code::Enter);
    assert!(
        messages.is_empty(),
        "Enter must not toggle help: {messages:?}"
    );
    assert_eq!(status, iced::event::Status::Ignored);
    let task = app.handle_key(
        keyboard::Key::Named(Named::Enter),
        keyboard::Modifiers::empty(),
    );
    run(task, &mut app, &mut ui);
    assert_name_focused(&mut ui);
    let task = app.handle_key(
        keyboard::Key::Named(Named::Escape),
        keyboard::Modifiers::empty(),
    );
    run(task, &mut app, &mut ui);
    assert!(
        !app.workspace.shell.attributes_open,
        "Enter must leave help closed"
    );
}

#[test]
fn attributes_help_focus_opening_preserves_focus_stops_and_dialog_cycle() {
    let (mut app, mut ui) = open(false);
    let before = count(&mut ui);

    // F1 opens the real application help state; rebuilding must preserve focus.
    let task = app.handle_key(
        keyboard::Key::Named(Named::F1),
        keyboard::Modifiers::empty(),
    );
    assert!(run(task, &mut app, &mut ui).is_empty());
    ui = mount(panel(true, "", None), ui.into_cache());
    assert_name_focused(&mut ui);
    let after = count(&mut ui);
    assert_eq!(after.total, before.total, "the popover adds no focus stops");
    assert_eq!(after.focused, before.focused, "help must not steal focus");

    // One full forward cycle stays in Definitions and returns to Name.
    for _ in 0..before.total {
        move_focus(&mut app, &mut ui, false);
        assert_eq!(count(&mut ui).total, before.total);
        assert!(app.workspace.shell.attributes_open);
    }
    assert_name_focused(&mut ui);
    let task = app.handle_key(
        keyboard::Key::Named(Named::Escape),
        keyboard::Modifiers::empty(),
    );
    run(task, &mut app, &mut ui);
    assert!(
        app.workspace.shell.attributes_open,
        "help remained open throughout navigation"
    );
}

// Use the actual Text field and shared panel with the headless renderer.
fn text_panel(open: bool) -> Element<'static, Definition, Theme, ()> {
    let field = dialog::text_field(
        "Minimum",
        "",
        "bad",
        text_settings::MINIMUM_INPUT_ID,
        |value| Definition::TextSettings(text_settings::Event::Minimum(value)),
        Definition::TextSettings(text_settings::Event::Blur(text_settings::Field::Minimum)),
        None,
    );
    dialog::panel_with_help(
        "text-settings-dialog",
        480.0,
        520.0,
        "Text settings",
        column![field],
        dialog::save_cancel(Definition::Save, Definition::Cancel),
        Some(DialogHelp::new(
            HelpContent::new("Help: Text Settings", vec!["Guidance".into()]),
            open,
            |event| Definition::TextSettings(text_settings::Event::Help(event)),
        )),
    )
}

fn text_settings_open(help: bool) -> (App, Ui) {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let task = app.update(definition_message(Definition::OpenTypeSettings(0)));
    let _ = app.update(definition_message(Definition::TextSettings(
        text_settings::Event::Minimum("bad".into()),
    )));
    if help {
        let _ = app.handle_key(
            keyboard::Key::Named(Named::F1),
            keyboard::Modifiers::empty(),
        );
    }
    let mut ui = mount(text_panel(help), Cache::new());
    assert!(run(task, &mut app, &mut ui).is_empty());
    let mut op = operation::focusable::find_focused();
    ui.operate(&(), &mut operation::black_box(&mut op));
    assert!(matches!(
        op.finish(),
        operation::Outcome::Some(id) if id == iced::widget::Id::new(text_settings::MINIMUM_INPUT_ID)
    ));
    (app, ui)
}

fn escape_event() -> iced::Event {
    let key = keyboard::Key::Named(Named::Escape);
    iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Code(Code::Escape),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    })
}

#[test]
fn text_help_escape_captures_before_focused_input_blurs() {
    // An untouched invalid Text draft must not be validated when help closes.
    let (_app, mut ui) = text_settings_open(true);
    let (messages, status) = press(&mut ui, Named::Escape, Code::Escape);
    assert_eq!(status, iced::event::Status::Captured);
    assert!(
        messages.is_empty(),
        "unexpected local messages: {messages:?}"
    );
    let mut op = operation::focusable::find_focused();
    ui.operate(&(), &mut operation::black_box(&mut op));
    assert!(matches!(
        op.finish(),
        operation::Outcome::Some(id) if id == iced::widget::Id::new(text_settings::MINIMUM_INPUT_ID)
    ));
}

#[test]
fn attributes_help_escape_does_not_blur_or_validate_name() {
    // The same overlay protects an invalid, focused Definitions Name.
    let (mut app, ui) = open(true);
    let id = app.workspace.project.definitions.as_slice()[0].id;
    let _ = app.update(definition_message(Definition::Name(0, String::new())));
    let _ = app.handle_key(
        keyboard::Key::Named(Named::F1),
        keyboard::Modifiers::empty(),
    );
    let mut ui = mount(
        panel(true, "", Some(Definition::NameBlur(id))),
        ui.into_cache(),
    );
    assert_name_focused(&mut ui);

    let (messages, status) = press(&mut ui, Named::Escape, Code::Escape);
    for message in &messages {
        let _ = app.update(definition_message(message.clone()));
    }
    assert_eq!(status, iced::event::Status::Captured);
    assert!(
        messages.is_empty(),
        "unexpected local messages: {messages:?}"
    );
    assert_eq!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .name_error(0),
        None
    );
    assert_name_focused(&mut ui);
}

#[test]
fn text_help_closed_escape_still_blurs_and_cancels_child() {
    // With no help, the input retains its existing Escape and blur behavior.
    let (mut app, mut ui) = text_settings_open(false);
    let (messages, status) = press(&mut ui, Named::Escape, Code::Escape);
    assert_eq!(status, iced::event::Status::Captured);
    assert!(matches!(
        messages.as_slice(),
        [Definition::TextSettings(text_settings::Event::Blur(
            text_settings::Field::Minimum
        ))]
    ));
    let message = forward_editor_escape(escape_event(), status, window::Id::unique()).unwrap();
    let task = app.update(message);
    assert!(task.units() > 0, "cancelling the child restores focus");
    assert!(app.workspace.shell.attributes_open);
    let draft = app.workspace.definitions_draft.as_ref().unwrap();
    assert!(matches!(
        draft.key_event(
            &keyboard::Key::Named(Named::Escape),
            keyboard::Modifiers::empty()
        ),
        Some(Definition::Cancel)
    ));
}

#[test]
fn captured_text_help_escape_reaches_active_child_once() {
    // A single forwarded captured Escape must dismiss help, not cancel the child.
    let (mut app, _ui) = text_settings_open(true);
    let draft = app.workspace.definitions_draft.as_ref().unwrap();
    assert!(matches!(
        draft.key_event(
            &keyboard::Key::Named(Named::Escape),
            keyboard::Modifiers::empty()
        ),
        Some(Definition::Settings(message))
            if matches!(message.text_event(), Some(text_settings::Event::Help(HelpEvent::Dismiss)))
    ));
    let message = forward_editor_escape(
        escape_event(),
        iced::event::Status::Captured,
        window::Id::unique(),
    )
    .expect("captured Escape must be forwarded");
    let _ = app.update(message);
    assert!(app.workspace.shell.attributes_open);
    let draft = app.workspace.definitions_draft.as_ref().unwrap();
    assert!(
        matches!(
            draft.key_event(
                &keyboard::Key::Named(Named::Escape),
                keyboard::Modifiers::empty()
            ),
            Some(Definition::Settings(message))
                if matches!(
                    message.text_event(),
                    Some(text_settings::Event::Dialog(dialog::DialogAction::Cancel))
                )
        ),
        "help must be dismissed exactly once while the child remains active"
    );
}

#[test]
fn integer_help_escape_preserves_focus_and_reaches_child_once() {
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace
        .project
        .definitions
        .insert_text(0, "Count")
        .unwrap();
    app.workspace
        .project
        .definitions
        .set_integer_settings(0, None, None, String::new())
        .unwrap();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let focus = app.update(definition_message(Definition::OpenTypeSettings(0)));
    let _ = app.update(definition_message(Definition::IntegerSettings(
        integer_settings::Event::Minimum("bad".into()),
    )));
    let _ = app.handle_key(
        keyboard::Key::Named(Named::F1),
        keyboard::Modifiers::empty(),
    );
    let field = dialog::text_field(
        "Minimum",
        "",
        "bad",
        integer_settings::MINIMUM_INPUT_ID,
        |value| Definition::IntegerSettings(integer_settings::Event::Minimum(value)),
        Definition::IntegerSettings(integer_settings::Event::Blur(
            integer_settings::Field::Minimum,
        )),
        None,
    );
    let panel = dialog::panel_with_help(
        "integer-settings-dialog",
        480.0,
        520.0,
        "Integer settings",
        column![field],
        dialog::save_cancel(Definition::Save, Definition::Cancel),
        Some(DialogHelp::new(
            HelpContent::new("Help: Integer Settings", vec!["Guidance".into()]),
            true,
            |event| Definition::IntegerSettings(integer_settings::Event::Help(event)),
        )),
    );
    let mut ui = mount(panel, Cache::new());
    assert!(run(focus, &mut app, &mut ui).is_empty());
    let mut focused = operation::focusable::find_focused();
    ui.operate(&(), &mut operation::black_box(&mut focused));
    assert!(matches!(
        focused.finish(),
        operation::Outcome::Some(id) if id == iced::widget::Id::new(integer_settings::MINIMUM_INPUT_ID)
    ));

    let (messages, status) = press(&mut ui, Named::Escape, Code::Escape);
    assert_eq!(status, iced::event::Status::Captured);
    assert!(messages.is_empty(), "unexpected blur: {messages:?}");
    let mut focused = operation::focusable::find_focused();
    ui.operate(&(), &mut operation::black_box(&mut focused));
    assert!(matches!(
        focused.finish(),
        operation::Outcome::Some(id) if id == iced::widget::Id::new(integer_settings::MINIMUM_INPUT_ID)
    ));
    let message = forward_editor_escape(escape_event(), status, window::Id::unique()).unwrap();
    let _ = app.update(message);
    let draft = app.workspace.definitions_draft.as_ref().unwrap();
    assert!(matches!(
        draft
            .key_event(
                &keyboard::Key::Named(Named::Escape),
                keyboard::Modifiers::empty()
            )
            .as_ref()
            .and_then(Definition::settings_event::<integer_settings::Event>),
        Some(integer_settings::Event::Dialog(
            dialog::DialogAction::Cancel
        ))
    ));
}

#[test]
fn currency_help_escape_preserves_focus_and_routes_to_active_child() {
    // Arrange a Currency child with an untouched invalid precision. The
    // headless panel mirrors the relevant IDs and blur event of the real view.
    let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
    app.workspace
        .project
        .definitions
        .insert_text(0, "Cost")
        .unwrap();
    app.workspace
        .project
        .definitions
        .set_currency_settings(
            0,
            iso_currency::Currency::EUR,
            crate::model::CurrencyFormat::Code,
            2,
            "2".into(),
        )
        .unwrap();
    let original = app.workspace.project.definitions.clone();
    let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
    let focus = app.update(definition_message(Definition::OpenTypeSettings(0)));
    let _ = app.update(definition_message(Definition::CurrencySettings(
        currency_settings::Event::Precision("1".into()),
    )));
    let panel = |help_open| {
        let currency = text_input("Currency", "EUR").id(currency_settings::CURRENCY_INPUT_ID);
        let precision = dialog::text_field(
            "Precision",
            "",
            "1",
            "currency-settings-precision",
            |value| Definition::CurrencySettings(currency_settings::Event::Precision(value)),
            Definition::CurrencySettings(currency_settings::Event::Blur(
                currency_settings::Field::Precision,
            )),
            None,
        );
        dialog::panel_with_help(
            "currency-settings-dialog",
            480.0,
            520.0,
            "Currency settings",
            column![currency, precision],
            dialog::save_cancel(Definition::Save, Definition::Cancel),
            Some(DialogHelp::new(
                HelpContent::new("Help: Currency Settings", vec!["Guidance".into()]),
                help_open,
                |event| Definition::CurrencySettings(currency_settings::Event::Help(event)),
            )),
        )
    };
    let mut ui = mount(panel(false), Cache::new());
    assert!(run(focus, &mut app, &mut ui).is_empty());
    let mut focused = operation::focusable::find_focused();
    ui.operate(&(), &mut operation::black_box(&mut focused));
    assert!(matches!(
        focused.finish(),
        operation::Outcome::Some(id) if id == iced::widget::Id::new(currency_settings::CURRENCY_INPUT_ID)
    ));

    // Act through root keyboard routing, moving to Precision and opening help.
    let task = app.handle_key(
        keyboard::Key::Named(Named::Enter),
        keyboard::Modifiers::empty(),
    );
    assert!(run(task, &mut app, &mut ui).is_empty());
    let mut focused = operation::focusable::find_focused();
    ui.operate(&(), &mut operation::black_box(&mut focused));
    assert!(matches!(
        focused.finish(),
        operation::Outcome::Some(id) if id == iced::widget::Id::new("currency-settings-precision")
    ));
    let task = app.handle_key(
        keyboard::Key::Named(Named::F1),
        keyboard::Modifiers::empty(),
    );
    assert!(run(task, &mut app, &mut ui).is_empty());
    assert!(matches!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .key_event(
                &keyboard::Key::Named(Named::Escape),
                keyboard::Modifiers::empty()
            )
            .as_ref()
            .and_then(Definition::settings_event::<currency_settings::Event>),
        Some(currency_settings::Event::Help(HelpEvent::Dismiss))
    ));
    ui = mount(panel(true), ui.into_cache());

    // Assert that the captured Escape neither blurs Precision nor cancels the
    // child, and that forwarding it dismisses help exactly once.
    let (messages, status) = press(&mut ui, Named::Escape, Code::Escape);
    assert_eq!(status, iced::event::Status::Captured);
    assert!(messages.is_empty(), "unexpected blur: {messages:?}");
    let mut focused = operation::focusable::find_focused();
    ui.operate(&(), &mut operation::black_box(&mut focused));
    assert!(matches!(
        focused.finish(),
        operation::Outcome::Some(id) if id == iced::widget::Id::new("currency-settings-precision")
    ));
    let message = forward_editor_escape(escape_event(), status, window::Id::unique()).unwrap();
    let _ = app.update(message);
    assert!(app.workspace.shell.attributes_open);
    assert!(matches!(
        app.workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .key_event(
                &keyboard::Key::Named(Named::Escape),
                keyboard::Modifiers::empty()
            )
            .as_ref()
            .and_then(Definition::settings_event::<currency_settings::Event>),
        Some(currency_settings::Event::Dialog(
            dialog::DialogAction::Cancel
        ))
    ));

    // A second Escape cancels the child and restores the parent Name focus.
    ui = mount(panel(false), ui.into_cache());
    let (messages, status) = press(&mut ui, Named::Escape, Code::Escape);
    assert_eq!(status, iced::event::Status::Captured);
    assert!(matches!(
        messages.as_slice(),
        [Definition::CurrencySettings(
            currency_settings::Event::Blur(currency_settings::Field::Precision)
        )]
    ));
    for event in messages {
        let _ = app.update(definition_message(event));
    }
    let message = forward_editor_escape(escape_event(), status, window::Id::unique()).unwrap();
    let task = app.update(message);
    let mut parent = mount(self::panel(false, "Cost", None), ui.into_cache());
    assert!(run(task, &mut app, &mut parent).is_empty());
    assert_name_focused(&mut parent);
    assert!(app.workspace.shell.attributes_open);
    assert!(matches!(
        app.workspace.definitions_draft.as_ref().unwrap().key_event(
            &keyboard::Key::Named(Named::Escape),
            keyboard::Modifiers::empty()
        ),
        Some(Definition::Cancel)
    ));
    assert_eq!(app.workspace.project.definitions, original);
}

#[test]
fn choice_and_date_real_view_help_routes_through_active_adapter_and_root() {
    for (is_date, scope) in [
        (false, "choice-settings-dialog"),
        (true, "date-settings-dialog"),
    ] {
        // Arrange an unsaved parent edit and already-open parent help.
        let mut app = App::new(|| {}, |_| {}, project::ProjectState::default());
        app.workspace
            .project
            .definitions
            .insert_text(0, "Original")
            .unwrap();
        if is_date {
            app.workspace
                .project
                .definitions
                .set_date_settings(0)
                .unwrap();
        } else {
            app.workspace
                .project
                .definitions
                .set_choice_settings(0, vec!["Open".into(), "Done".into()], "Open".into())
                .unwrap();
        }
        let original = app.workspace.project.definitions.clone();
        let _ = app.update(Message::View(ViewEvent::OpenAddAttribute));
        let _ = app.update(definition_message(Definition::Name(0, "Draft".into())));
        let _ = app.update(definition_message(Definition::Help(HelpEvent::Open)));
        let _ = app.update(definition_message(Definition::OpenTypeSettings(0)));

        // Mount the real parent view, including its active child adapter.
        let view = definitions::AttributeEditorView::new(
            app.workspace.definitions_draft.as_ref().unwrap(),
        )
        .view();
        let mut renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
            iced::Font::default(),
            iced::Pixels(16.0),
        ));
        let mut ui =
            UserInterface::build(view, Size::new(1000.0, 1000.0), Cache::new(), &mut renderer);
        let id = dialog::help_trigger_id(scope);
        let mut focus = operation::focusable::focus::<()>(id.clone());
        ui.operate(&renderer, &mut focus);
        let mut focused = operation::focusable::find_focused();
        ui.operate(&renderer, &mut operation::black_box(&mut focused));
        assert!(matches!(focused.finish(), operation::Outcome::Some(actual) if actual == id));

        // Space on the actual child help trigger must emit its typed envelope.
        let key = keyboard::Key::Named(Named::Space);
        let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Code(Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let (_, statuses) = ui.update(
            &[event],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert_eq!(statuses[0], iced::event::Status::Captured);
        let [message] = messages.as_slice() else {
            panic!("expected one child event, got {messages:?}")
        };
        assert!(matches!(message, Definition::Settings(_)));
        if is_date {
            assert!(matches!(
                message.settings_event::<date_settings::Event>(),
                Some(date_settings::Event::Help(HelpEvent::Toggle))
            ));
            assert!(message.settings_event::<choice_settings::Event>().is_none());
        } else {
            assert!(matches!(
                message.settings_event::<choice_settings::Event>(),
                Some(choice_settings::Event::Help(HelpEvent::Toggle))
            ));
            assert!(message.settings_event::<date_settings::Event>().is_none());
        }
        let _ = app.update(definition_message(message.clone()));

        // Escape first dismisses child help; another Escape would cancel it.
        let escape = keyboard::Key::Named(Named::Escape);
        let next = app
            .workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .key_event(&escape, keyboard::Modifiers::empty())
            .unwrap();
        if is_date {
            assert!(matches!(
                next.settings_event::<date_settings::Event>(),
                Some(date_settings::Event::Help(HelpEvent::Dismiss))
            ));
        } else {
            assert!(matches!(
                next.settings_event::<choice_settings::Event>(),
                Some(choice_settings::Event::Help(HelpEvent::Dismiss))
            ));
        }
        let _ = app.handle_key(escape.clone(), keyboard::Modifiers::empty());
        let next = app
            .workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .key_event(&escape, keyboard::Modifiers::empty())
            .unwrap();
        if is_date {
            assert!(matches!(
                next.settings_event::<date_settings::Event>(),
                Some(date_settings::Event::Dialog(dialog::DialogAction::Cancel))
            ));
        } else {
            assert!(matches!(
                next.settings_event::<choice_settings::Event>(),
                Some(choice_settings::Event::Dialog(dialog::DialogAction::Cancel))
            ));
        }
        assert!(app.workspace.shell.attributes_open);
        assert_eq!(app.workspace.project.definitions, original);

        // Inspect a clone: cancelling only the child reveals unchanged parent help and draft.
        let mut parent = app.workspace.definitions_draft.as_ref().unwrap().clone();
        let _ = parent.update(Definition::Cancel);
        assert!(matches!(
            parent.key_event(&escape, keyboard::Modifiers::empty()),
            Some(Definition::Help(HelpEvent::Dismiss))
        ));
        let definitions::Outcome::Save(saved, removed) = parent.update(Definition::Save) else {
            panic!("parent draft should save")
        };
        let mut expected = original.clone();
        expected.rename_all(&["Draft".into()]).unwrap();
        assert_eq!(saved, expected);
        assert!(removed.is_empty());

        // An event from this opening must not affect a replacement child.
        let _ = app.handle_key(escape.clone(), keyboard::Modifiers::empty());
        let _ = app.update(definition_message(Definition::OpenTypeSettings(0)));
        let _ = app.update(definition_message(message.clone()));
        let next = app
            .workspace
            .definitions_draft
            .as_ref()
            .unwrap()
            .key_event(&escape, keyboard::Modifiers::empty())
            .unwrap();
        if is_date {
            assert!(matches!(
                next.settings_event::<date_settings::Event>(),
                Some(date_settings::Event::Dialog(dialog::DialogAction::Cancel))
            ));
        } else {
            assert!(matches!(
                next.settings_event::<choice_settings::Event>(),
                Some(choice_settings::Event::Dialog(dialog::DialogAction::Cancel))
            ));
        }
    }
}
