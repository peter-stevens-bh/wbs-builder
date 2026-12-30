//! Implements attribute and package value drafts, events, and editor views.

use crate::model::{
    AttributeDefinition, AttributeDefinitions, AttributeId, AttributeType, HierarchyCode,
    HyperlinkValue, WorkBreakdownStructure, WorkPackageId,
};
use crate::ui::ATTRIBUTE_EDITOR_INPUT_ID;
use crate::ui::components::{
    stdwidget_choice, stdwidget_dialog, stdwidget_emoticon_picker, stdwidget_hyperlink_editor,
};
use crate::ui::style::{DialogStyleExt, Style, TextStyleExt, attribute_input_style, control_style};
use iced::widget::{checkbox, column, container, text, text_input};
use iced::{Element, keyboard};
use std::collections::HashMap;

const PACKAGE_INPUT_ID_PREFIX: &str = "package-attribute-";
const PACKAGE_HYPERLINK_ID_PREFIX: &str = "package-hyperlink-";

pub(crate) fn package_hyperlink_id(id: AttributeId) -> String {
    format!("{PACKAGE_HYPERLINK_ID_PREFIX}{id}")
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    ChoiceOpened,
    AttributeInput(String),
    PackageInput {
        attribute_id: AttributeId,
        value: String,
    },
    PackageBlur {
        editor_id: AttributeId,
        attribute_id: AttributeId,
    },
    OpenHyperlink(AttributeId),
    Hyperlink(stdwidget_hyperlink_editor::Event),
    Save,
    Cancel,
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

impl AttributeEditor {
    /// Returns a draft with localized values parsed according to current definitions.
    pub(crate) fn canonical(&self, definitions: &AttributeDefinitions) -> Result<Self, String> {
        let mut editor = self.clone();
        match &mut editor.target {
            AttributeTarget::Existing { name, .. } => {
                let definition = definitions
                    .as_slice()
                    .iter()
                    .find(|definition| definition.name == *name)
                    .ok_or_else(|| format!("Attribute '{name}' is no longer available."))?;
                editor.value = crate::ui::number_locale::parse(&definition.kind, &editor.value)
                    .map_err(|error| format!("'{name}': {error}"))?;
            }
            AttributeTarget::Package { values, .. } => {
                if values.len() != definitions.as_slice().len() {
                    return Err("The package attribute fields are no longer available.".to_owned());
                }
                for (definition, value) in definitions.as_slice().iter().zip(values.iter_mut()) {
                    *value = crate::ui::number_locale::parse(&definition.kind, value)
                        .map_err(|error| format!("'{}': {error}", definition.name))?;
                }
            }
        }
        Ok(editor)
    }
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) draft: Option<AttributeEditor>,
    draft_undo: Vec<String>,
    package_validation: Option<PackageValidation>,
    hyperlink: Option<HyperlinkDraft>,
}

struct HyperlinkDraft {
    attribute_id: AttributeId,
    origin: HyperlinkOrigin,
    state: stdwidget_hyperlink_editor::State,
}

enum HyperlinkOrigin {
    Package {
        definition_ids: Vec<AttributeId>,
    },
    Direct {
        package_id: WorkPackageId,
        original_value: String,
        focus_id: String,
    },
}

struct PackageValidation {
    editor_id: AttributeId,
    fields: HashMap<AttributeId, Option<String>>,
}

pub(crate) enum Outcome {
    Changed,
    ValidationChanged,
    Unchanged,
    Save,
    Cancel,
    Error(&'static str),
    HyperlinkOpened,
    HyperlinkClosed(AttributeId),
    HyperlinkFocus(stdwidget_hyperlink_editor::Field),
    OpenHyperlink(String),
    DirectHyperlinkCancelled(String),
    DirectHyperlinkSave {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        original_value: String,
        focus_id: String,
        value: HyperlinkValue,
    },
}

fn validate_package_value(definition: &AttributeDefinition, value: &str) -> Option<String> {
    crate::ui::number_locale::parse(&definition.kind, value)
        .and_then(|canonical| definition.validate_value(&canonical))
        .err()
}

impl State {
    pub(crate) const SCOPE: &str = "package-dialog";

    pub(crate) fn package_editor_id(&self) -> Option<AttributeId> {
        self.package_validation
            .as_ref()
            .map(|state| state.editor_id)
    }

