use super::{App, AttributeEditor, AttributeTarget, Message};
use crate::model::{AttributeDefinitions, CellEdit, HierarchyCode, WorkBreakdownStructure};
use crate::ui::{FocusTarget, MenuId};
use crate::view::wbs_table::WbsTable;
use iced::{Task, keyboard};

impl App {
    pub(super) fn edit_package(&mut self, code: HierarchyCode) -> Task<Message> {
        let Some(wbs) = self.project.wbs.as_ref() else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let Some(node) = wbs.node(&code) else {
            self.attribute_error = Some(format!("Work package '{code}' does not exist."));
            return Task::none();
        };
        let values = wbs
            .definitions()
            .as_slice()
            .iter()
            .zip(wbs.ordered_values(&node.content))
            .map(|(definition, value)| {
                crate::ui::number_locale::display(&definition.kind, &value)
                    .map_err(|error| format!("'{}': {error}", definition.name))
            })
            .collect::<Result<Vec<_>, _>>();
        let values = match values {
            Ok(values) => values,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        self.open_attribute_editor(AttributeEditor {
            target: AttributeTarget::Package { code, values },
            value: String::new(),
        })
    }

    pub(super) fn update_package_input(&mut self, index: usize, value: String) -> Task<Message> {
        if let Some(AttributeEditor {
            target: AttributeTarget::Package { values, .. },
            ..
        }) = &mut self.attribute_editor
            && let Some(field) = values.get_mut(index)
        {
            *field = value;
            self.attribute_error = None;
        } else {
            self.attribute_error = Some("The package attribute field is not available.".to_owned());
        }
        Task::none()
    }

    pub(super) fn select_attribute(&mut self, code: HierarchyCode, name: String) -> Task<Message> {
        if let Some(editor) = &self.attribute_editor {
            match &editor.target {
                AttributeTarget::Existing {
                    code: current,
                    name: field,
                } if *current == code && *field == name => return Task::none(),
                AttributeTarget::Existing { .. } => {
                    let _ = self.save_attribute();
                    if self.attribute_editor.is_some() {
                        return iced::widget::operation::focus("attribute-editor");
                    }
                }
                _ => return Task::none(),
            }
        }
        self.edit_attribute(code, name)
    }

    pub(super) fn editing_attribute(&self, code: &HierarchyCode, name: &str) -> bool {
        matches!(&self.attribute_editor, Some(AttributeEditor {
            target: AttributeTarget::Existing { code: current, name: field }, ..
        }) if current == code && field == name)
    }

    pub(super) fn edit_attribute(&mut self, code: HierarchyCode, name: String) -> Task<Message> {
        let Some(wbs) = &self.project.wbs else {
            self.attribute_error =
                Some("Import a work breakdown before editing attributes.".to_owned());
            return Task::none();
        };
        let Some(value) = wbs.attribute(&code, &name) else {
            self.attribute_error = Some(format!(
                "Attribute '{name}' for work package '{code}' does not exist."
            ));
            return Task::none();
        };
        let Some(definition) = self
            .project
            .definitions
            .as_slice()
            .iter()
            .find(|definition| definition.name == name)
        else {
            self.attribute_error = Some(format!("Attribute '{name}' is no longer available."));
            return Task::none();
        };
        let value = match crate::ui::number_locale::display(&definition.kind, value) {
            Ok(value) => value,
            Err(error) => {
                self.attribute_error = Some(format!("'{name}': {error}"));
                return Task::none();
            }
        };
        self.set_attribute_editor(AttributeEditor {
            target: AttributeTarget::Existing { code, name },
            value,
        });
        Task::none()
    }

    pub(super) fn update_attribute_input(&mut self, value: String) -> Task<Message> {
        if let Some(editor) = &mut self.attribute_editor {
            if editor.value != value {
                self.draft_undo
                    .push(std::mem::replace(&mut editor.value, value));
            }
            self.attribute_error = None;
        } else {
            self.attribute_error = Some("No attribute editor is open.".to_owned());
        }
        Task::none()
    }

    pub(super) fn save_attribute(&mut self) -> Task<Message> {
        let Some(editor) = &self.attribute_editor else {
            self.attribute_error = Some("No attribute editor is open.".to_owned());
            return Task::none();
        };
        let editor = match canonical_editor(editor, &self.project.definitions) {
            Ok(editor) => editor,
            Err(error) => {
                self.attribute_error = Some(error);
                return Task::none();
            }
        };
        let Some(wbs) = &mut self.project.wbs else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let mut changes = editor_changes(&editor, wbs);
        let result = match &editor.target {
            AttributeTarget::Existing { code, name } => {
                wbs.set_attribute(code, name, editor.value.clone())
            }
            AttributeTarget::Package { code, values } => wbs.set_attributes(code, values.clone()),
        };
        match result {
            Ok(()) => {
                normalize_history_changes(&mut changes, wbs);
                self.project.undo_history.record(changes);
                self.close_attribute_editor();
                return iced::widget::operation::focus("no-active-input");
            }
            Err(error) => self.attribute_error = Some(error.to_string()),
        }
        Task::none()
    }

    pub(super) fn editor_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Task<Message> {
        if key == keyboard::Key::Named(keyboard::key::Named::Escape) {
            self.close_attribute_editor();
        } else if key == keyboard::Key::Named(keyboard::key::Named::Enter)
            && matches!(
                self.attribute_editor.as_ref().map(|editor| &editor.target),
                Some(AttributeTarget::Existing { .. })
            )
        {
            return self.save_attribute();
        } else if key == keyboard::Key::Named(keyboard::key::Named::Tab) {
            if self.inline_editor_open() {
                return self.tab_between_cells(modifiers.shift());
            }
            return if modifiers.shift() {
                iced::widget::operation::focus_previous()
            } else {
                iced::widget::operation::focus_next()
            };
        }
        Task::none()
    }

    pub(super) fn tab_between_cells(&mut self, reverse: bool) -> Task<Message> {
        let Some(AttributeEditor {
            target: AttributeTarget::Existing { code, name },
            ..
        }) = &self.attribute_editor
        else {
            return Task::none();
        };
        let Some(wbs) = &self.project.wbs else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        let names: Vec<_> = wbs
            .definitions()
            .as_slice()
            .iter()
            .filter(|definition| definition.visible)
            .map(|definition| definition.name.clone())
            .collect();
        let cells = wbs
            .iter()
            .flat_map(|node| {
                names
                    .iter()
                    .map(move |name| (node.content.hierarchy_code.clone(), name.clone()))
            })
            .collect::<Vec<_>>();
        let Some(index) = cells
            .iter()
            .position(|(candidate, field)| candidate == code && field == name)
        else {
            self.attribute_error = Some("The edited cell is no longer available.".to_owned());
            return Task::none();
        };
        let next = if reverse {
            index.checked_sub(1)
        } else {
            index.checked_add(1).filter(|next| *next < cells.len())
        };
        if let Some((code, name)) = next.map(|index| cells[index].clone()) {
            let focus = self.select_attribute(code.clone(), name.clone());
            if self.editing_attribute(&code, &name) {
                return iced::widget::operation::focus("attribute-editor");
            }
            return focus;
        }
        let save = self.save_attribute();
        if self.attribute_editor.is_some() {
            return save;
        }
        if reverse {
            save.chain(iced::widget::operation::focus_previous())
        } else {
            save.chain(iced::widget::operation::focus_next())
        }
    }

    pub(super) fn open_attribute_editor(&mut self, editor: AttributeEditor) -> Task<Message> {
        self.set_attribute_editor(editor);
        iced::widget::operation::focus("attribute-editor")
    }

    pub(super) fn set_attribute_editor(&mut self, editor: AttributeEditor) {
        self.table.stop_resize();
        self.table.context_menu = None;
        if let AttributeTarget::Existing { code, .. } = &editor.target {
            self.table.selected = Some(code.clone());
        }
        self.shell.open_menu = None;
        self.shell.focused_target = None;
        self.attribute_error = None;
        self.draft_undo.clear();
        self.attribute_editor = Some(editor);
        (self.sync_focus)(self.shell);
        crate::startup::sync_attribute_editor(true);
    }

    pub(super) fn close_attribute_editor(&mut self) {
        self.attribute_editor = None;
        self.draft_undo.clear();
        self.attribute_error = None;
        crate::startup::sync_attribute_editor(false);
        self.shell.focused_target = Some(FocusTarget::Menu(MenuId::File));
        (self.sync_focus)(self.shell);
    }

    pub(super) fn inline_editor_open(&self) -> bool {
        matches!(
            self.attribute_editor.as_ref().map(|editor| &editor.target),
            Some(AttributeTarget::Existing { .. })
        )
    }

    pub(super) fn modal_editor_open(&self) -> bool {
        self.attribute_editor.is_some() && !self.inline_editor_open()
    }

    pub(crate) fn can_undo(&self) -> bool {
        if self.attribute_editor.is_some() {
            self.inline_editor_open() && !self.draft_undo.is_empty()
        } else {
            self.project.undo_history.can_undo()
        }
    }

    pub(super) fn undo(&mut self) -> Task<Message> {
        if let Some(editor) = &mut self.attribute_editor {
            if let Some(previous) = self.draft_undo.pop() {
                editor.value = previous;
                self.attribute_error = None;
            }
            return Task::none();
        }
        if !self.project.undo_history.can_undo() {
            return Task::none();
        }
        let Some(wbs) = &mut self.project.wbs else {
            self.attribute_error = Some("The work breakdown is no longer available.".to_owned());
            return Task::none();
        };
        match self.project.undo_history.undo(wbs) {
            Ok(_) => self.attribute_error = None,
            Err(error) => {
                self.attribute_error = Some(error.to_string());
            }
        }
        Task::none()
    }
}

pub(super) fn canonical_editor(
    editor: &AttributeEditor,
    definitions: &AttributeDefinitions,
) -> Result<AttributeEditor, String> {
    let mut editor = editor.clone();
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

pub(super) fn editor_changes(
    editor: &AttributeEditor,
    wbs: &WorkBreakdownStructure,
) -> Vec<CellEdit> {
    let (code, values) = match &editor.target {
        AttributeTarget::Existing { code, name } => {
            return wbs
                .definitions()
                .as_slice()
                .iter()
                .find(|definition| definition.name == *name)
                .and_then(|definition| {
                    wbs.attribute_by_id(code, definition.id)
                        .filter(|old| *old != editor.value)
                        .map(|old| {
                            vec![CellEdit {
                                code: code.clone(),
                                attribute_id: definition.id,
                                before: old.to_owned(),
                                after: editor.value.clone(),
                            }]
                        })
                })
                .unwrap_or_default();
        }

        AttributeTarget::Package { code, values } => (code, values),
    };
    wbs.definitions()
        .as_slice()
        .iter()
        .zip(values)
        .filter_map(|(definition, after)| {
            wbs.attribute_by_id(code, definition.id)
                .filter(|before| *before != after)
                .map(|before| CellEdit {
                    code: code.clone(),
                    attribute_id: definition.id,
                    before: before.to_owned(),
                    after: after.clone(),
                })
        })
        .collect()
}

pub(super) fn normalize_history_changes(changes: &mut Vec<CellEdit>, wbs: &WorkBreakdownStructure) {
    for edit in changes.iter_mut() {
        edit.after = wbs
            .attribute_by_id(&edit.code, edit.attribute_id)
            .expect("successfully saved attribute exists")
            .to_owned();
    }
    changes.retain(|edit| edit.before != edit.after);
}
