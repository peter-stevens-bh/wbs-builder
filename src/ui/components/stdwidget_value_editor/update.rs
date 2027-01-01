//! Handles value editor events, keyboard actions, and draft undo.

use super::state::{HyperlinkDraft, HyperlinkOrigin, PackageValidation, validate_package_value};
use super::{AttributeEditor, AttributeTarget, Event, KeyAction, Outcome, State, ValueEditor};
use crate::model::{AttributeDefinitions, AttributeId, AttributeType};
use crate::ui::components::{stdwidget_dialog, stdwidget_hyperlink_editor};
use iced::keyboard;
use std::collections::HashMap;

impl ValueEditor for State {
    fn update(&mut self, event: Event, definitions: &AttributeDefinitions) -> Outcome {
        if self.hyperlink.is_some() && !matches!(event, Event::Hyperlink(_)) {
            return Outcome::Unchanged;
        }
        match event {
            Event::ChoiceOpened => Outcome::Unchanged,
            Event::AttributeInput(value) => self.update_attribute_input(value),
            Event::PackageInput {
                attribute_id,
                value,
            } => self.update_package_input(attribute_id, value, definitions),
            Event::PackageBlur {
                editor_id,
                attribute_id,
            } => self.update_package_blur(editor_id, attribute_id, definitions),
            Event::OpenHyperlink(attribute_id) => {
                self.update_open_hyperlink(attribute_id, definitions)
            }
            Event::Hyperlink(event) => self.update_hyperlink(event, definitions),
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

impl State {
    fn update_attribute_input(&mut self, value: String) -> Outcome {
        let Some(editor) = &mut self.draft else {
            return Outcome::Error("No attribute editor is open.");
        };
        if editor.value != value {
            self.draft_undo
                .push(std::mem::replace(&mut editor.value, value));
        }
        Outcome::Changed
    }

    fn update_package_input(
        &mut self,
        attribute_id: AttributeId,
        value: String,
        definitions: &AttributeDefinitions,
    ) -> Outcome {
        if definitions.as_slice().iter().any(|definition| {
            definition.id == attribute_id && matches!(definition.kind, AttributeType::Hyperlink)
        }) {
            return Outcome::Error("Editing Hyperlink values is not yet supported.");
        }
        if definitions.as_slice().iter().any(|definition| {
            definition.id == attribute_id && matches!(definition.kind, AttributeType::Date { .. })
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
                return Outcome::Error("The package attribute fields are no longer available.");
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

    fn update_package_blur(
        &mut self,
        editor_id: AttributeId,
        attribute_id: AttributeId,
        definitions: &AttributeDefinitions,
    ) -> Outcome {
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

    fn update_open_hyperlink(
        &mut self,
        attribute_id: AttributeId,
        definitions: &AttributeDefinitions,
    ) -> Outcome {
        let Some(index) = definitions.as_slice().iter().position(|definition| {
            definition.id == attribute_id && matches!(definition.kind, AttributeType::Hyperlink)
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

    fn update_hyperlink(
        &mut self,
        event: stdwidget_hyperlink_editor::Event,
        definitions: &AttributeDefinitions,
    ) -> Outcome {
        let Some(child) = &mut self.hyperlink else {
            return Outcome::Unchanged;
        };
        match child.state.update(event) {
            stdwidget_hyperlink_editor::Outcome::None => Outcome::Unchanged,
            stdwidget_hyperlink_editor::Outcome::Focus(field) => Outcome::HyperlinkFocus(field),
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
                    definition.id == id && matches!(definition.kind, AttributeType::Hyperlink)
                }) else {
                    return Outcome::Error("The Hyperlink attribute is no longer available.");
                };
                let Some(AttributeEditor {
                    target: AttributeTarget::Package { values, .. },
                    ..
                }) = &mut self.draft
                else {
                    return Outcome::Error("The package editor is not available.");
                };
                if values.len() != definitions.as_slice().len() {
                    return Outcome::Error("The package attribute fields are no longer available.");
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
}
