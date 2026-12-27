//! Coordinates value-editor drafts, project commits, selection, and focus.

use super::{Message, Workspace, WorkspaceState};
use crate::model::{AttributeId, AttributeType, HierarchyCode, WorkPackageId};
use crate::ui::components::stdwidget_value_editor::{
    AttributeEditor, AttributeTarget, Event, KeyAction, Outcome, State, ValueEditor,
};
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use crate::ui::{FocusTarget, MenuId};
use iced::{Task, keyboard};

impl WorkspaceState {
    /// Resolves a stable package ID and opens its value editor.
    pub(in crate::app) fn edit_package_by_id(&mut self, id: WorkPackageId) -> Task<Message> {
        // A double-click publishes CardPressed before EditPackage. The modal
        // can consume its release, so editing must end the pending hold now.
        self.org_chart_pressed = None;
        match self.package_code(id) {
            Some(code) => self.edit_package(code),
            None => Task::none(),
        }
    }

    /// Resolves a package ID to its current hierarchy code or reports a stale ID.
    pub(in crate::app) fn package_code(&mut self, id: WorkPackageId) -> Option<HierarchyCode> {
        let code = self.project.wbs.as_ref().and_then(|wbs| {
            wbs.iter()
                .find(|node| node.content.id() == id)
                .map(|node| node.content.hierarchy_code.clone())
        });
        if code.is_none() {
            self.attribute_error = Some("The work package is no longer available.".to_owned());
        }
        code
    }

    /// Resolves stable package and attribute IDs to the current cell address.
    pub(in crate::app) fn cell_address(
        &mut self,
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    ) -> Option<(HierarchyCode, String)> {
        let code = self.package_code(package_id)?;
        let name = self
            .project
            .definitions
            .as_slice()
            .iter()
            .find(|definition| definition.id == attribute_id)
            .map(|definition| definition.name.clone());
        match name {
            Some(name) => Some((code, name)),
            None => {
                self.attribute_error = Some("The attribute is no longer available.".to_owned());
                None
            }
        }
    }

    /// Opens a package editor populated with localized attribute values.
    pub(in crate::app) fn edit_package(&mut self, code: HierarchyCode) -> Task<Message> {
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
                if matches!(definition.kind, AttributeType::Date { .. }) {
                    return Ok(value);
                }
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

    /// Commits any different inline draft before selecting a cell.
    pub(in crate::app) fn select_attribute(
        &mut self,
        code: HierarchyCode,
        name: String,
    ) -> Task<Message> {
        if let Some(editor) = &self.value_editor.draft {
            match &editor.target {
                AttributeTarget::Existing {
                    code: current,
                    name: field,
                } if *current == code && *field == name => return Task::none(),
                AttributeTarget::Existing { .. } => {
                    if !self.commit_attribute() {
                        return iced::widget::operation::focus(
                            crate::ui::ATTRIBUTE_EDITOR_INPUT_ID,
                        );
                    }
                }
                _ => return Task::none(),
            }
        }
        self.edit_attribute(code, name)
    }

    /// Checks whether the given cell is the active inline editor.
    pub(in crate::app) fn editing_attribute(&self, code: &HierarchyCode, name: &str) -> bool {
        matches!(&self.value_editor.draft, Some(AttributeEditor {
            target: AttributeTarget::Existing { code: current, name: field }, ..
        }) if current == code && field == name)
    }

    /// Starts an inline editor for the requested attribute.
    pub(in crate::app) fn edit_attribute(
        &mut self,
        code: HierarchyCode,
        name: String,
    ) -> Task<Message> {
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
        if matches!(definition.kind, AttributeType::Date { .. }) {
            self.attribute_error = Some(format!(
                "Editing Date attribute '{name}' is not yet supported."
            ));
            return Task::none();
        }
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

    /// Delegates an editor event and handles its workspace outcome.
    pub(in crate::app) fn update_value_editor(&mut self, event: Event) -> Task<Message> {
        match self.value_editor.update(event, &self.project.definitions) {
            Outcome::Changed => {
                self.attribute_error = None;
                Task::none()
            }
            Outcome::ValidationChanged | Outcome::Unchanged => Task::none(),
            Outcome::Save => self.save_attribute_on_enter(),
            Outcome::Cancel => {
                if self.modal_editor_open() {
                    self.dialog_feedback = Some("Work-package changes cancelled.");
                }
                self.close_attribute_editor();
                Task::none()
            }
            Outcome::Error(error) => {
                self.attribute_error = Some(error.to_owned());
                Task::none()
            }
        }
    }

    /// Commits the active editor and returns a focus task on success.
    pub(in crate::app) fn save_attribute(&mut self) -> Task<Message> {
        if self.commit_attribute() {
            iced::widget::operation::focus("no-active-input")
        } else {
            Task::none()
        }
    }

    /// Saves an Enter submission, inserting after a valid final non-root row.
    pub(in crate::app) fn save_attribute_on_enter(&mut self) -> Task<Message> {
        let Some(code) = self.final_non_root_inline_code() else {
            return self.save_attribute();
        };
        let previous_selection = self.table.selected.replace(code);
        let task = self.insert_row(super::RowInsertion::SiblingAfter);
        if self.value_editor.draft.is_some() {
            self.table.selected = previous_selection;
        }
        task
    }

    fn final_non_root_inline_code(&self) -> Option<HierarchyCode> {
        let Some(AttributeEditor {
            target: AttributeTarget::Existing { code, .. },
            ..
        }) = &self.value_editor.draft
        else {
            return None;
        };
        (self.project.wbs.as_ref().is_some_and(|wbs| {
            wbs.parent(code).is_some()
                && wbs
                    .iter()
                    .last()
                    .is_some_and(|node| &node.content.hierarchy_code == code)
        }))
        .then(|| code.clone())
    }

    /// Commits and closes the active editor, retaining its draft on error.
    pub(in crate::app) fn commit_attribute(&mut self) -> bool {
        if let Err(error) = self
            .value_editor
            .validate_package(&self.project.definitions)
        {
            self.attribute_error = Some(error.to_owned());
            return false;
        }
        match Workspace::save_attribute(self) {
            Ok(()) => {
                if self.modal_editor_open() {
                    self.dialog_feedback = Some("Work package saved.");
                }
                self.close_attribute_editor();
                true
            }
            Err(error) => {
                self.attribute_error = Some(error);
                false
            }
        }
    }

    /// Interprets editor keyboard actions and returns any focus or save task.
    pub(in crate::app) fn editor_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Task<Message> {
        match self.value_editor.key_action(&key, modifiers) {
            Some(KeyAction::Cancel) => {
                if self.modal_editor_open() {
                    self.dialog_feedback = Some("Work-package changes cancelled.");
                }
                self.close_attribute_editor();
                Task::none()
            }
            Some(KeyAction::Save) => self.save_attribute_on_enter(),
            Some(KeyAction::TabInline(reverse)) => self.tab_between_cells(reverse),
            Some(KeyAction::TabModal(reverse)) => {
                crate::ui::components::stdwidget_dialog::move_focus(State::SCOPE, reverse)
                    .map(Message::ValueEditor)
            }
            None => Task::none(),
        }
    }

    /// Commits the current cell and moves to the adjacent visible cell.
    pub(in crate::app) fn tab_between_cells(&mut self, reverse: bool) -> Task<Message> {
        let Some(AttributeEditor {
            target: AttributeTarget::Existing { code, name },
            ..
        }) = &self.value_editor.draft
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
            .filter(|definition| {
                definition.visible && !matches!(definition.kind, AttributeType::Date { .. })
            })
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
                return focus.chain(iced::widget::operation::focus(
                    crate::ui::ATTRIBUTE_EDITOR_INPUT_ID,
                ));
            }
            return focus;
        }
        let save = self.save_attribute();
        if self.value_editor.draft.is_some() {
            return save;
        }
        if reverse {
            save.chain(iced::widget::operation::focus_previous())
        } else {
            save.chain(iced::widget::operation::focus_next())
        }
    }