    pub(crate) fn hyperlink_open(&self) -> bool {
        self.hyperlink.is_some()
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn hyperlink_session(&self) -> Option<AttributeId> {
        self.hyperlink.as_ref().map(|child| child.state.session())
    }

    #[cfg(test)]
    pub(crate) fn hyperlink_clipboard_test_state(&self) -> Option<(AttributeId, String)> {
        self.hyperlink.as_ref().map(|child| {
            let (session, url) = child.state.clipboard_test_state();
            (session, url.to_owned())
        })
    }

    pub(crate) fn report_hyperlink_error(&mut self, error: &str) {
        if let Some(child) = &mut self.hyperlink {
            child.state.report_error(error);
        }
    }

    /// Starts a direct dialog over the installed single-attribute draft.
    pub(crate) fn open_direct_hyperlink(
        &mut self,
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        title: String,
        focus_id: String,
        value: &HyperlinkValue,
    ) {
        self.hyperlink = Some(HyperlinkDraft {
            attribute_id,
            origin: HyperlinkOrigin::Direct {
                package_id,
                original_value: value.encode(),
                focus_id,
            },
            state: stdwidget_hyperlink_editor::State::new(title, value),
        });
    }

    pub(crate) fn package_field_error(&self, id: AttributeId) -> Option<&str> {
        self.package_validation
            .as_ref()?
            .fields
            .get(&id)?
            .as_deref()
    }

    pub(crate) fn validate_package(
        &mut self,
        definitions: &AttributeDefinitions,
    ) -> Result<(), &'static str> {
        let Some(AttributeEditor {
            target: AttributeTarget::Package { values, .. },
            ..
        }) = &self.draft
        else {
            return Ok(());
        };
        if values.len() != definitions.as_slice().len() {
            return Err("The package attribute fields are no longer available.");
        }
        let validation = self
            .package_validation
            .as_mut()
            .expect("package drafts have validation state");
        validation.fields = definitions
            .as_slice()
            .iter()
            .zip(values)
            .map(|(definition, value)| (definition.id, validate_package_value(definition, value)))
            .collect();
        Ok(())
    }
}

pub(crate) enum KeyAction {
    Cancel,
    Save,
    TabInline(bool),
    TabModal(bool),
}

/// Defines local value-editor updates, keyboard actions, and draft undo.
pub(crate) trait ValueEditor {
    /// Updates the draft using current definitions and returns the resulting outcome.
    fn update(&mut self, event: Event, definitions: &AttributeDefinitions) -> Outcome;
    /// Maps a supported key press to a local editor action.
    fn key_action(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<KeyAction>;
    /// Opens a draft and resets its undo history.
    fn open(&mut self, draft: AttributeEditor);
    /// Closes the draft and clears its undo history.
    fn close(&mut self);
    /// Clears the draft's undo history without closing the editor.
    fn clear_undo(&mut self);
    /// Reports whether the active draft has an undoable change.
    fn can_undo(&self) -> bool;
    /// Undoes the latest draft change and reports whether one was available.
    fn undo(&mut self) -> bool;
}

impl ValueEditor for State {
    fn update(&mut self, event: Event, definitions: &AttributeDefinitions) -> Outcome {
        if self.hyperlink.is_some() && !matches!(event, Event::Hyperlink(_)) {
            return Outcome::Unchanged;
        }
        match event {
            Event::ChoiceOpened => Outcome::Unchanged,
            Event::AttributeInput(value) => {
                let Some(editor) = &mut self.draft else {
                    return Outcome::Error("No attribute editor is open.");
                };
                if editor.value != value {
                    self.draft_undo
                        .push(std::mem::replace(&mut editor.value, value));
                }
                Outcome::Changed
            }
            Event::PackageInput {
                attribute_id,
                value,
            } => {
                if definitions.as_slice().iter().any(|definition| {
                    definition.id == attribute_id
                        && matches!(definition.kind, AttributeType::Hyperlink)
                }) {
                    return Outcome::Error("Editing Hyperlink values is not yet supported.");
                }
                if definitions.as_slice().iter().any(|definition| {
                    definition.id == attribute_id
                        && matches!(definition.kind, AttributeType::Date { .. })
                }) {
                    return Outcome::Error("Editing Date values is not yet supported.");
                }
                let index = definitions
                    .as_slice()
                    .iter()
                    .position(|definition| definition.id == attribute_id);
                if let Some(AttributeEditor {
                    target: AttributeTarget::Package { values, .. },
                    ..
                }) = &mut self.draft
                {
                    if values.len() != definitions.as_slice().len() {
                        return Outcome::Error(
                            "The package attribute fields are no longer available.",
                        );
                    }
                    let Some(index) = index else {
                        return Outcome::Error("The package attribute field is not available.");
                    };
                    let Some(field) = values.get_mut(index) else {
                        return Outcome::Error("The package attribute field is not available.");
                    };
                    *field = value;
                    if let Some(validation) = &mut self.package_validation
                        && validation.fields.contains_key(&attribute_id)
                    {
                        let definition = &definitions.as_slice()[index];
                        validation
                            .fields
                            .insert(attribute_id, validate_package_value(definition, field));
                    }
                    Outcome::Changed
                } else {
                    Outcome::Error("The package attribute field is not available.")
                }
            }
            Event::PackageBlur {
                editor_id,
                attribute_id,
            } => {
                let Some(validation) = &mut self.package_validation else {
                    return Outcome::Unchanged;
                };
                if validation.editor_id != editor_id {
                    return Outcome::Unchanged;
                }
                let Some(index) = definitions
                    .as_slice()
                    .iter()
                    .position(|definition| definition.id == attribute_id)
                else {
                    return Outcome::Error("The package attribute field is not available.");
                };
                let Some(AttributeEditor {
                    target: AttributeTarget::Package { values, .. },
                    ..
                }) = &self.draft
                else {
                    return Outcome::Error("The package editor is not available.");
                };
                if values.len() != definitions.as_slice().len() {
                    return Outcome::Error("The package attribute fields are no longer available.");
                }
                let Some(value) = values.get(index) else {
                    return Outcome::Error("The package attribute field is not available.");
                };
                validation.fields.insert(
                    attribute_id,
                    validate_package_value(&definitions.as_slice()[index], value),
                );
                Outcome::ValidationChanged
            }
            Event::OpenHyperlink(attribute_id) => {
                let Some(index) = definitions.as_slice().iter().position(|definition| {
                    definition.id == attribute_id
                        && matches!(definition.kind, AttributeType::Hyperlink)
                }) else {
                    return Outcome::Error("The Hyperlink attribute is no longer available.");
                };
                let Some(AttributeEditor {
                    target: AttributeTarget::Package { values, code },
                    ..
                }) = &self.draft
                else {
                    return Outcome::Error("The package editor is not available.");
                };
                if values.len() != definitions.as_slice().len() {
                    return Outcome::Error("The package attribute fields are no longer available.");
                }
                let Ok(value) = crate::model::HyperlinkValue::decode(&values[index]) else {
                    return Outcome::Error("The stored Hyperlink value is invalid.");
                };
                self.hyperlink = Some(HyperlinkDraft {
                    attribute_id,
                    origin: HyperlinkOrigin::Package {
                        definition_ids: definitions.as_slice().iter().map(|item| item.id).collect(),
                    },
                    state: stdwidget_hyperlink_editor::State::new(
                        format!("Edit {} — {code}", definitions.as_slice()[index].name),
                        &value,
                    ),
                });
                Outcome::HyperlinkOpened
            }
            Event::Hyperlink(event) => {
                let Some(child) = &mut self.hyperlink else {
                    return Outcome::Unchanged;
                };
                match child.state.update(event) {
                    stdwidget_hyperlink_editor::Outcome::None => Outcome::Unchanged,
                    stdwidget_hyperlink_editor::Outcome::Focus(field) => {
                        Outcome::HyperlinkFocus(field)
                    }
                    stdwidget_hyperlink_editor::Outcome::Open(url) => Outcome::OpenHyperlink(url),
                    stdwidget_hyperlink_editor::Outcome::Cancel => {
                        let id = child.attribute_id;
                        if let HyperlinkOrigin::Direct {
                            package_id: _,
                            focus_id,
                            ..
                        } = &child.origin
                        {
                            return Outcome::DirectHyperlinkCancelled(focus_id.clone());
                        }
                        self.hyperlink = None;
                        Outcome::HyperlinkClosed(id)
                    }
                    stdwidget_hyperlink_editor::Outcome::Save(value) => {
                        let id = child.attribute_id;
                        let definition_ids = match &child.origin {
                            HyperlinkOrigin::Direct {
                                package_id,
                                original_value,
                                focus_id,
                            } => {
                                return Outcome::DirectHyperlinkSave {
                                    package_id: *package_id,
                                    attribute_id: id,
                                    original_value: original_value.clone(),
                                    focus_id: focus_id.clone(),
                                    value,
                                };
                            }
                            HyperlinkOrigin::Package { definition_ids } => definition_ids,
                        };
                        if !definition_ids.iter().copied().eq(definitions
                            .as_slice()
                            .iter()
                            .map(|definition| definition.id))
                        {
                            return Outcome::Error(
                                "The package attributes changed while editing the Hyperlink.",
                            );
                        }
                        let Some(index) = definitions.as_slice().iter().position(|definition| {
                            definition.id == id
                                && matches!(definition.kind, AttributeType::Hyperlink)
                        }) else {
                            return Outcome::Error(
                                "The Hyperlink attribute is no longer available.",
                            );
                        };
                        let Some(AttributeEditor {
                            target: AttributeTarget::Package { values, .. },
                            ..
                        }) = &mut self.draft
                        else {
                            return Outcome::Error("The package editor is not available.");
                        };
                        if values.len() != definitions.as_slice().len() {
                            return Outcome::Error(
                                "The package attribute fields are no longer available.",
                            );
                        }
                        values[index] = value.encode();
                        if let Some(validation) = &mut self.package_validation {
                            validation.fields.remove(&id);
                        }
                        self.hyperlink = None;
                        Outcome::HyperlinkClosed(id)
                    }
                }
            }
            Event::Save => Outcome::Save,
            Event::Cancel => Outcome::Cancel,
        }
    }

