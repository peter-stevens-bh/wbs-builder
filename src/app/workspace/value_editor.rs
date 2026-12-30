//! Coordinates value-editor drafts, project commits, selection, and focus.

use super::{Message, Workspace, WorkspaceState};
use crate::model::{AttributeId, AttributeType, HierarchyCode, HyperlinkValue, WorkPackageId};
use crate::ui::components::stdwidget_hyperlink_editor;
use crate::ui::components::stdwidget_value_editor::{
    AttributeEditor, AttributeTarget, Event, KeyAction, Outcome, State, ValueEditor,
};
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use crate::ui::{FocusTarget, MenuId};
use iced::{Task, keyboard};

impl WorkspaceState {
    pub(in crate::app) fn select_for_context_menu(
        &mut self,
        package_id: WorkPackageId,
    ) -> (Task<Message>, bool) {
        let Some(code) = self.package_code(package_id) else {
            return (Task::none(), false);
        };
        let focus = self.select_table_row(package_id, None, false);
        let same_draft = self.value_editor.draft.as_ref().is_none_or(|editor| {
            matches!(&editor.target, AttributeTarget::Existing { code: draft, .. } if *draft == code)
        });
        let selected = self.table.selected.as_ref() == Some(&code);
        (focus, same_draft && selected)
    }

