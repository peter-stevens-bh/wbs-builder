//! Implements attribute and package value drafts, events, and editor views.

use crate::model::{
    AttributeDefinitions, AttributeId, AttributeType, HierarchyCode, WorkBreakdownStructure,
};
use crate::ui::ATTRIBUTE_EDITOR_INPUT_ID;
use crate::ui::components::stdwidget_choice;
use crate::ui::style::{
    DIALOG_ACTION_PADDING, DIALOG_ACTION_SPACING, DIALOG_CONTENT_HEIGHT, DIALOG_FIELD_SPACING,
    DIALOG_PADDING, DIALOG_SECTION_SPACING, DIALOG_STANDARD_WIDTH, INK, MUTED,
    attribute_input_style, control_style, panel_style,
};
use iced::widget::{Space, button, checkbox, column, container, row, scrollable, text, text_input};
use iced::{Element, Fill, color, keyboard};

const PACKAGE_INPUT_ID_PREFIX: &str = "package-attribute-";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    AttributeInput(String),
    PackageInput {
        attribute_id: AttributeId,
        value: String,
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
}

pub(crate) enum Outcome {
    Changed,
    Save,
    Cancel,
    Error(&'static str),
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
                    && let Some(index) = index
                    && let Some(field) = values.get_mut(index)
                {
                    *field = value;
                    Outcome::Changed
                } else {
                    Outcome::Error("The package attribute field is not available.")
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
            Key::Named(Named::Tab) => Some(KeyAction::TabModal(modifiers.shift())),
            _ => None,
        }
    }

    fn open(&mut self, draft: AttributeEditor) {
        self.draft_undo.clear();
        self.draft = Some(draft);
    }

    fn close(&mut self) {
        self.draft = None;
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
}

impl<'a> ValueEditorView<'a> {
    /// Creates a value editor view for the draft, error, and optional WBS.
    pub(crate) fn new(
        editor: AttributeEditor,
        error: Option<String>,
        wbs: Option<&'a WorkBreakdownStructure>,
    ) -> Self {
        Self { editor, error, wbs }
    }

    /// Builds the value editor and emits its local events.
    pub(crate) fn view(self) -> Element<'static, Event> {
        let Self { editor, error, wbs } = self;
        let title = match &editor.target {
            AttributeTarget::Existing { code, name } => format!("Edit {name} — {code}"),
            AttributeTarget::Package { code, .. } => format!("Edit work package — {code}"),
        };
        let mut content = column![text(title).size(22).color(INK)].spacing(DIALOG_SECTION_SPACING);
        if let AttributeTarget::Package { values, code } = editor.target {
            content = content.push(
                text(format!("Hierarchy Code: {code} (read-only)"))
                    .size(14)
                    .color(MUTED),
            );
            content = content.push(package_editor_fields(wbs, &values));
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
        if let Some(error) = error {
            content = content.push(text(error).size(14).color(color!(0xf14c4c)));
        }
        content = content.push(actions());
        container(scrollable(content))
            .padding(DIALOG_PADDING)
            .width(DIALOG_STANDARD_WIDTH)
            .style(panel_style)
            .into()
    }
}

fn package_editor_fields(
    wbs: Option<&WorkBreakdownStructure>,
    values: &[String],
) -> Element<'static, Event> {
    let mut fields = column![].spacing(DIALOG_FIELD_SPACING);
    if let Some(wbs) = wbs {
        let first_text = wbs.definitions().as_slice().iter().position(|definition| {
            !matches!(
                definition.kind,
                AttributeType::Date { .. } | AttributeType::YesNo | AttributeType::Choice { .. }
            )
        });
        for (index, (definition, value)) in
            wbs.definitions().as_slice().iter().zip(values).enumerate()
        {
            let attribute_id = definition.id;
            if matches!(definition.kind, AttributeType::Date { .. }) {
                let display = crate::ui::number_locale::display(&definition.kind, value)
                    .unwrap_or_else(|error| format!("Date display error: {error}"));
                fields = fields.push(
                    column![
                        text(definition.name.clone()).size(14).color(INK),
                        text(format!("{display} (Date editing is not yet supported)"))
                            .size(14)
                            .color(MUTED),
                    ]
                    .spacing(4),
                );
            } else if let AttributeType::Choice { choices } = &definition.kind {
                fields = fields.push(
                    column![
                        text(definition.name.clone()).size(14).color(INK),
                        stdwidget_choice::ChoiceView::new(choices, value)
                            .view()
                            .map(move |stdwidget_choice::Event::Selected(value)| {
                                Event::PackageInput {
                                    attribute_id,
                                    value,
                                }
                            }),
                    ]
                    .spacing(4),
                );
            } else if definition.kind == AttributeType::YesNo {
                fields = fields.push(
                    column![
                        text(definition.name.clone()).size(14).color(INK),
                        checkbox(value == "Yes").on_toggle(move |checked| Event::PackageInput {
                            attribute_id,
                            value: if checked { "Yes" } else { "No" }.into(),
                        }),
                    ]
                    .spacing(4),
                );
            } else {
                fields = fields.push(package_attribute_field(
                    index,
                    Some(index) == first_text,
                    attribute_id,
                    &definition.name,
                    value,
                ));
            }
        }
    }
    if values.is_empty() {
        fields = fields.push(text("No attributes. Use Add attribute to create one.").color(MUTED));
    }
    scrollable(fields).height(DIALOG_CONTENT_HEIGHT).into()
}

fn package_attribute_field(
    index: usize,
    first_text: bool,
    attribute_id: AttributeId,
    name: &str,
    value: &str,
) -> Element<'static, Event> {
    column![
        text(name.to_owned()).size(14).color(INK),
        text_input("Attribute value", value)
            .id(if first_text {
                ATTRIBUTE_EDITOR_INPUT_ID.to_owned()
            } else {
                format!("{PACKAGE_INPUT_ID_PREFIX}{index}")
            })
            .on_input(move |value| Event::PackageInput {
                attribute_id,
                value
            })
            .on_submit(Event::Save)
            .padding(12)
            .size(16)
            .style(attribute_input_style),
    ]
    .spacing(4)
    .into()
}

fn actions() -> iced::widget::Row<'static, Event> {
    row![
        Space::new().width(Fill),
        button(text("Cancel").size(15))
            .padding(DIALOG_ACTION_PADDING)
            .style(|_, status| control_style(status, false, false))
            .on_press(Event::Cancel),
        button(text("Save").size(15))
            .padding(DIALOG_ACTION_PADDING)
            .style(|_, status| control_style(status, false, true))
            .on_press(Event::Save),
    ]
    .spacing(DIALOG_ACTION_SPACING)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(editor.key_action(&enter, Modifiers::empty()).is_none());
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
                values: vec!["Original".into()],
            },
            value: String::new(),
        });
        definitions.remove(0).unwrap();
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
            &editor.draft.as_ref().unwrap().target,
            AttributeTarget::Package { values, .. } if values == &["Original"]
        ));
        assert!(!editor.can_undo());
    }
}