    fn key_action(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<KeyAction> {
        let editor = self.draft.as_ref()?;
        use keyboard::{Key, key::Named};
        let inline = matches!(editor.target, AttributeTarget::Existing { .. });
        match key {
            Key::Named(Named::Escape) => Some(KeyAction::Cancel),
            Key::Named(Named::Enter) if inline => Some(KeyAction::Save),
            Key::Named(Named::Tab) if inline => Some(KeyAction::TabInline(modifiers.shift())),
            _ if !inline => {
                stdwidget_dialog::navigation_direction(key, modifiers).map(KeyAction::TabModal)
            }
            _ => None,
        }
    }

    fn open(&mut self, draft: AttributeEditor) {
        self.hyperlink = None;
        self.draft_undo.clear();
        self.package_validation = if matches!(draft.target, AttributeTarget::Package { .. }) {
            Some(PackageValidation {
                editor_id: AttributeId::new(),
                fields: HashMap::new(),
            })
        } else {
            None
        };
        self.draft = Some(draft);
    }

    fn close(&mut self) {
        self.hyperlink = None;
        self.draft = None;
        self.package_validation = None;
        self.draft_undo.clear();
    }

    fn clear_undo(&mut self) {
        self.draft_undo.clear();
    }

    fn can_undo(&self) -> bool {
        self.draft
            .as_ref()
            .is_some_and(|editor| matches!(editor.target, AttributeTarget::Existing { .. }))
            && !self.draft_undo.is_empty()
    }

    fn undo(&mut self) -> bool {
        if let Some(editor) = &mut self.draft
            && let Some(previous) = self.draft_undo.pop()
        {
            editor.value = previous;
            return true;
        }
        false
    }
}

pub(crate) struct ValueEditorView<'a> {
    editor: AttributeEditor,
    error: Option<String>,
    wbs: Option<&'a WorkBreakdownStructure>,
    state: &'a State,
}

impl<'a> ValueEditorView<'a> {
    /// Creates a value editor view for the draft, error, and optional WBS.
    pub(crate) fn new(
        editor: AttributeEditor,
        error: Option<String>,
        wbs: Option<&'a WorkBreakdownStructure>,
        state: &'a State,
    ) -> Self {
        Self {
            editor,
            error,
            wbs,
            state,
        }
    }