    /// Selects the target and opens its committed hyperlink without editing it.
    pub(in crate::app) fn open_committed_hyperlink(
        &mut self,
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    ) -> Task<Message> {
        let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
            return Task::none();
        };
        if !self
            .project
            .definitions
            .as_slice()
            .iter()
            .any(|definition| {
                definition.id == attribute_id && matches!(definition.kind, AttributeType::Hyperlink)
            })
        {
            self.attribute_error = Some("The hyperlink attribute is no longer available.".into());
            return Task::none();
        }
        let focus = self.select_table_row(package_id, Some(attribute_id), false);
        if self.value_editor.draft.is_some() || self.table.selected.as_ref() != Some(&code) {
            return focus;
        }
        self.launch_committed_hyperlink(&code, &name);
        focus
    }

    pub(in crate::app) fn open_menu_hyperlink(
        &mut self,
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    ) -> Task<Message> {
        let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
            return Task::none();
        };
        if !self
            .project
            .definitions
            .as_slice()
            .iter()
            .any(|definition| {
                definition.id == attribute_id && matches!(definition.kind, AttributeType::Hyperlink)
            })
        {
            self.attribute_error = Some("The hyperlink attribute is no longer available.".into());
            return Task::none();
        }
        let (focus, allowed) = self.select_for_context_menu(package_id);
        if allowed {
            self.launch_committed_hyperlink(&code, &name);
        }
        focus
    }

    fn launch_committed_hyperlink(&mut self, code: &HierarchyCode, name: &str) {
        let value = self
            .project
            .wbs
            .as_ref()
            .and_then(|wbs| wbs.attribute(code, name));
        let Some(value) = value else {
            self.attribute_error = Some("The hyperlink value is no longer available.".into());
            return;
        };
        let result = HyperlinkValue::decode(value)
            .and_then(|link| crate::startup::open_hyperlink(link.url()));
        self.attribute_error = result.err();
    }

    /// Resolves a stable package ID and opens its value editor.
    pub(in crate::app) fn edit_package_by_id(&mut self, id: WorkPackageId) -> Task<Message> {
        // A double-click publishes CardPressed before EditPackage. The modal
        // can consume its release, so editing must end the pending hold now.
        self.chart.cancel_press();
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
                if matches!(
                    definition.kind,
                    AttributeType::Date { .. } | AttributeType::Hyperlink
                ) {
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
        !self.value_editor.hyperlink_open()
            && matches!(&self.value_editor.draft, Some(AttributeEditor {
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
        if matches!(definition.kind, AttributeType::Hyperlink) {
            let value = match HyperlinkValue::decode(value) {
                Ok(value) => value,
                Err(error) => {
                    self.attribute_error = Some(format!("'{name}': {error}"));
                    return Task::none();
                }
            };
            let attribute_id = definition.id;
            let package_id = wbs
                .node(&code)
                .expect("attribute package exists")
                .content
                .id();
            let title = format!("Edit {name} — {code}");
            self.set_attribute_editor(AttributeEditor {
                target: AttributeTarget::Existing { code, name },
                value: value.encode(),
            });
            self.value_editor.open_direct_hyperlink(
                package_id,
                attribute_id,
                title,
                if self.shell.view_mode == crate::ui::ViewMode::Tree {
                    crate::view::org_chart::chart_hyperlink_scope_id(package_id, attribute_id)
                } else {
                    crate::ui::components::stdwidget_wbs_table::hyperlink_control_id(
                        package_id,
                        attribute_id,
                    )
                },
                &value,
            );
            return stdwidget_hyperlink_editor::focus_first()
                .map(Event::Hyperlink)
                .map(Message::ValueEditor);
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
                    self.set_dialog_feedback("Work-package changes cancelled.");
                }
                self.close_attribute_editor();
                Task::none()
            }
            Outcome::Error(error) => {
                if self.value_editor.hyperlink_open() {
                    self.value_editor.report_hyperlink_error(error);
                } else {
                    self.attribute_error = Some(error.to_owned());
                }
                Task::none()
            }
            Outcome::HyperlinkOpened => stdwidget_hyperlink_editor::focus_first()
                .map(Event::Hyperlink)
                .map(Message::ValueEditor),
            Outcome::HyperlinkClosed(id) => iced::widget::operation::focus(
                crate::ui::components::stdwidget_value_editor::package_hyperlink_id(id),
            ),
            Outcome::HyperlinkFocus(field) => stdwidget_hyperlink_editor::focus(field)
                .map(Event::Hyperlink)
                .map(Message::ValueEditor),
            Outcome::OpenHyperlink(url) => {
                if let Err(error) = crate::startup::open_hyperlink(&url) {
                    self.value_editor.report_hyperlink_error(&error);
                }
                Task::none()
            }
            Outcome::DirectHyperlinkCancelled(focus_id) => {
                self.close_attribute_editor();
                iced::widget::operation::focus(focus_id)
            }
            Outcome::DirectHyperlinkSave {
                package_id,
                attribute_id,
                original_value,
                focus_id,
                value,
            } => self.commit_direct_hyperlink(
                package_id,
                attribute_id,
                &original_value,
                focus_id,
                value,
            ),
        }
    }

    fn commit_direct_hyperlink(
        &mut self,
        package_id: WorkPackageId,
        attribute_id: AttributeId,
        original_value: &str,
        focus_id: String,
        value: HyperlinkValue,
    ) -> Task<Message> {
        let Some(AttributeEditor {
            target: AttributeTarget::Existing { code, name },
            ..
        }) = &self.value_editor.draft
        else {
            self.value_editor
                .report_hyperlink_error("The edited attribute is no longer available.");
            return Task::none();
        };
        let current = self.project.wbs.as_ref().and_then(|wbs| {
            let package = wbs.node(code)?;
            let definition = self
                .project
                .definitions
                .as_slice()
                .iter()
                .find(|definition| {
                    definition.id == attribute_id
                        && definition.name == *name
                        && matches!(definition.kind, AttributeType::Hyperlink)
                })?;
            (package.content.id() == package_id)
                .then(|| wbs.attribute_by_id(code, definition.id))
                .flatten()
        });
        if current != Some(original_value) {
            self.value_editor.report_hyperlink_error(
                "The work package or hyperlink changed while editing; cancel and reopen it.",
            );
            return Task::none();
        }
        self.value_editor
            .draft
            .as_mut()
            .expect("checked above")
            .value = value.encode();
        match Workspace::save_attribute(self) {
            Ok(()) => {
                self.close_attribute_editor();
                self.set_dialog_feedback("Hyperlink saved.");
                iced::widget::operation::focus(focus_id)
            }
            Err(error) => {
                self.value_editor.report_hyperlink_error(&error);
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
                    self.set_dialog_feedback("Work package saved.");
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
        if self.value_editor.hyperlink_open() {
            if matches!(
                key.as_ref(),
                keyboard::Key::Named(keyboard::key::Named::Escape)
            ) {
                return self.update_value_editor(Event::Hyperlink(
                    stdwidget_hyperlink_editor::Event::Cancel,
                ));
            }
            return crate::ui::components::stdwidget_dialog::navigation_direction(&key, modifiers)
                .map(|reverse| {
                    stdwidget_hyperlink_editor::move_focus(reverse)
                        .map(Event::Hyperlink)
                        .map(Message::ValueEditor)
                })
                .unwrap_or_else(Task::none);
        }
        match self.value_editor.key_action(&key, modifiers) {
            Some(KeyAction::Cancel) => {
                if self.modal_editor_open() {
                    self.set_dialog_feedback("Work-package changes cancelled.");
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
        !self.value_editor.hyperlink_open()
            && matches!(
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
