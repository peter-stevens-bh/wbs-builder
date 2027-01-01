//! Owns value drafts, validation state, and editor contracts.

use crate::model::{
    AttributeDefinition, AttributeDefinitions, AttributeId, HierarchyCode, HyperlinkValue,
    WorkPackageId,
};
use crate::ui::components::stdwidget_hyperlink_editor;
use iced::keyboard;
use std::collections::HashMap;

/// Events emitted by the value editor and its nested hyperlink dialog.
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

/// Owns the editable draft, its validation and undo state, and any child dialog.
#[derive(Default)]
pub(crate) struct State {
    pub(crate) draft: Option<AttributeEditor>,
    pub(super) draft_undo: Vec<String>,
    pub(super) package_validation: Option<PackageValidation>,
    pub(super) hyperlink: Option<HyperlinkDraft>,
}

pub(super) struct HyperlinkDraft {
    pub(super) attribute_id: AttributeId,
    pub(super) origin: HyperlinkOrigin,
    pub(super) state: stdwidget_hyperlink_editor::State,
}

pub(super) enum HyperlinkOrigin {
    Package {
        definition_ids: Vec<AttributeId>,
    },
    Direct {
        package_id: WorkPackageId,
        original_value: String,
        focus_id: String,
    },
}

pub(super) struct PackageValidation {
    pub(super) editor_id: AttributeId,
    pub(super) fields: HashMap<AttributeId, Option<String>>,
}

/// Reports draft changes and requests workspace-owned effects or commits.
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

pub(super) fn validate_package_value(
    definition: &AttributeDefinition,
    value: &str,
) -> Option<String> {
    crate::ui::number_locale::parse(&definition.kind, value)
        .and_then(|canonical| definition.validate_value(&canonical))
        .err()
}