    /// Builds the value editor and emits its local events.
    pub(crate) fn view(self) -> Element<'static, Event> {
        let Self {
            editor,
            error,
            wbs,
            state,
        } = self;
        if let Some(child) = &state.hyperlink {
            return child.state.view().map(Event::Hyperlink);
        }
        let title = match &editor.target {
            AttributeTarget::Existing { code, name } => format!("Edit {name} — {code}"),
            AttributeTarget::Package { code, .. } => format!("Edit work package — {code}"),
        };
        let mut content = column![text(title).dialog_title()].spacing_section();
        if let AttributeTarget::Package { values, code } = editor.target {
            content = content.push(
                text(format!("Hierarchy Code: {code} (read-only)"))
                    .size(14)
                    .color_muted(),
            );
            let editor_id = state
                .package_editor_id()
                .expect("package drafts have validation state");
            content = content.push(package_editor_fields(wbs, &values, editor_id, state));
        } else {
            content = content.push(
                text_input("Attribute value", &editor.value)
                    .id(ATTRIBUTE_EDITOR_INPUT_ID)
                    .on_input(Event::AttributeInput)
                    .on_submit(Event::Save)
                    .padding(12)
                    .size(16)
                    .style(attribute_input_style),
            );
        }
        package_panel(content, error.as_deref())
    }
}

fn package_panel<Renderer: iced::advanced::text::Renderer + 'static>(
    content: iced::widget::Column<'static, Event, iced::Theme, Renderer>,
    error: Option<&str>,
) -> Element<'static, Event, iced::Theme, Renderer> {
    content.dialog_error_message(error).into_save_cancel_panel(
        State::SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_SETTINGS_HEIGHT,
        (Event::Save, Event::Cancel),
    )
}

