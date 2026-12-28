//! Implements attribute and package value drafts, events, and editor views.

use crate::model::{
    AttributeDefinition, AttributeDefinitions, AttributeId, AttributeType, HierarchyCode,
    WorkBreakdownStructure,
};
use crate::ui::ATTRIBUTE_EDITOR_INPUT_ID;
use crate::ui::components::{stdwidget_choice, stdwidget_dialog, stdwidget_emoticon_picker};
use crate::ui::style::{DialogStyleExt, Style, TextStyleExt, attribute_input_style};
use iced::widget::{checkbox, column, container, text, text_input};
use iced::{Element, keyboard};
use std::collections::HashMap;

const PACKAGE_INPUT_ID_PREFIX: &str = "package-attribute-";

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
            if matches!(definition.kind, AttributeType::Date { .. }) {
                let display = crate::ui::number_locale::display(&definition.kind, value)
                    .unwrap_or_else(|error| format!("Date display error: {error}"));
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