    /// Opens an editor and returns a task to focus its input.
    pub(in crate::app) fn open_attribute_editor(
        &mut self,
        editor: AttributeEditor,
    ) -> Task<Message> {
        let package = matches!(editor.target, AttributeTarget::Package { .. });
        self.set_attribute_editor(editor);
        if package {
            crate::ui::components::stdwidget_dialog::focus_first(State::SCOPE)
        } else {
            iced::widget::operation::focus(crate::ui::ATTRIBUTE_EDITOR_INPUT_ID)
        }
    }

    /// Installs a draft and synchronizes selection, menus, and platform focus.
    pub(in crate::app) fn set_attribute_editor(&mut self, editor: AttributeEditor) {
        if matches!(editor.target, AttributeTarget::Package { .. }) {
            self.dialog_feedback = None;
        }
        self.table.stop_resize();
        self.table.close_row_menu();
        if let AttributeTarget::Existing { code, .. } = &editor.target {
            self.table.selected = Some(code.clone());
        }
        self.shell.menu.open_menu = None;
        self.shell.menu.focused_target = None;
        self.attribute_error = None;
        self.value_editor.open(editor);
        (self.sync_focus)(self.shell);
        crate::startup::sync_attribute_editor(true);
    }

    /// Closes the draft and restores shell focus state.
    pub(in crate::app) fn close_attribute_editor(&mut self) {
        self.value_editor.close();
        self.attribute_error = None;
        crate::startup::sync_attribute_editor(false);
        self.shell.menu.focused_target = Some(FocusTarget::Menu(MenuId::File));
        (self.sync_focus)(self.shell);
    }

    /// Checks whether the active draft edits a single table cell.
    pub(in crate::app) fn inline_editor_open(&self) -> bool {
        matches!(
            self.value_editor
                .draft
                .as_ref()
                .map(|editor| &editor.target),
            Some(AttributeTarget::Existing { .. })
        )
    }

    /// Checks whether a package-level editor is active.
    pub(in crate::app) fn modal_editor_open(&self) -> bool {
        self.value_editor.draft.is_some() && !self.inline_editor_open()
    }

    /// Reports whether the active draft or committed project can be undone.
    pub(crate) fn can_undo(&self) -> bool {
        Workspace::can_undo(self)
    }

    /// Applies the appropriate undo and exposes any error to the workspace.
    pub(in crate::app) fn undo(&mut self) -> Task<Message> {
        match Workspace::undo(self) {
            Ok(true) => self.attribute_error = None,
            Ok(false) => {}
            Err(error) => self.attribute_error = Some(error),
        }
        Task::none()
    }
}