fn package_editor_fields(
    wbs: Option<&WorkBreakdownStructure>,
    values: &[String],
    editor_id: AttributeId,
    state: &State,
) -> Element<'static, Event> {
    let mut fields = column![].spacing_field();
    if let Some(wbs) = wbs {
        let first_text = wbs.definitions().as_slice().iter().position(|definition| {
            !matches!(
                definition.kind,
                AttributeType::Date { .. }
                    | AttributeType::Hyperlink
                    | AttributeType::YesNo
                    | AttributeType::Choice { .. }
                    | AttributeType::Emoticon { .. }
            )
        });
        for (index, (definition, value)) in
            wbs.definitions().as_slice().iter().zip(values).enumerate()
        {
            let attribute_id = definition.id;
            let error = state.package_field_error(attribute_id);
            if matches!(definition.kind, AttributeType::Hyperlink) {
                let mut field = column![text(definition.name.clone()).size(14).color_ink()]
                    .spacing_field_detail();
                match crate::model::HyperlinkValue::decode(value) {
                    Ok(link) => {
                        field = field
                            .push(text(format!("Description: {}", link.description())).size(14))
                            .push(text(format!("URL: {}", link.url())).size(14));
                    }
                    Err(error) => field = field.push(text(error).dialog_error()),
                }
                let event = Event::OpenHyperlink(attribute_id);
                field = field.push(stdwidget_dialog::focusable_control_with_id(
                    iced::widget::button(text("Edit hyperlink"))
                        .on_press(event.clone())
                        .padding_dialog_action()
                        .style(|_, status| control_style(status, false, false))
                        .into(),
                    event,
                    Some(package_hyperlink_id(attribute_id).into()),
                ));
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else if matches!(definition.kind, AttributeType::Date { .. }) {
                let display = crate::ui::number_locale::display(&definition.kind, value)
                    .unwrap_or_else(|error| format!("Display error: {error}"));
                let mut field = column![
                    text(definition.name.clone()).size(14).color_ink(),
                    text(format!("{display} (Date editing is not yet supported)"))
                        .size(14)
                        .color_muted(),
                ]
                .spacing_field_detail();
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else if let AttributeType::Emoticon { options } = &definition.kind {
                let choice = stdwidget_emoticon_picker::package(options, value, error.is_some())
                    .map(move |event| match event {
                        stdwidget_emoticon_picker::Event::Opened => Event::ChoiceOpened,
                        stdwidget_emoticon_picker::Event::Selected(value) => Event::PackageInput {
                            attribute_id,
                            value,
                        },
                    });
                let mut field = column![
                    text(definition.name.clone()).size(14).color_ink(),
                    stdwidget_dialog::observe_blur(
                        choice,
                        Event::PackageBlur {
                            editor_id,
                            attribute_id
                        }
                    ),
                ]
                .spacing_field_detail();
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else if let AttributeType::Choice { choices } = &definition.kind {
                let choice = stdwidget_choice::ChoiceView::new(choices, value)
                    .view_focusable_with_invalid(error.is_some())
                    .map(move |event| match event {
                        stdwidget_choice::Event::Opened => Event::ChoiceOpened,
                        stdwidget_choice::Event::Selected(value) => Event::PackageInput {
                            attribute_id,
                            value,
                        },
                    });
                let mut field = column![
                    text(definition.name.clone()).size(14).color_ink(),
                    stdwidget_dialog::observe_blur(
                        choice,
                        Event::PackageBlur {
                            editor_id,
                            attribute_id
                        }
                    ),
                ]
                .spacing_field_detail();
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else if definition.kind == AttributeType::YesNo {
                let invalid = error.is_some();
                let input = stdwidget_dialog::focusable_control(
                    container(checkbox(value == "Yes").on_toggle(move |checked| {
                        Event::PackageInput {
                            attribute_id,
                            value: if checked { "Yes" } else { "No" }.into(),
                        }
                    }))
                    .style(move |_| container::Style {
                        border: iced::Border {
                            color: Style::ERROR,
                            width: if invalid { 1.0 } else { 0.0 },
                            ..iced::Border::default()
                        },
                        ..container::Style::default()
                    })
                    .into(),
                    Event::PackageInput {
                        attribute_id,
                        value: if value == "Yes" { "No" } else { "Yes" }.into(),
                    },
                );
                let mut field = column![
                    text(definition.name.clone()).size(14).color_ink(),
                    stdwidget_dialog::observe_blur(
                        input,
                        Event::PackageBlur {
                            editor_id,
                            attribute_id
                        }
                    ),
                ]
                .spacing_field_detail();
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else {
                fields = fields.push(package_attribute_field(
                    index,
                    Some(index) == first_text,
                    attribute_id,
                    &definition.name,
                    value,
                    editor_id,
                    error,
                ));
            }
        }
    }
    if values.is_empty() {
        fields = fields.push(text("No attributes. Use Add attribute to create one.").color_muted());
    }
    fields.into()
}

fn package_attribute_field(
    index: usize,
    first_text: bool,
    attribute_id: AttributeId,
    name: &str,
    value: &str,
    editor_id: AttributeId,
    error: Option<&str>,
) -> Element<'static, Event> {
    let invalid = error.is_some();
    let input = text_input("Attribute value", value)
        .id(if first_text {
            ATTRIBUTE_EDITOR_INPUT_ID.to_owned()
        } else {
            format!("{PACKAGE_INPUT_ID_PREFIX}{index}")
        })
        .on_input(move |value| Event::PackageInput {
            attribute_id,
            value,
        })
        .padding(12)
        .size(16)
        .style(move |theme, status| {
            let mut style = attribute_input_style(theme, status);
            if invalid {
                style.border.color = Style::ERROR;
            }
            style
        });
    let mut field = column![
        text(name.to_owned()).size(14).color_ink(),
        stdwidget_dialog::observe_blur(
            input,
            Event::PackageBlur {
                editor_id,
                attribute_id
            }
        ),
    ]
    .spacing_field_detail();
    if let Some(error) = error {
        field = field.push(text(error.to_owned()).dialog_error());
    }
    field.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::{
        layout,
        widget::{Operation, Tree, operation},
    };
    use iced::{Size, Theme};

    fn mounts_scope(mut element: Element<'static, Event, Theme, ()>, scope: &'static str) -> bool {
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1280.0, 720.0)),
        );
        let mut operation =
            operation::scope(iced::widget::Id::new(scope), operation::focusable::count());
        element.as_widget_mut().operate(
            &mut tree,
            layout::Layout::new(&node),
            &(),
            &mut operation::black_box(&mut operation),
        );
        matches!(
            operation.finish(),
            operation::Outcome::Some(count) if count.total > 0
        )
    }

    #[test]
    fn state_owns_the_preserved_package_scope() {
        assert_eq!(State::SCOPE, "package-dialog");
        assert!(mounts_scope(
            package_panel::<()>(iced::widget::column::<Event, Theme, ()>([]), None),
            State::SCOPE,
        ));
    }

    #[test]
    fn package_editor_preserves_read_only_hyperlink_values() {
        let mut definition = crate::model::AttributeDefinition::text("Docs".into());
        definition.change_type(AttributeType::Hyperlink);
        let id = definition.id;
        let mut definitions = AttributeDefinitions::default();
        definitions.replace_all(vec![definition]).unwrap();
        let encoded =
            crate::model::HyperlinkValue::new("Notes".into(), "https://example.com/".into())
                .unwrap()
                .encode();
        let mut state = State::default();
        state.open(AttributeEditor {
            target: AttributeTarget::Package {
                code: crate::model::HierarchyCode::parse("1").unwrap(),
                values: vec![encoded.clone()],
            },
            value: String::new(),
        });
        assert!(matches!(
            state.update(
                Event::PackageInput {
                    attribute_id: id,
                    value: "invalid".into(),
                },
                &definitions,
            ),
            Outcome::Error(_)
        ));
        let editor = state
            .draft
            .as_ref()
            .unwrap()
            .canonical(&definitions)
            .unwrap();
        assert!(matches!(
            editor.target,
            AttributeTarget::Package { values, .. } if values == vec![encoded]
        ));
    }

    #[test]
    fn hyperlink_child_rejects_reordered_definitions_without_changing_parent_draft() {
        let mut link = AttributeDefinition::text("Docs".into());
        link.change_type(AttributeType::Hyperlink);
        let id = link.id;
        let other = AttributeDefinition::text("Other".into());
        let mut definitions = AttributeDefinitions::default();
        definitions.replace_all(vec![link, other]).unwrap();
        let mut state = State::default();
        state.open(AttributeEditor {
            target: AttributeTarget::Package {
                code: HierarchyCode::parse("1").unwrap(),
                values: vec![String::new(), "original".into()],
            },
            value: String::new(),
        });
        assert!(matches!(
            state.update(Event::OpenHyperlink(id), &definitions),
            Outcome::HyperlinkOpened
        ));
        let mut rows = definitions.as_slice().to_vec();
        rows.swap(0, 1);
        definitions.replace_all(rows).unwrap();
        assert!(matches!(
            state.update(
                Event::Hyperlink(stdwidget_hyperlink_editor::Event::Save),
                &definitions,
            ),
            Outcome::Error(_)
        ));
        assert!(state.hyperlink_open());
        assert!(matches!(
            &state.draft.as_ref().unwrap().target,
            AttributeTarget::Package { values, .. } if values == &["", "original"]
        ));
    }

    #[test]
    fn package_numeric_validation_uses_localized_input_and_domain_bounds() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        definitions
            .set_number_settings(0, 2, Some(rust_decimal::Decimal::ONE), None, "1".into())
            .unwrap();
        definitions.insert_text(1, "Cost").unwrap();
        definitions
            .set_currency_settings(
                1,
                iso_currency::Currency::USD,
                crate::model::CurrencyFormat::Code,
                2,
                "0".into(),
            )
            .unwrap();
        for definition in definitions.as_slice() {
            let value = crate::ui::number_locale::display(&definition.kind, "1.25").unwrap();
            assert!(validate_package_value(definition, &value).is_none());
            assert!(validate_package_value(definition, "not a number").is_some());
        }
        let amount = &definitions.as_slice()[0];
        let below_minimum = crate::ui::number_locale::display(&amount.kind, "0.99").unwrap();
        assert!(validate_package_value(amount, &below_minimum).is_some());
    }

    #[test]
    fn package_fields_validate_on_blur_and_save_and_revalidate_after_correction() {
        let mut definitions = AttributeDefinitions::default();
        let text_id = definitions.insert_text(0, "Text").unwrap();
        definitions.set_text_settings(0, None, Some(2)).unwrap();
        let integer_id = definitions.insert_text(1, "Count").unwrap();
        definitions
            .set_integer_settings(1, Some(1), Some(5), "1".into())
            .unwrap();
        let choice_id = definitions.insert_text(2, "Status").unwrap();
        definitions
            .set_choice_settings(2, vec!["Open".into(), "Done".into()], "Open".into())
            .unwrap();
        let mut editor = State::default();
        editor.open(AttributeEditor {
            target: AttributeTarget::Package {
                code: HierarchyCode::parse("1").unwrap(),
                values: vec!["ok".into(), "2".into(), "Open".into()],
            },
            value: String::new(),
        });
        let editor_id = editor.package_editor_id().unwrap();
        for (attribute_id, value) in [
            (text_id, "too long"),
            (integer_id, "6"),
            (choice_id, "missing"),
        ] {
            assert!(matches!(
                editor.update(
                    Event::PackageInput {
                        attribute_id,
                        value: value.into()
                    },
                    &definitions
                ),
                Outcome::Changed
            ));
            assert!(editor.package_field_error(attribute_id).is_none());
        }
        assert!(matches!(
            editor.update(
                Event::PackageBlur {
                    editor_id,
                    attribute_id: text_id
                },
                &definitions
            ),
            Outcome::ValidationChanged
        ));
        assert!(editor.package_field_error(text_id).is_some());
        assert!(editor.package_field_error(integer_id).is_none());
        editor.validate_package(&definitions).unwrap();
        for attribute_id in [text_id, integer_id, choice_id] {
            assert!(editor.package_field_error(attribute_id).is_some());
        }
        for (attribute_id, value) in [(text_id, "éé"), (integer_id, "5"), (choice_id, "DONE")] {
            editor.update(
                Event::PackageInput {
                    attribute_id,
                    value: value.into(),
                },
                &definitions,
            );
            assert!(editor.package_field_error(attribute_id).is_none());
        }
        editor.close();
        editor.open(AttributeEditor {
            target: AttributeTarget::Package {
                code: HierarchyCode::parse("1").unwrap(),
                values: vec!["bad".into(), "2".into(), "Open".into()],
            },
            value: String::new(),
        });
        assert!(matches!(
            editor.update(
                Event::PackageBlur {
                    editor_id,
                    attribute_id: text_id
                },
                &definitions
            ),
            Outcome::Unchanged
        ));
        assert!(editor.package_field_error(text_id).is_none());
    }

    #[test]
    fn keyboard_actions_follow_the_active_editor_kind() {
        use keyboard::{Key, Modifiers, key::Named};
        let mut editor = State::default();
        let enter = Key::Named(Named::Enter);
        let tab = Key::Named(Named::Tab);
        let escape = Key::Named(Named::Escape);
        assert!(editor.key_action(&escape, Modifiers::empty()).is_none());
        let code = HierarchyCode::parse("1").unwrap();
        editor.open(AttributeEditor {
            target: AttributeTarget::Existing {
                code: code.clone(),
                name: "Name".into(),
            },
            value: String::new(),
        });
        assert!(matches!(
            editor.key_action(&enter, Modifiers::empty()),
            Some(KeyAction::Save)
        ));
        assert!(matches!(
            editor.key_action(&tab, Modifiers::SHIFT),
            Some(KeyAction::TabInline(true))
        ));
        editor.open(AttributeEditor {
            target: AttributeTarget::Package {
                code,
                values: vec![],
            },
            value: String::new(),
        });
        assert!(matches!(
            editor.key_action(&enter, Modifiers::empty()),
            Some(KeyAction::TabModal(false))
        ));
        assert!(matches!(
            editor.key_action(&tab, Modifiers::empty()),
            Some(KeyAction::TabModal(false))
        ));
        assert!(matches!(
            editor.key_action(&escape, Modifiers::empty()),
            Some(KeyAction::Cancel)
        ));
    }

    #[test]
    fn editor_owns_draft_undo_and_rejects_stale_package_fields() {
        let mut definitions = AttributeDefinitions::default();
        let id = definitions.insert_text(0, "Name").unwrap();
        let remaining_id = definitions.insert_text(1, "Other").unwrap();
        let code = HierarchyCode::parse("1").unwrap();
        let mut editor = State::default();
        editor.open(AttributeEditor {
            target: AttributeTarget::Existing {
                code: code.clone(),
                name: "Name".into(),
            },
            value: "Before".into(),
        });
        assert!(matches!(
            editor.update(Event::AttributeInput("After".into()), &definitions),
            Outcome::Changed
        ));
        assert!(editor.can_undo());
        assert!(editor.undo());
        assert_eq!(editor.draft.as_ref().unwrap().value, "Before");
        editor.open(AttributeEditor {
            target: AttributeTarget::Package {
                code,
                values: vec!["Original".into(), "Other original".into()],
            },
            value: String::new(),
        });
        definitions.remove(0).unwrap();
        assert_eq!(
            editor.validate_package(&definitions),
            Err("The package attribute fields are no longer available.")
        );
        assert!(matches!(
            editor.update(
                Event::PackageInput {
                    attribute_id: id,
                    value: "Changed".into()
                },
                &definitions
            ),
            Outcome::Error(_)
        ));
        assert!(matches!(
            editor.update(
                Event::PackageInput {
                    attribute_id: remaining_id,
                    value: "Changed".into()
                },
                &definitions
            ),
            Outcome::Error(_)
        ));
        assert!(matches!(
            editor.update(
                Event::PackageBlur {
                    editor_id: editor.package_editor_id().unwrap(),
                    attribute_id: remaining_id,
                },
                &definitions
            ),
            Outcome::Error(_)
        ));
        assert!(matches!(
            &editor.draft.as_ref().unwrap().target,
            AttributeTarget::Package { values, .. } if values == &["Original", "Other original"]
        ));
        assert!(!editor.can_undo());
    }
}
