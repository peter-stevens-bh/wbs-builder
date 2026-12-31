//! Owns the attribute-definition editor's collection state, event routing, validation,
//! staged settings, and final Save/Cancel outcomes.

mod row;
mod settings_dialog;
mod view;

use self::row::DraftRow;
use self::settings_dialog::SettingsDialog;
#[cfg(test)]
use crate::model::CurrencyFormat;
#[cfg(test)]
use crate::model::DateSettings;
use crate::model::{
    AttributeDefinition, AttributeDefinitions, AttributeId, AttributeType, EmoticonOptionId,
    WorkBreakdownStructure,
};
use crate::ui::components::stdwidget_boolean_settings as boolean_settings;
use crate::ui::components::stdwidget_choice_settings as choice_settings;
use crate::ui::components::stdwidget_currency_settings as currency_settings;
use crate::ui::components::stdwidget_date_settings as date_settings;
use crate::ui::components::stdwidget_dialog;
#[cfg(test)]
use crate::ui::components::stdwidget_dialog::DialogAction;
use crate::ui::components::stdwidget_dialog::{HelpContent, HelpEvent};
use crate::ui::components::stdwidget_emoticon_settings as emoticon;
use crate::ui::components::stdwidget_integer_settings as integer_settings;
use crate::ui::components::stdwidget_number_settings as number_settings;
use crate::ui::components::stdwidget_text_settings as text_settings;
use crate::ui::number_locale::NumberLocale;
#[cfg(test)]
use currency_settings::{CurrencyChoice, CurrencyFormatChoice};
use iced::{Element, Task, keyboard};

/// Returns the widget ID used by an editable attribute-name field.
///
/// The ID is derived from the row's current display index. Focus is restored by
/// index after parent operations such as insert, reorder, and removal.
pub(crate) fn definition_input_id(index: usize) -> String {
    format!("definition-input-{index}")
}

/// Owned draft state for the attribute-definition editor.
///
/// Each row contains a complete [`AttributeDefinition`]. The original
/// definitions are retained only to compute removed IDs on Save; edits never
/// mutate the caller's collection. Child type-settings dialogs are staged back
/// into their row and committed to the application only when the editor emits
/// [`Outcome::Save`].
#[derive(Debug, Clone)]
pub(crate) struct State {
    original: AttributeDefinitions,
    rows: Vec<DraftRow>,
    selected: Option<usize>,
    menu: Option<usize>,
    confirming_removal: Option<usize>,
    active_settings: SettingsDialog,
    help_open: bool,
    drag: Option<usize>,
    locale: Result<NumberLocale, String>,
    emoticon_usage:
        std::collections::HashMap<AttributeId, std::collections::HashSet<EmoticonOptionId>>,
    notice: Option<&'static str>,
    pub(crate) error: Option<String>,
}

/// Messages emitted by the attribute editor and its table rows.
///
/// Collection-level messages are handled by this component. Type-specific
/// messages are forwarded to the active child settings component.
#[derive(Debug, Clone)]
pub(crate) enum Event {
    Select(usize),
    OpenMenu(usize),
    Move(bool),
    Insert,
    Remove,
    ConfirmRemove,
    CancelRemove,
    Name(usize, String),
    NameBlur(AttributeId),
    Visible(usize, bool),
    Kind(usize, AttributeType),
    Reorder(bool),
    DragStart(usize),
    Drop(usize),
    CancelDrag,
    OpenTypeSettings(usize),
    MoveFocus(bool),
    Help(HelpEvent),
    Settings(settings_dialog::SettingsMessage),
    #[cfg(test)]
    TextSettings(text_settings::Event),
    #[cfg(test)]
    IntegerSettings(integer_settings::Event),
    #[cfg(test)]
    BooleanSettings(boolean_settings::Event),
    #[cfg(test)]
    ChoiceSettings(choice_settings::Event),
    #[cfg(test)]
    NumberSettings(number_settings::Event),
    #[cfg(test)]
    CurrencySettings(currency_settings::Event),
    #[cfg(test)]
    DateSettings(date_settings::Event),
    #[cfg(test)]
    EmoticonSettings(emoticon::Event),
    Save,
    Cancel,
}

#[cfg(test)]
impl Event {
    /// Inspect actual adapter output; typed injection events are not envelopes.
    pub(crate) fn settings_event<T: 'static>(&self) -> Option<&T> {
        match self {
            Self::Settings(message) => message.event(),
            _ => None,
        }
    }
}

/// Result of handling an attribute-editor event.
///
/// Focus outcomes are consumed by the workspace and translated into Iced
/// operations. Save returns a complete replacement definition set plus removed
/// identities; Cancel intentionally returns no edited definitions.
pub(crate) enum Outcome {
    None,
    FocusName(usize),
    FocusControl(&'static str),
    MoveSettingsFocus(bool),
    MoveDefinitionsFocus(bool),
    MoveConfirmationFocus(bool),
    OpenConfirmation,
    Save(AttributeDefinitions, Vec<AttributeId>),
    Cancel,
}

/// Defines local definitions-editor event handling and save-error reporting.
pub(crate) trait DefinitionsEditor {
    /// Updates the draft in response to an editor event.
    fn update(&mut self, event: Event) -> Outcome;
    /// Maps a supported key press to a local editor event.
    fn key_event(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<Event>;
    /// Attaches a save error to the current draft.
    fn report_save_error(&mut self, error: String);
}

/// Checks whether a captured key should be forwarded to the definitions editor.
pub(crate) fn forwards_captured_key(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> bool {
    use keyboard::{Key, key::Named};
    (modifiers.control()
        && matches!(
            key.as_ref(),
            Key::Named(Named::ArrowUp | Named::ArrowDown | Named::Enter)
                | Key::Character("i" | "I" | "d" | "D")
        ))
        || matches!(
            key,
            Key::Named(Named::Tab | Named::F1 | Named::F2 | Named::F3 | Named::F4 | Named::F9)
        )
}

impl State {
    pub(crate) const SCOPE: &str = "definitions-dialog";
    pub(crate) const CONFIRM_SCOPE: &str = "confirm-removal-dialog";

    /// Creates a definitions draft using the system number locale.
    ///
    /// Existing definitions are cloned into row drafts. An empty collection
    /// starts with one unsaved Text row so the editor has an initial focus
    /// target.
    pub(crate) fn new(definitions: &AttributeDefinitions) -> Self {
        Self::with_locale(definitions, NumberLocale::system())
    }

    pub(crate) fn with_wbs(
        definitions: &AttributeDefinitions,
        wbs: Option<&WorkBreakdownStructure>,
    ) -> Self {
        let mut state = Self::new(definitions);
        state.emoticon_usage = emoticon::usage(definitions, wbs);
        state
    }

    fn with_locale(
        definitions: &AttributeDefinitions,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        let mut rows = definitions
            .as_slice()
            .iter()
            .cloned()
            .map(DraftRow::from_definition)
            .collect::<Vec<_>>();
        let selected = if rows.is_empty() {
            rows.push(DraftRow::empty_text());
            Some(0)
        } else {
            None
        };
        Self {
            original: definitions.clone(),
            rows,
            selected,
            menu: None,
            confirming_removal: None,
            active_settings: SettingsDialog::Closed,
            help_open: false,
            drag: None,
            locale,
            emoticon_usage: Default::default(),
            notice: None,
            error: None,
        }
    }

    fn help_content() -> Option<HelpContent> {
        Some(HelpContent::new(
            "Help: Attributes",
            vec![
                "Enter a Name for each attribute.".into(),
                "Choose Show and Type for each attribute.".into(),
                "Use Type settings for type-specific options.".into(),
            ],
        ))
    }

    /// Returns the row that should receive focus immediately after opening.
    ///
    /// This is `Some(0)` only when the editor supplied an initial empty draft;
    /// existing definitions do not steal focus from the editor actions.
    pub(crate) fn initial_focus_index(&self) -> Option<usize> {
        (self.original.as_slice().is_empty() && !self.rows.is_empty()).then_some(0)
    }

    /// Moves focus within the currently active type-settings dialog.
    pub(crate) fn move_settings_focus(&self, reverse: bool) -> Task<Event> {
        self.active_settings.move_focus(reverse)
    }

    #[cfg(test)]
    pub(crate) fn row_count(&self) -> usize {
        self.rows.len()
    }

    #[cfg(test)]
    pub(crate) fn name_error(&self, index: usize) -> Option<&str> {
        self.rows.get(index)?.name_error.as_deref()
    }

    #[cfg(test)]
    fn confirming_removal(&self) -> bool {
        self.confirming_removal.is_some()
    }

    fn refresh_name_errors(&mut self) {
        let mut counts = std::collections::HashMap::new();
        for row in &self.rows {
            *counts
                .entry(row.definition.name.trim().to_owned())
                .or_insert(0usize) += 1;
        }
        for row in &mut self.rows {
            let name = row.definition.name.trim();
            row.validate_name(counts[name] > 1);
        }
    }

    fn update_name_blur_handler(&mut self, key: AttributeId) -> Outcome {
        if let Some(row) = self.rows.iter_mut().find(|row| row.definition.id == key) {
            row.mark_name_touched();
            self.refresh_name_errors();
        }
        Outcome::None
    }

    fn update_settings_handler(&mut self, event: Event) -> Outcome {
        let Some((index, outcome)) = self.active_settings.update(event) else {
            return Outcome::None;
        };
        match outcome {
            stdwidget_dialog::DialogOutcome::None => Outcome::None,
            stdwidget_dialog::DialogOutcome::MoveFocus(reverse) => {
                Outcome::MoveSettingsFocus(reverse)
            }
            stdwidget_dialog::DialogOutcome::Cancel => self.finish_settings_cancel(index),
            stdwidget_dialog::DialogOutcome::Save(definition) => {
                self.finish_settings_save(index, definition)
            }
        }
    }

    fn finish_settings_cancel(&mut self, index: usize) -> Outcome {
        self.active_settings.close();
        self.notice = Some("Settings cancelled; previous settings retained.");
        Outcome::FocusName(index)
    }

    fn finish_settings_save(&mut self, index: usize, definition: AttributeDefinition) -> Outcome {
        self.rows[index].definition = definition;
        self.active_settings.close();
        self.error = None;
        self.notice = Some("Settings staged. Save Attributes to apply them.");
        Outcome::FocusName(index)
    }

    fn update_select_handler(&mut self, index: usize) -> Outcome {
        if index < self.rows.len() {
            self.selected = Some(index);
            self.menu = None;
        }
        Outcome::None
    }

    fn update_open_menu_handler(&mut self, index: usize) -> Outcome {
        if index < self.rows.len() {
            self.selected = Some(index);
            self.menu = Some(index);
        }
        Outcome::None
    }

    fn update_move_handler(&mut self, reverse: bool) -> Outcome {
        if self.rows.is_empty() {
            return Outcome::None;
        }
        let index = match self.selected {
            Some(index) if reverse => index.checked_sub(1).unwrap_or(self.rows.len() - 1),
            Some(index) => (index + 1) % self.rows.len(),
            None if reverse => self.rows.len() - 1,
            None => 0,
        };
        self.selected = Some(index);
        self.menu = None;
        Outcome::FocusName(index)
    }

    fn update_insert_handler(&mut self) -> Outcome {
        let index = self.selected.map_or(self.rows.len(), |index| index + 1);
        self.rows.insert(index, DraftRow::empty_text());
        self.selected = Some(index);
        self.menu = None;
        self.error = None;
        Outcome::FocusName(index)
    }

    fn update_remove_handler(&mut self) -> Outcome {
        let Some(index) = self.selected else {
            return Outcome::None;
        };
        self.confirming_removal = Some(index);
        self.menu = None;
        Outcome::OpenConfirmation
    }

    fn update_move_focus_handler(&mut self, reverse: bool) -> Outcome {
        if self.confirming_removal.is_some() {
            Outcome::MoveConfirmationFocus(reverse)
        } else {
            Outcome::MoveDefinitionsFocus(reverse)
        }
    }

    fn update_confirm_remove_handler(&mut self) -> Outcome {
        let Some(index) = self.confirming_removal else {
            return Outcome::None;
        };
        self.rows.remove(index);
        self.refresh_name_errors();
        self.confirming_removal = None;
        self.error = None;
        self.notice = Some("Removal staged. Save Attributes to apply it.");
        self.selected = if self.rows.is_empty() {
            None
        } else {
            Some(index.min(self.rows.len() - 1))
        };
        self.selected.map_or(Outcome::None, Outcome::FocusName)
    }

    fn update_cancel_remove_handler(&mut self) -> Outcome {
        let Some(index) = self.confirming_removal.take() else {
            return Outcome::None;
        };
        self.notice = Some("Removal cancelled.");
        Outcome::FocusName(index)
    }

    fn update_name_handler(&mut self, index: usize, name: String) -> Outcome {
        if index < self.rows.len() {
            self.rows[index].definition.name = name;
            self.selected = Some(index);
            self.error = None;
            self.refresh_name_errors();
        }
        Outcome::None
    }

    fn update_visible_handler(&mut self, index: usize, visible: bool) -> Outcome {
        if index < self.rows.len() {
            self.rows[index].definition.visible = visible;
            self.selected = Some(index);
            self.menu = None;
            self.error = None;
        }
        Outcome::None
    }

    fn update_kind_handler(&mut self, index: usize, kind: AttributeType) -> Outcome {
        if index >= self.rows.len() {
            return Outcome::None;
        }
        if matches!(kind, AttributeType::Hyperlink)
            && self.original.as_slice().iter().any(|old| {
                old.id == self.rows[index].definition.id
                    && !matches!(old.kind, AttributeType::Hyperlink)
            })
        {
            self.selected = Some(index);
            self.error =
                Some("Converting an existing attribute to Hyperlink is not supported.".into());
            return Outcome::None;
        }
        if !emoticon::retains_existing_settings(&self.rows[index].definition.kind, &kind) {
            let kind = if matches!(kind, AttributeType::Emoticon { .. }) {
                emoticon::initial_kind()
            } else {
                kind
            };
            self.rows[index].definition.change_type(kind);
        }
        self.selected = Some(index);
        self.error = None;
        Outcome::None
    }

    fn update_reorder_handler(&mut self, up: bool) -> Outcome {
        let Some(from) = self.selected else {
            return Outcome::None;
        };
        let to = if up {
            from.checked_sub(1)
        } else {
            (from + 1 < self.rows.len()).then_some(from + 1)
        };
        let Some(to) = to else {
            return Outcome::None;
        };
        self.rows.swap(from, to);
        self.selected = Some(to);
        self.menu = None;
        Outcome::FocusName(to)
    }

    fn update_drag_start_handler(&mut self, index: usize) -> Outcome {
        if index < self.rows.len() {
            self.drag = Some(index);
            self.selected = Some(index);
            self.menu = None;
        }
        Outcome::None
    }

    fn update_drop_handler(&mut self, to: usize) -> Outcome {
        if to < self.rows.len()
            && let Some(from) = self.drag.take()
        {
            let item = self.rows.remove(from);
            self.rows.insert(to, item);
            self.selected = Some(to);
        }
        Outcome::None
    }

    fn update_cancel_drag_handler(&mut self) -> Outcome {
        self.drag = None;
        Outcome::None
    }

    fn update_open_type_settings_handler(&mut self, index: usize) -> Outcome {
        let Some(row) = self.rows.get(index) else {
            return Outcome::None;
        };
        let focus = match &row.definition.kind {
            AttributeType::Integer { .. } => {
                self.active_settings = SettingsDialog::component(
                    index,
                    integer_settings::State::new(row.definition.clone()),
                );
                integer_settings::MINIMUM_INPUT_ID
            }
            AttributeType::YesNo => {
                self.active_settings = SettingsDialog::component(
                    index,
                    boolean_settings::State::new(row.definition.clone()),
                );
                boolean_settings::DEFAULT_INPUT_ID
            }
            AttributeType::Choice { .. } => {
                self.active_settings = SettingsDialog::component(
                    index,
                    choice_settings::State::new(row.definition.clone()),
                );
                choice_settings::CHOICES_INPUT_ID
            }
            AttributeType::Number { .. } => {
                self.active_settings = SettingsDialog::component(
                    index,
                    number_settings::State::new(row.definition.clone(), self.locale.clone()),
                );
                number_settings::PRECISION_INPUT_ID
            }
            AttributeType::Currency { .. } => {
                self.active_settings = SettingsDialog::component(
                    index,
                    currency_settings::State::new(row.definition.clone(), self.locale.clone()),
                );
                currency_settings::CURRENCY_INPUT_ID
            }
            AttributeType::Date { .. } => {
                self.active_settings = SettingsDialog::component(
                    index,
                    date_settings::State::new(row.definition.clone()),
                );
                date_settings::FORMAT_INPUT_ID
            }
            AttributeType::Text { .. } => {
                self.active_settings = SettingsDialog::component(
                    index,
                    text_settings::State::new(row.definition.clone()),
                );
                text_settings::MINIMUM_INPUT_ID
            }
            AttributeType::Emoticon { .. } => {
                let used = self
                    .emoticon_usage
                    .get(&row.definition.id)
                    .cloned()
                    .unwrap_or_default();
                self.active_settings = SettingsDialog::component(
                    index,
                    emoticon::State::new(row.definition.clone(), used),
                );
                emoticon::FIRST_PICKER_ID
            }
            AttributeType::Hyperlink => {
                self.error = Some("Hyperlink attributes have no configurable settings.".into());
                return Outcome::None;
            }
        };
        self.selected = Some(index);
        self.menu = None;
        Outcome::FocusControl(focus)
    }

    fn update_save_handler(&mut self) -> Outcome {
        for row in &mut self.rows {
            row.name_touched = true;
        }
        self.refresh_name_errors();
        if let Some(index) = self.rows.iter().position(|row| row.name_error.is_some()) {
            return Outcome::FocusName(index);
        }
        let mut definitions_to_save = Vec::with_capacity(self.rows.len());
        for row in &self.rows {
            let default_value = if matches!(&row.definition.kind, AttributeType::Text { .. }) {
                String::new()
            } else {
                match row
                    .definition
                    .normalize_value(&row.definition.default_value)
                {
                    Ok(default_value) => default_value,
                    Err(error) => {
                        self.error = Some(format!("'{}' default: {error}", row.definition.name));
                        return Outcome::None;
                    }
                }
            };
            let mut definition = row.definition.clone();
            definition.default_value = default_value;
            if let Err(error) = definition.validate_value(&definition.default_value) {
                self.error = Some(format!("'{}' default: {error}", definition.name));
                return Outcome::None;
            }
            definitions_to_save.push(definition);
        }
        let removed = self
            .original
            .as_slice()
            .iter()
            .filter(|definition| {
                !self
                    .rows
                    .iter()
                    .any(|row| row.definition.id == definition.id)
            })
            .map(|definition| definition.id)
            .collect();
        let mut definitions = AttributeDefinitions::default();
        if let Err(error) = definitions.replace_all(definitions_to_save) {
            self.error = Some(error.to_string());
            return Outcome::None;
        }
        Outcome::Save(definitions, removed)
    }

    fn update_cancel_handler(&mut self) -> Outcome {
        if !matches!(self.active_settings, SettingsDialog::Closed) {
            self.update_settings_handler(Event::Cancel)
        } else if self.confirming_removal.is_some() {
            self.update_cancel_remove_handler()
        } else {
            Outcome::Cancel
        }
    }
}

impl DefinitionsEditor for State {
    fn key_event(&self, key: &keyboard::Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        use keyboard::{Key, key::Named};
        if !matches!(&self.active_settings, SettingsDialog::Closed) {
            return self.active_settings.key_event(key, modifiers);
        }
        if self.confirming_removal.is_some() {
            return match key.as_ref() {
                Key::Named(Named::Escape) => Some(Event::CancelRemove),
                _ => stdwidget_dialog::navigation_direction(key, modifiers).map(Event::MoveFocus),
            };
        }
        match key.as_ref() {
            Key::Named(Named::F1) if Self::help_content().is_some() => {
                Some(Event::Help(HelpEvent::Open))
            }
            Key::Named(Named::Escape) if self.help_open => Some(Event::Help(HelpEvent::Dismiss)),
            Key::Named(Named::Escape) => Some(Event::Cancel),
            Key::Named(Named::ArrowUp) if modifiers.control() && modifiers.shift() => {
                Some(Event::Reorder(true))
            }
            Key::Named(Named::ArrowDown) if modifiers.control() && modifiers.shift() => {
                Some(Event::Reorder(false))
            }
            Key::Named(Named::ArrowUp) if modifiers.control() => Some(Event::Move(true)),
            Key::Named(Named::ArrowDown) if modifiers.control() => Some(Event::Move(false)),
            Key::Character("i" | "I") if modifiers.control() => Some(Event::Insert),
            Key::Character("d" | "D") if modifiers.control() => Some(Event::Remove),
            Key::Named(Named::F4) => Some(Event::Remove),
            Key::Named(Named::F3) => self.selected.map(Event::OpenTypeSettings),
            Key::Named(Named::F2) => Some(Event::Insert),
            Key::Named(Named::Enter) if modifiers.control() => Some(Event::Save),
            Key::Named(Named::F9) => Some(Event::Save),
            _ => stdwidget_dialog::navigation_direction(key, modifiers).map(Event::MoveFocus),
        }
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }

    fn update(&mut self, event: Event) -> Outcome {
        #[cfg(test)]
        let injected_settings_event = matches!(
            event,
            Event::TextSettings(_)
                | Event::EmoticonSettings(_)
                | Event::IntegerSettings(_)
                | Event::BooleanSettings(_)
                | Event::ChoiceSettings(_)
                | Event::NumberSettings(_)
                | Event::CurrencySettings(_)
                | Event::DateSettings(_)
        );
        #[cfg(not(test))]
        let injected_settings_event = false;
        if !matches!(self.active_settings, SettingsDialog::Closed)
            && !injected_settings_event
            && !matches!(
                event,
                Event::NameBlur(_) | Event::Cancel | Event::Settings(_)
            )
        {
            return Outcome::None;
        }
        if self.confirming_removal.is_some()
            && !matches!(
                event,
                Event::NameBlur(_)
                    | Event::MoveFocus(_)
                    | Event::ConfirmRemove
                    | Event::CancelRemove
                    | Event::Cancel
            )
        {
            return Outcome::None;
        }
        match event {
            Event::Help(event) => {
                match event {
                    HelpEvent::Toggle => self.help_open = !self.help_open,
                    HelpEvent::Open => self.help_open = true,
                    HelpEvent::Dismiss => self.help_open = false,
                }
                Outcome::None
            }
            Event::NameBlur(key) => self.update_name_blur_handler(key),
            #[cfg(test)]
            event @ (Event::TextSettings(_)
            | Event::EmoticonSettings(_)
            | Event::IntegerSettings(_)
            | Event::BooleanSettings(_)
            | Event::ChoiceSettings(_)
            | Event::NumberSettings(_)
            | Event::CurrencySettings(_)
            | Event::DateSettings(_)) => self.update_settings_handler(event),
            event @ Event::Settings(_) => self.update_settings_handler(event),
            Event::MoveFocus(reverse) => self.update_move_focus_handler(reverse),
            Event::ConfirmRemove => self.update_confirm_remove_handler(),
            Event::CancelRemove => self.update_cancel_remove_handler(),
            Event::Select(index) => self.update_select_handler(index),
            Event::OpenMenu(index) => self.update_open_menu_handler(index),
            Event::Move(reverse) => self.update_move_handler(reverse),
            Event::Insert => self.update_insert_handler(),
            Event::Remove => self.update_remove_handler(),
            Event::Name(index, name) => self.update_name_handler(index, name),
            Event::Visible(index, visible) => self.update_visible_handler(index, visible),
            Event::Kind(index, kind) => self.update_kind_handler(index, kind),
            Event::Reorder(up) => self.update_reorder_handler(up),
            Event::DragStart(index) => self.update_drag_start_handler(index),
            Event::Drop(index) => self.update_drop_handler(index),
            Event::CancelDrag => self.update_cancel_drag_handler(),
            Event::OpenTypeSettings(index) => self.update_open_type_settings_handler(index),
            Event::Save => self.update_save_handler(),
            Event::Cancel => self.update_cancel_handler(),
        }
    }
}

/// Borrows an editor state to construct its Iced view.
///
/// The view delegates composition to the private `view` module and emits
/// [`Event`] values only; it never mutates the state.
pub(crate) struct AttributeEditorView<'a> {
    state: &'a State,
}

impl<'a> AttributeEditorView<'a> {
    /// Creates a view of the current definitions draft.
    pub(crate) fn new(state: &'a State) -> Self {
        Self { state }
    }

    /// Builds the definitions editor panel and its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        view::panel(self.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hyperlink_can_be_selected_only_for_new_definitions() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Existing").unwrap();
        let mut saved = State::new(&definitions);
        saved.update(Event::Kind(0, AttributeType::Hyperlink));
        assert!(matches!(
            saved.rows[0].definition.kind,
            AttributeType::Text { .. }
        ));
        assert!(saved.error.as_deref().unwrap().contains("not supported"));

        let mut new = State::new(&AttributeDefinitions::default());
        new.update(Event::Name(0, "Docs".into()));
        new.update(Event::Kind(0, AttributeType::Hyperlink));
        assert_eq!(new.rows[0].definition.kind, AttributeType::Hyperlink);
        assert!(new.rows[0].definition.default_value.is_empty());
        assert!(matches!(new.update(Event::Save), Outcome::Save(_, _)));
    }

    #[test]
    fn emoticon_is_available_in_type_selector() {
        assert!(
            AttributeType::all()
                .iter()
                .any(|kind| matches!(kind, AttributeType::Emoticon { .. }))
        );
    }

    #[test]
    fn reselecting_emoticon_preserves_its_options_and_default() {
        use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId};
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Status").unwrap();
        let id = EmoticonOptionId::new();
        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id,
                    emoticon: EMOTICON_PALETTE[0].into(),
                    description: "Blocked".into(),
                }],
                Some(id),
            )
            .unwrap();
        let mut draft = State::new(&definitions);
        let original = draft.rows[0].definition.clone();
        draft.update(Event::Kind(0, AttributeType::Emoticon { options: vec![] }));
        assert_eq!(draft.rows[0].definition, original);
    }

    #[test]
    fn emoticon_settings_cancel_keeps_existing_draft_unchanged() {
        use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId};

        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Status").unwrap();
        definitions.insert_text(1, "Notes").unwrap();
        let option_id = EmoticonOptionId::new();
        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id: option_id,
                    emoticon: EMOTICON_PALETTE[0].into(),
                    description: "Blocked".into(),
                }],
                Some(option_id),
            )
            .unwrap();
        let original = definitions.clone();
        let mut state = State::new(&definitions);
        state.update(Event::Name(1, "Draft notes".into()));
        state.notice = Some("Settings staged. Save Attributes to apply them.");
        let draft = state
            .rows
            .iter()
            .map(|row| row.definition.clone())
            .collect::<Vec<_>>();

        assert!(matches!(
            state.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl(emoticon::FIRST_PICKER_ID)
        ));
        state.update(Event::EmoticonSettings(emoticon::Event::Description(
            option_id,
            "Changed".into(),
        )));
        assert!(matches!(state.update(Event::Cancel), Outcome::FocusName(0)));
        assert!(matches!(state.active_settings, SettingsDialog::Closed));
        assert_eq!(
            state
                .rows
                .iter()
                .map(|row| row.definition.clone())
                .collect::<Vec<_>>(),
            draft
        );
        assert_eq!(definitions, original);
        assert!(matches!(
            state.update(Event::OpenTypeSettings(1)),
            Outcome::FocusControl(text_settings::MINIMUM_INPUT_ID)
        ));
    }

    #[test]
    fn active_settings_blocks_other_dialogs_and_preserves_its_draft() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Flag").unwrap();
        definitions.insert_text(1, "Count").unwrap();
        let mut state = State::new(&definitions);
        state.update(Event::Kind(0, AttributeType::yes_no()));
        state.update(Event::Kind(1, AttributeType::integer()));
        state.update(Event::OpenTypeSettings(0));
        state.update(Event::BooleanSettings(boolean_settings::Event::Default(
            "Yes".into(),
        )));

        assert!(matches!(
            state.update(Event::OpenTypeSettings(1)),
            Outcome::None
        ));
        assert!(matches!(
            state.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::None
        ));
        assert!(
            state
                .active_settings
                .state::<boolean_settings::State>()
                .is_some()
        );
        assert_eq!(state.active_settings.index(), Some(0));
        assert!(matches!(
            state.update(Event::BooleanSettings(boolean_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(state.rows[0].definition.default_value, "Yes");
        assert!(matches!(state.active_settings, SettingsDialog::Closed));
        assert_eq!(state.active_settings.index(), None);
        assert!(matches!(
            state.update(Event::OpenTypeSettings(1)),
            Outcome::FocusControl(integer_settings::MINIMUM_INPUT_ID)
        ));
        assert!(
            state
                .active_settings
                .state::<integer_settings::State>()
                .is_some()
        );
        assert_eq!(state.active_settings.index(), Some(1));
    }

    #[test]
    fn empty_definitions_create_one_untouched_text_draft_focused_at_zero() {
        let definitions = AttributeDefinitions::default();
        let state = State::with_locale(&definitions, NumberLocale::new("en-US"));

        assert_eq!(state.rows.len(), 1);
        assert_eq!(state.selected, Some(0));
        let row = &state.rows[0];
        assert_eq!(row.definition.name, "");
        assert!(!row.name_touched);
        assert_eq!(row.name_error, None);
        assert!(row.definition.visible);
        assert_eq!(row.kind(), AttributeType::text());
        assert_eq!(state.initial_focus_index(), Some(0));
        assert!(definitions.as_slice().is_empty());
    }

    #[test]
    fn saved_definitions_create_only_saved_rows_without_initial_focus() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "First").unwrap();
        definitions.insert_text(1, "Second").unwrap();

        let state = State::new(&definitions);

        assert_eq!(state.rows.len(), 2);
        assert_eq!(state.selected, None);
        assert_eq!(state.initial_focus_index(), None);
        assert!(state.rows.iter().all(|row| {
            definitions
                .as_slice()
                .iter()
                .any(|definition| definition.id == row.definition.id)
        }));
    }

    #[test]
    fn editor_keeps_hidden_settings_canonical_until_the_child_opens() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        definitions
            .set_number_settings(0, 2, Some("-1.50".parse().unwrap()), None, "1.24".into())
            .unwrap();

        let mut state = State::with_locale(&definitions, Err("locale unavailable".into()));

        assert_eq!(state.error, None);
        assert_eq!(state.rows[0].definition, definitions.as_slice()[0]);
        assert!(matches!(
            state.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl(number_settings::PRECISION_INPUT_ID)
        ));
        assert!(
            state
                .active_settings
                .state::<number_settings::State>()
                .is_some()
        );
    }

    #[test]
    fn empty_draft_save_validates_blur_and_save_without_mutating_originals() {
        let definitions = AttributeDefinitions::default();
        let mut state = State::new(&definitions);

        let key = state.rows[0].definition.id;
        state.update(Event::NameBlur(key));
        assert_eq!(
            state.rows[0].name_error.as_deref(),
            Some("Attribute name cannot be empty.")
        );
        assert!(matches!(state.update(Event::Save), Outcome::FocusName(0)));
        assert_eq!(state.rows.len(), 1);
        assert!(definitions.as_slice().is_empty());

        state.update(Event::Name(0, "Description".into()));
        assert_eq!(state.rows[0].name_error, None);
        let Outcome::Save(saved, removed) = state.update(Event::Save) else {
            panic!("named Text draft should save");
        };
        assert!(removed.is_empty());
        assert_eq!(saved.as_slice().len(), 1);
        assert_eq!(saved.as_slice()[0].name, "Description");
        assert!(matches!(
            saved.as_slice()[0].kind,
            AttributeType::Text { .. }
        ));
        assert!(matches!(state.update(Event::Cancel), Outcome::Cancel));
        assert!(definitions.as_slice().is_empty());
    }

    #[test]
    fn normal_insert_reuses_empty_text_defaults_and_creates_one_row() {
        let definitions = AttributeDefinitions::default();
        let mut state = State::new(&definitions);
        let inserted = state.rows.len();

        assert!(matches!(state.update(Event::Insert), Outcome::FocusName(1)));
        assert_eq!(state.rows.len(), inserted + 1);
        let row = &state.rows[1];
        assert_eq!(row.definition.name, "");
        assert!(!row.name_touched);
        assert!(row.definition.visible);
        assert_eq!(row.kind(), AttributeType::text());
        assert_eq!(row.definition.default_value, "");
    }

    #[test]
    fn reopening_empty_definitions_creates_a_fresh_draft_key() {
        let definitions = AttributeDefinitions::default();
        let first = State::new(&definitions);
        let first_key = first.rows[0].definition.id;
        let second = State::new(&definitions);

        assert_ne!(first_key, second.rows[0].definition.id);
        assert_eq!(second.rows.len(), 1);
        assert_eq!(second.rows[0].definition.name, "");
        assert!(!second.rows[0].name_touched);
    }

    #[test]
    fn name_blur_revalidates_duplicates_and_follows_rows_when_reordered() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "First").unwrap();
        definitions.insert_text(1, "Second").unwrap();
        let mut state = State::new(&definitions);

        state.update(Event::Name(0, "   ".into()));
        assert!(state.rows[0].name_error.is_none());
        state.update(Event::NameBlur(state.rows[0].definition.id));
        assert_eq!(
            state.rows[0].name_error.as_deref(),
            Some("Attribute name cannot be empty.")
        );
        state.update(Event::Name(0, " Second ".into()));
        state.update(Event::NameBlur(state.rows[1].definition.id));
        assert!(state.rows.iter().all(|row| row.name_error.is_some()));
        state.update(Event::Name(1, "Other".into()));
        assert!(state.rows.iter().all(|row| row.name_error.is_none()));
        state.update(Event::Name(0, String::new()));
        let moved_key = state.rows[0].definition.id;
        state.update(Event::Select(0));
        state.update(Event::Reorder(false));
        state.update(Event::NameBlur(moved_key));
        assert_eq!(state.rows[1].definition.name, "");
        assert!(state.rows[1].name_error.is_some());
        assert!(state.rows[0].name_error.is_none());
    }

    #[test]
    fn save_marks_untouched_invalid_names_and_cancel_preserves_originals() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "First").unwrap();
        let mut state = State::new(&definitions);
        state.update(Event::Insert);
        assert!(state.rows[1].name_error.is_none());
        assert!(matches!(state.update(Event::Save), Outcome::FocusName(1)));
        assert!(state.rows[1].name_error.is_some());
        assert!(matches!(state.update(Event::Cancel), Outcome::Cancel));
        assert_eq!(definitions.as_slice().len(), 1);
        assert_eq!(definitions.as_slice()[0].name, "First");
    }

    #[test]
    fn delayed_name_blur_targets_the_same_row_after_reordering_or_removal() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "First").unwrap();
        definitions.insert_text(1, "Second").unwrap();
        let mut state = State::new(&definitions);
        let key = state.rows[0].definition.id;
        state.update(Event::Name(0, String::new()));
        state.update(Event::Reorder(false));
        state.update(Event::NameBlur(key));
        assert!(state.rows[0].name_error.is_none());
        assert!(state.rows[1].name_error.is_some());
        state.update(Event::Remove);
        state.update(Event::ConfirmRemove);
        state.update(Event::NameBlur(key));
        assert_eq!(state.rows.len(), 1);
        assert!(state.rows[0].name_error.is_none());
    }

    #[test]
    fn parent_name_blur_is_processed_while_child_settings_are_open() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Flag").unwrap();
        let mut state = State::new(&definitions);
        state.update(Event::Name(0, String::new()));
        state.update(Event::Kind(0, AttributeType::yes_no()));
        state.update(Event::OpenTypeSettings(0));
        state.update(Event::NameBlur(state.rows[0].definition.id));
        assert!(
            state
                .active_settings
                .state::<boolean_settings::State>()
                .is_some()
        );
        assert!(state.rows[0].name_error.is_some());
    }

    #[test]
    fn enabled_actions_and_visibility_are_focusable_but_disabled_actions_are_skipped() {
        use iced::advanced::{
            Layout, Shell, clipboard, layout, mouse,
            widget::{Operation, Tree, operation},
        };
        use iced::keyboard::{
            Key, Modifiers,
            key::{Code, Named, Physical},
        };
        use iced::{Rectangle, Size, Theme};

        let mut controls: Element<'_, Event, Theme, ()> = iced::widget::row![
            view::test_definition_button("Insert", 15, [8, 12], Some(Event::Insert)),
            view::test_definition_button("Remove", 15, [8, 12], None),
            row::visibility_control(0, true),
        ]
        .into();
        let mut tree = Tree::new(&controls);
        let node = controls.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(480.0, 100.0)),
        );
        let mut count = operation::focusable::count();
        controls.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut count),
        );
        let operation::Outcome::Some(count) = count.finish() else {
            panic!("focusable count not returned");
        };
        assert_eq!(count.total, 2);

        let mut messages = Vec::new();
        for expected in [0, 1] {
            let mut op: Box<dyn Operation> = Box::new(operation::focusable::focus_next::<()>());
            loop {
                controls
                    .as_widget_mut()
                    .operate(&mut tree, Layout::new(&node), &(), op.as_mut());
                match op.finish() {
                    operation::Outcome::Chain(next) => op = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            }
            let key = Key::Named(Named::Space);
            let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: Physical::Code(Code::Space),
                location: keyboard::Location::Standard,
                modifiers: Modifiers::empty(),
                text: None,
                repeat: false,
            });
            let mut shell = Shell::new(&mut messages);
            controls.as_widget_mut().update(
                &mut tree,
                &event,
                Layout::new(&node),
                mouse::Cursor::Unavailable,
                &(),
                &mut clipboard::Null,
                &mut shell,
                &Rectangle::with_size(node.size()),
            );
            assert!(shell.is_event_captured());
            assert!(matches!(
                (expected, &messages[expected]),
                (0, Event::Insert) | (1, Event::Visible(0, false))
            ));
        }
    }

    #[test]
    fn definition_selectors_are_focusable_and_stage_keyboard_selections() {
        use iced::advanced::{
            Layout, Shell, clipboard, layout, mouse,
            widget::{Operation, Tree, operation},
        };
        use iced::keyboard::{
            Key, Modifiers,
            key::{Code, Named, Physical},
        };
        use iced::{Rectangle, Size, Theme};
        use iso_currency::IntoEnumIterator;

        fn choose(mut selector: Element<'static, Event, Theme, ()>, steps: usize) -> Event {
            let mut tree = Tree::new(&selector);
            let node = selector.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(240.0, 100.0)),
            );
            let mut focus: Box<dyn Operation> = Box::new(operation::focusable::focus_next::<()>());
            loop {
                selector.as_widget_mut().operate(
                    &mut tree,
                    Layout::new(&node),
                    &(),
                    focus.as_mut(),
                );
                match focus.finish() {
                    operation::Outcome::Chain(next) => focus = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            }
            let keys = std::iter::once((Named::Space, Code::Space))
                .chain(std::iter::repeat_n(
                    (Named::ArrowDown, Code::ArrowDown),
                    steps,
                ))
                .chain(std::iter::once((Named::Enter, Code::Enter)));
            let mut messages = Vec::new();
            for (named, code) in keys {
                let key = Key::Named(named);
                let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
                    key: key.clone(),
                    modified_key: key,
                    physical_key: Physical::Code(code),
                    location: keyboard::Location::Standard,
                    modifiers: Modifiers::empty(),
                    text: None,
                    repeat: false,
                });
                let mut shell = Shell::new(&mut messages);
                selector.as_widget_mut().update(
                    &mut tree,
                    &event,
                    Layout::new(&node),
                    mouse::Cursor::Unavailable,
                    &(),
                    &mut clipboard::Null,
                    &mut shell,
                    &Rectangle::with_size(node.size()),
                );
                assert!(shell.is_event_captured());
            }
            assert_eq!(messages.len(), 1);
            messages.pop().unwrap()
        }

        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "First").unwrap();
        definitions.insert_text(1, "Second").unwrap();
        let mut state = State::with_locale(&definitions, NumberLocale::new("en-US"));
        state.update(choose(row::type_selector(1, AttributeType::text()), 4));
        assert_eq!(state.rows[1].kind(), AttributeType::currency());
        assert_eq!(state.selected, Some(1));

        state.update(Event::OpenTypeSettings(1));
        let mut currencies = iso_currency::Currency::iter();
        let first = CurrencyChoice(currencies.next().unwrap());
        let second = CurrencyChoice(currencies.next().unwrap());
        state.update(choose(
            currency_settings::currency_selector(first).map(Event::CurrencySettings),
            1,
        ));
        state.update(choose(
            currency_settings::format_selector(CurrencyFormatChoice::Symbol)
                .map(Event::CurrencySettings),
            1,
        ));
        assert!(matches!(
            state.update(Event::CurrencySettings(currency_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(1)
        ));
        assert!(matches!(
            state.rows[1].definition.kind,
            AttributeType::Currency {
                currency,
                format: CurrencyFormat::Code,
                ..
            } if CurrencyChoice(currency) == second
        ));
        assert!(matches!(state.update(Event::Cancel), Outcome::Cancel));
        assert!(matches!(
            definitions.as_slice()[1].kind,
            AttributeType::Text { .. }
        ));
    }

    #[test]
    fn date_format_changes_validate_and_stage_without_affecting_other_rows() {
        use crate::model::{DateFormat, DatePresentation};

        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Due").unwrap();
        definitions.insert_text(1, "Other").unwrap();
        definitions.set_date_settings(0).unwrap();
        definitions.set_date_settings(1).unwrap();
        let mut draft = State::new(&definitions);
        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::DateSettings(date_settings::Event::Format(
            DateFormat::Custom,
        )));
        draft.update(Event::DateSettings(date_settings::Event::Pattern(
            "dd//mm".into(),
        )));
        assert!(matches!(
            draft.update(Event::DateSettings(date_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(
            draft
                .active_settings
                .state::<date_settings::State>()
                .is_some()
        );
        assert!(matches!(
            draft.rows[0].definition.kind,
            AttributeType::Date {
                presentation: DatePresentation::Medium,
                ..
            }
        ));
        draft.update(Event::DateSettings(date_settings::Event::Pattern(
            "mmm/yy".into(),
        )));
        assert!(matches!(
            draft.update(Event::DateSettings(date_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::DateSettings(date_settings::Event::Format(
            DateFormat::Long,
        )));
        draft.update(Event::DateSettings(date_settings::Event::Dialog(
            DialogAction::Cancel,
        )));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid Date presentation should save");
        };
        assert_eq!(
            saved.as_slice()[0].kind,
            AttributeType::Date {
                presentation: DatePresentation::Custom("mmm/yy".into()),
                min: None,
                max: None,
            }
        );
        assert_eq!(
            saved.as_slice()[1].kind,
            AttributeType::Date {
                presentation: DatePresentation::Medium,
                min: None,
                max: None,
            }
        );
        assert_eq!(
            definitions.as_slice()[0].kind,
            AttributeType::Date {
                presentation: DatePresentation::Medium,
                min: None,
                max: None,
            }
        );
        let restored = State::new(&saved);
        assert!(matches!(
            restored.rows[0].definition.kind,
            AttributeType::Date {
                presentation: DatePresentation::Custom(ref pattern),
                ..
            } if pattern == "mmm/yy"
        ));
    }

    #[test]
    fn date_dialog_is_modal_and_parent_save_stages_creation() {
        let mut definitions = AttributeDefinitions::default();
        let id = definitions.insert_text(0, "Due").unwrap();
        let mut draft = State::new(&definitions);
        draft.update(Event::Kind(0, AttributeType::date()));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl(date_settings::FORMAT_INPUT_ID)
        ));
        assert!(matches!(
            draft
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::Enter),
                    keyboard::Modifiers::CTRL
                )
                .as_ref()
                .and_then(Event::settings_event::<date_settings::Event>),
            Some(date_settings::Event::Dialog(DialogAction::Save))
        ));
        assert!(matches!(
            draft
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::Escape),
                    keyboard::Modifiers::empty()
                )
                .as_ref()
                .and_then(Event::settings_event::<date_settings::Event>),
            Some(date_settings::Event::Dialog(DialogAction::Cancel))
        ));
        assert!(matches!(
            draft
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::Tab),
                    keyboard::Modifiers::empty()
                )
                .as_ref()
                .and_then(Event::settings_event::<date_settings::Event>),
            Some(date_settings::Event::Dialog(DialogAction::MoveFocus(false)))
        ));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(
            draft
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::F9),
                    keyboard::Modifiers::empty()
                )
                .is_none()
        );
        assert!(matches!(
            draft.update(Event::DateSettings(date_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        draft.update(Event::OpenTypeSettings(0));
        assert!(matches!(
            draft.update(Event::DateSettings(date_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert!(matches!(draft.update(Event::Cancel), Outcome::Cancel));
        assert!(matches!(
            definitions.as_slice()[0].kind,
            AttributeType::Text { .. }
        ));
        let Outcome::Save(saved, removed) = draft.update(Event::Save) else {
            panic!("Date draft should save");
        };
        assert!(removed.is_empty());
        assert_eq!(saved.as_slice()[0].id, id);
        assert!(matches!(
            saved.as_slice()[0].kind,
            AttributeType::Date { .. }
        ));
        assert_eq!(saved.as_slice()[0].default_value, "");
        assert_eq!(State::new(&saved).rows[0].kind(), AttributeType::date());
    }

    #[test]
    fn date_dialog_initial_focus_is_format_for_standard_and_custom_dates() {
        for presentation in [
            crate::model::DatePresentation::Medium,
            crate::model::DatePresentation::Custom("yyyy-mm-dd".into()),
        ] {
            let mut definitions = AttributeDefinitions::default();
            definitions.insert_text(0, "Due").unwrap();
            definitions
                .set_date_presentation(
                    0,
                    DateSettings {
                        presentation,
                        ..DateSettings::default()
                    },
                )
                .unwrap();
            let mut draft = State::new(&definitions);
            assert!(matches!(
                draft.update(Event::OpenTypeSettings(0)),
                Outcome::FocusControl(date_settings::FORMAT_INPUT_ID)
            ));
        }
    }

    #[test]
    fn boolean_settings_dialog_validates_and_stages_only_on_apply() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Flag").unwrap();
        definitions.set_yes_no_settings(0, "No".into()).unwrap();
        let mut draft = State::new(&definitions);
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl("boolean-settings-default")
        ));
        assert!(matches!(
            draft
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::Tab),
                    keyboard::Modifiers::default()
                )
                .as_ref()
                .and_then(Event::settings_event::<boolean_settings::Event>),
            Some(boolean_settings::Event::Dialog(DialogAction::MoveFocus(
                false
            )))
        ));
        draft.update(Event::BooleanSettings(boolean_settings::Event::Default(
            "maybe".into(),
        )));
        assert!(matches!(
            draft.update(Event::BooleanSettings(boolean_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(
            draft
                .active_settings
                .state::<boolean_settings::State>()
                .is_some()
        );
        assert_eq!(draft.rows[0].definition.default_value, "No");
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(matches!(
            draft.update(Event::BooleanSettings(boolean_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(draft.rows[0].definition.default_value, "No");

        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::BooleanSettings(boolean_settings::Event::Default(
            " true ".into(),
        )));
        assert!(matches!(
            draft.update(Event::BooleanSettings(boolean_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(draft.rows[0].definition.default_value, "Yes");
        assert_eq!(definitions.as_slice()[0].default_value, "No");
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid Boolean settings should save: {:?}", draft.error);
        };
        assert_eq!(saved.as_slice()[0].kind, AttributeType::YesNo);
        assert_eq!(saved.as_slice()[0].default_value, "Yes");
    }

    #[test]
    fn integer_settings_opens_for_clicked_row_without_prior_selection() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Text").unwrap();
        definitions.insert_text(1, "Count").unwrap();
        definitions
            .set_integer_settings(1, Some(2), None, "3".into())
            .unwrap();
        let mut draft = State::new(&definitions);
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl(text_settings::MINIMUM_INPUT_ID)
        ));
        assert!(matches!(draft.update(Event::Cancel), Outcome::FocusName(0)));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(99)),
            Outcome::None
        ));
        assert!(matches!(draft.active_settings, SettingsDialog::Closed));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(1)),
            Outcome::FocusControl("integer-settings-min")
        ));
        assert_eq!(draft.selected, Some(1));
        draft.update(Event::IntegerSettings(integer_settings::Event::Maximum(
            "5".into(),
        )));
        assert!(matches!(
            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(1)
        ));
        assert!(matches!(
            draft.rows[1].definition.kind,
            AttributeType::Integer { max: Some(5), .. }
        ));
        assert!(matches!(
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::F3),
                keyboard::Modifiers::default()
            ),
            Some(Event::OpenTypeSettings(1))
        ));
    }

    #[test]
    fn text_settings_save_and_cancel_preserve_parent_draft_boundary() {
        use crate::ui::components::stdwidget_text_settings as text_settings;

        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Summary").unwrap();
        definitions.set_text_settings(0, Some(1), Some(8)).unwrap();
        let mut draft = State::new(&definitions);

        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl(text_settings::MINIMUM_INPUT_ID)
        ));
        for event in [
            text_settings::Event::Minimum("2".into()),
            text_settings::Event::Maximum("5".into()),
            text_settings::Event::Dialog(DialogAction::Save),
        ] {
            draft.update(Event::TextSettings(event));
        }
        assert_eq!(
            draft.rows[0].definition.kind,
            AttributeType::Text {
                min_length: Some(2),
                max_length: Some(5),
            }
        );
        assert!(draft.rows[0].definition.default_value.is_empty());
        assert!(definitions.as_slice()[0].default_value.is_empty());

        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::TextSettings(text_settings::Event::Minimum(
            "7".into(),
        )));
        assert!(matches!(
            draft.update(Event::TextSettings(text_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        assert!(matches!(
            draft.rows[0].definition.kind,
            AttributeType::Text {
                min_length: Some(2),
                max_length: Some(5),
            }
        ));
        assert!(definitions.as_slice()[0].default_value.is_empty());
    }

    #[test]
    fn integer_settings_dialog_stages_valid_changes_and_discards_cancelled_edits() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Count").unwrap();
        definitions
            .set_integer_settings(0, Some(0), Some(10), "2".into())
            .unwrap();
        let mut draft = State::new(&definitions);
        draft.update(Event::Select(0));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl("integer-settings-min")
        ));
        assert!(matches!(
            draft
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::Tab),
                    keyboard::Modifiers::default()
                )
                .as_ref()
                .and_then(Event::settings_event::<integer_settings::Event>),
            Some(integer_settings::Event::Dialog(DialogAction::MoveFocus(
                false
            )))
        ));
        assert!(matches!(
            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::MoveFocus(false)
            ))),
            Outcome::MoveSettingsFocus(false)
        ));
        draft.update(Event::IntegerSettings(integer_settings::Event::Minimum(
            "4".into(),
        )));
        assert!(matches!(
            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(
            draft
                .active_settings
                .state::<integer_settings::State>()
                .is_some()
        );
        assert!(matches!(
            draft.rows[0].definition.kind,
            AttributeType::Integer { min: Some(0), .. }
        ));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(matches!(
            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(
            draft.notice,
            Some("Settings cancelled; previous settings retained.")
        );
        assert!(matches!(
            draft.rows[0].definition.kind,
            AttributeType::Integer { min: Some(0), .. }
        ));

        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::IntegerSettings(integer_settings::Event::Minimum(
            "4".into(),
        )));
        draft.update(Event::IntegerSettings(integer_settings::Event::Default(
            " 05 ".into(),
        )));
        assert!(matches!(
            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(
            draft.notice,
            Some("Settings staged. Save Attributes to apply them.")
        );
        assert!(matches!(
            draft.rows[0].definition.kind,
            AttributeType::Integer {
                min: Some(4),
                max: Some(10)
            }
        ));
        assert_eq!(draft.rows[0].definition.default_value, "5");
        assert_eq!(definitions.as_slice()[0].default_value, "2");
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid integer settings should save: {:?}", draft.error);
        };
        assert_eq!(
            saved.as_slice()[0].kind,
            AttributeType::Integer {
                min: Some(4),
                max: Some(10)
            }
        );
        assert_eq!(saved.as_slice()[0].default_value, "5");
    }

    #[test]
    fn yes_no_defaults_convert_when_changing_to_numeric_types() {
        for (boolean, numeric) in [("No", "0"), ("Yes", "1"), ("", "")] {
            for kind in [
                AttributeType::integer(),
                AttributeType::number(),
                AttributeType::currency(),
            ] {
                let mut definitions = AttributeDefinitions::default();
                definitions.insert_text(0, "Value").unwrap();
                definitions.set_yes_no_settings(0, boolean.into()).unwrap();
                let mut draft = State::with_locale(&definitions, NumberLocale::new("de-DE"));
                draft.update(Event::Kind(0, kind.clone()));
                assert_eq!(draft.rows[0].definition.default_value, numeric);
                match kind {
                    AttributeType::Integer { .. } => {
                        draft.update(Event::OpenTypeSettings(0));
                        assert!(matches!(
                            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                                DialogAction::Save
                            ))),
                            Outcome::FocusName(0)
                        ));
                    }
                    AttributeType::Number { .. } => {
                        draft.update(Event::OpenTypeSettings(0));
                        assert!(matches!(
                            draft.update(Event::NumberSettings(number_settings::Event::Dialog(
                                DialogAction::Save
                            ))),
                            Outcome::FocusName(0)
                        ));
                    }
                    AttributeType::Currency { .. } => {}
                    _ => unreachable!(),
                }
                let Outcome::Save(saved, _) = draft.update(Event::Save) else {
                    panic!("numeric default should save: {:?}", draft.error);
                };
                let expected = if numeric.is_empty() || kind == AttributeType::integer() {
                    numeric.to_owned()
                } else {
                    format!("{numeric}.00")
                };
                assert_eq!(saved.as_slice()[0].default_value, expected);
                assert_eq!(definitions.as_slice()[0].default_value, boolean);
            }
        }
    }

    #[test]
    fn legacy_text_defaults_are_cleared_when_changing_type() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Value").unwrap();
        let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
        draft.rows[0].definition.default_value = "No".into();
        draft.update(Event::Kind(0, AttributeType::number()));
        draft.update(Event::OpenTypeSettings(0));
        assert!(matches!(
            draft.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert!(matches!(draft.active_settings, SettingsDialog::Closed));
        assert!(draft.rows[0].definition.default_value.is_empty());

        let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
        draft.rows[0].definition.default_value = "invalid".into();
        draft.update(Event::Kind(0, AttributeType::yes_no()));
        assert_eq!(draft.rows[0].definition.default_value, "No");
        draft.update(Event::Kind(0, AttributeType::integer()));
        assert_eq!(draft.rows[0].definition.default_value, "0");
    }

    #[test]
    fn choice_draft_validates_and_round_trips() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Status").unwrap();
        let mut draft = State::new(&definitions);
        draft.update(Event::Kind(0, AttributeType::choice()));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl("choice-settings-choices")
        ));
        assert!(matches!(
            draft
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::Tab),
                    keyboard::Modifiers::default()
                )
                .as_ref()
                .and_then(Event::settings_event::<choice_settings::Event>),
            Some(choice_settings::Event::Dialog(DialogAction::MoveFocus(
                false
            )))
        ));
        assert!(matches!(
            draft.update(Event::ChoiceSettings(choice_settings::Event::Dialog(
                DialogAction::MoveFocus(false)
            ))),
            Outcome::MoveSettingsFocus(false)
        ));
        draft.update(Event::ChoiceSettings(choice_settings::Event::Choices(
            " Open, OPEN ".into(),
        )));
        assert!(matches!(
            draft.update(Event::ChoiceSettings(choice_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(
            draft
                .active_settings
                .state::<choice_settings::State>()
                .is_some()
        );
        assert!(matches!(
            draft.rows[0].definition.kind,
            AttributeType::Choice { ref choices } if choices.is_empty()
        ));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::ChoiceSettings(choice_settings::Event::Choices(
            " Open, Done ".into(),
        )));
        draft.update(Event::ChoiceSettings(choice_settings::Event::Default(
            "missing".into(),
        )));
        assert!(matches!(
            draft.update(Event::ChoiceSettings(choice_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        draft.update(Event::ChoiceSettings(choice_settings::Event::Default(
            " done ".into(),
        )));
        assert!(matches!(
            draft.update(Event::ChoiceSettings(choice_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::ChoiceSettings(choice_settings::Event::Choices(
            "Other".into(),
        )));
        assert!(matches!(
            draft.update(Event::ChoiceSettings(choice_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        assert!(matches!(
            draft.rows[0].definition.kind,
            AttributeType::Choice { ref choices } if choices == &["Open", "Done"]
        ));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid choices should save: {:?}", draft.error);
        };
        assert_eq!(saved.as_slice()[0].default_value, "Done");
        assert!(matches!(
            State::new(&saved).rows[0].definition.kind,
            AttributeType::Choice { ref choices } if choices == &["Open", "Done"]
        ));
        assert!(matches!(draft.update(Event::Cancel), Outcome::Cancel));
        assert!(matches!(
            definitions.as_slice()[0].kind,
            AttributeType::Text { .. }
        ));
    }

    #[test]
    fn changing_a_numeric_definition_to_choice_clears_an_inherited_default() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Value").unwrap();
        definitions
            .set_number_settings(0, 2, None, None, "4".into())
            .unwrap();
        let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
        draft.update(Event::Kind(0, AttributeType::choice()));
        assert_eq!(draft.rows[0].definition.default_value, "");
        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::ChoiceSettings(choice_settings::Event::Choices(
            "Open, Done".into(),
        )));
        assert!(matches!(
            draft.update(Event::ChoiceSettings(choice_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("choice should save without an inherited numeric default");
        };
        assert_eq!(saved.as_slice()[0].default_value, "");
        assert_eq!(definitions.as_slice()[0].default_value, "4.00");
    }

    #[test]
    fn currency_settings_save_and_reject_invalid_precision() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Cost").unwrap();
        let mut draft = State::with_locale(&definitions, NumberLocale::new("de-DE"));
        draft.update(Event::Kind(0, AttributeType::currency()));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl(currency_settings::CURRENCY_INPUT_ID)
        ));
        draft.update(Event::CurrencySettings(currency_settings::Event::Currency(
            CurrencyChoice(iso_currency::Currency::EUR),
        )));
        draft.update(Event::CurrencySettings(currency_settings::Event::Format(
            CurrencyFormatChoice::Code,
        )));
        draft.update(Event::CurrencySettings(currency_settings::Event::Default(
            "1,235".into(),
        )));
        draft.update(Event::CurrencySettings(
            currency_settings::Event::Precision("1".into()),
        ));
        assert!(matches!(
            draft.update(Event::CurrencySettings(currency_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(
            draft
                .active_settings
                .state::<currency_settings::State>()
                .is_some()
        );
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::CurrencySettings(
            currency_settings::Event::Precision("2".into()),
        ));
        assert!(matches!(
            draft.update(Event::CurrencySettings(currency_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid Currency settings should save: {:?}", draft.error);
        };
        assert_eq!(saved.as_slice()[0].default_value, "1.24");
        assert_eq!(
            saved.as_slice()[0].kind,
            AttributeType::Currency {
                currency: iso_currency::Currency::EUR,
                format: CurrencyFormat::Code,
                precision: 2,
            }
        );
        let restored = State::with_locale(&saved, NumberLocale::new("de-DE"));
        assert_eq!(restored.rows[0].definition.default_value, "1.24");
        let mut cancelled = restored.clone();
        cancelled.update(Event::OpenTypeSettings(0));
        cancelled.update(Event::CurrencySettings(currency_settings::Event::Currency(
            CurrencyChoice(iso_currency::Currency::USD),
        )));
        cancelled.update(Event::CurrencySettings(currency_settings::Event::Default(
            "9,99".into(),
        )));
        assert!(matches!(
            cancelled.update(Event::CurrencySettings(currency_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        assert!(matches!(
            cancelled.rows[0].definition.kind,
            AttributeType::Currency {
                currency: iso_currency::Currency::EUR,
                ..
            }
        ));
        assert_eq!(cancelled.rows[0].definition.default_value, "1.24");
        assert_eq!(saved.as_slice()[0].default_value, "1.24");
    }

    #[test]
    fn number_settings_use_regional_input_and_round_trip() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        let mut draft = State::with_locale(&definitions, NumberLocale::new("de-DE"));
        draft.update(Event::Kind(0, AttributeType::number()));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl("number-settings-precision")
        ));
        assert!(matches!(
            draft
                .key_event(
                    &keyboard::Key::Named(keyboard::key::Named::Tab),
                    keyboard::Modifiers::SHIFT
                )
                .as_ref()
                .and_then(Event::settings_event::<number_settings::Event>),
            Some(number_settings::Event::Dialog(DialogAction::MoveFocus(
                true
            )))
        ));
        assert!(matches!(
            draft.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::MoveFocus(true)
            ))),
            Outcome::MoveSettingsFocus(true)
        ));
        draft.update(Event::NumberSettings(number_settings::Event::Minimum(
            "-1,50".into(),
        )));
        draft.update(Event::NumberSettings(number_settings::Event::Maximum(
            "3,00".into(),
        )));
        draft.update(Event::NumberSettings(number_settings::Event::Default(
            "1,235".into(),
        )));
        assert!(matches!(
            draft.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(draft.rows[0].definition.default_value, "1.24");
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid Number settings should save: {:?}", draft.error);
        };
        assert_eq!(saved.as_slice()[0].default_value, "1.24");
        let restored = State::with_locale(&saved, NumberLocale::new("de-DE"));
        assert!(matches!(
            restored.rows[0].definition.kind,
            AttributeType::Number { min: Some(ref min), .. }
                if min.to_string() == "-1.50"
        ));
        assert_eq!(restored.rows[0].definition.default_value, "1.24");
        let mut invalid = restored.clone();
        invalid.update(Event::OpenTypeSettings(0));
        invalid.update(Event::NumberSettings(number_settings::Event::Precision(
            "10".into(),
        )));
        assert!(matches!(
            invalid.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(
            invalid
                .active_settings
                .state::<number_settings::State>()
                .is_some()
        );
        assert!(matches!(invalid.update(Event::Save), Outcome::None));
        invalid.update(Event::NumberSettings(number_settings::Event::Precision(
            "2".into(),
        )));
        invalid.update(Event::NumberSettings(number_settings::Event::Minimum(
            "3,10".into(),
        )));
        assert!(matches!(
            invalid.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(matches!(
            invalid.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        assert!(matches!(
            invalid.rows[0].definition.kind,
            AttributeType::Number { min: Some(ref min), .. }
                if min.to_string() == "-1.50"
        ));
        assert_eq!(invalid.rows[0].definition.default_value, "1.24");
    }

    #[test]
    fn number_blur_validation_routes_through_the_definitions_editor() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
        draft.update(Event::Kind(0, AttributeType::number()));
        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::NumberSettings(number_settings::Event::Minimum(
            "not a number".into(),
        )));
        draft.update(Event::NumberSettings(number_settings::Event::Blur(
            number_settings::Field::Minimum,
        )));
        let Some(settings) = draft.active_settings.state::<number_settings::State>() else {
            panic!("Number settings should remain open");
        };
        assert!(
            settings
                .field_error(number_settings::Field::Minimum)
                .is_some()
        );

        draft.update(Event::NumberSettings(number_settings::Event::Minimum(
            "2".into(),
        )));
        let Some(settings) = draft.active_settings.state::<number_settings::State>() else {
            panic!("Number settings should remain open");
        };
        assert!(
            settings
                .field_error(number_settings::Field::Minimum)
                .is_none()
        );
        assert!(matches!(
            draft.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        assert!(matches!(
            draft.rows[0].definition.kind,
            AttributeType::Number { min: None, .. }
        ));
    }

    #[test]
    fn draft_inserts_below_selection_and_rejects_invalid_names() {
        let mut original = AttributeDefinitions::default();
        let first = original.insert_text(0, "First").unwrap();
        let last = original.insert_text(1, "Last").unwrap();
        let mut draft = State::new(&original);
        draft.update(Event::Select(0));
        assert!(matches!(draft.update(Event::Insert), Outcome::FocusName(1)));
        assert!(matches!(draft.update(Event::Save), Outcome::FocusName(1)));
        assert!(draft.rows[1].name_error.is_some());
        draft.update(Event::Name(1, "First".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::FocusName(0)));
        draft.update(Event::Name(1, "Middle".into()));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid draft should save")
        };
        assert_eq!(
            saved
                .as_slice()
                .iter()
                .map(|d| d.name.as_str())
                .collect::<Vec<_>>(),
            ["First", "Middle", "Last"]
        );
        assert_eq!(
            (saved.as_slice()[0].id, saved.as_slice()[2].id),
            (first, last)
        );
        assert_eq!(original.as_slice().len(), 2);
    }

    #[test]
    fn renames_validate_the_final_draft_and_preserve_ids() {
        let mut original = AttributeDefinitions::default();
        let first = original.insert_text(0, "First").unwrap();
        let last = original.insert_text(1, "Last").unwrap();
        let mut draft = State::new(&original);
        draft.update(Event::Name(0, " ".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::FocusName(0)));
        assert!(draft.rows[0].name_error.is_some());
        draft.update(Event::Name(0, "Last".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::FocusName(0)));
        assert!(draft.rows[0].name_error.is_some());
        draft.update(Event::Name(1, " First ".into()));
        draft.update(Event::Select(0));
        draft.update(Event::Insert);
        draft.update(Event::Name(1, "New".into()));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid draft should save")
        };
        assert_eq!(
            saved
                .as_slice()
                .iter()
                .map(|d| d.name.as_str())
                .collect::<Vec<_>>(),
            ["Last", "New", "First"]
        );
        assert_eq!(
            (saved.as_slice()[0].id, saved.as_slice()[2].id),
            (first, last)
        );
        assert_eq!(original.as_slice()[0].name, "First");
    }

    #[test]
    fn removals_require_confirmation_and_only_affect_the_saved_draft() {
        let mut original = AttributeDefinitions::default();
        let first = original.insert_text(0, "First").unwrap();
        let last = original.insert_text(1, "Last").unwrap();
        let mut draft = State::new(&original);
        draft.update(Event::OpenMenu(0));
        draft.update(Event::Remove);
        assert!(draft.confirming_removal());
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(matches!(
            draft.update(Event::CancelRemove),
            Outcome::FocusName(0)
        ));
        assert!(!draft.confirming_removal());
        draft.update(Event::Remove);
        draft.update(Event::ConfirmRemove);
        draft.update(Event::Insert);
        draft.update(Event::Name(1, "First".into()));
        let Outcome::Save(saved, removed) = draft.update(Event::Save) else {
            panic!("valid draft should save")
        };
        assert_eq!(removed, [first]);
        assert_eq!(saved.as_slice()[0].id, last);
        assert_eq!(saved.as_slice()[1].name, "First");
        assert_ne!(saved.as_slice()[1].id, first);
        assert_eq!(original.as_slice().len(), 2);
    }

    #[test]
    fn attributes_help_f1_is_idempotent_and_escape_preserves_invalid_draft() {
        use keyboard::{Key, Modifiers, key::Named};

        // Arrange an invalid draft with both field and dialog errors.
        let definitions = AttributeDefinitions::default();
        let mut draft = State::new(&definitions);
        let id = draft.rows[0].definition.id;
        draft.update(Event::NameBlur(id));
        draft.report_save_error("Existing save error".into());
        let original_row = draft.rows[0].definition.clone();
        let field_error = draft.rows[0].name_error.clone();
        let dialog_error = draft.error.clone();
        assert!(field_error.is_some());

        // Act: opening twice must leave help open, so the first Escape dismisses it.
        for _ in 0..2 {
            let event = draft
                .key_event(&Key::Named(Named::F1), Modifiers::empty())
                .expect("F1 opens Attributes help");
            assert!(matches!(draft.update(event), Outcome::None));
        }
        let dismiss = draft
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .expect("Escape dismisses help");
        assert!(matches!(draft.update(dismiss), Outcome::None));

        // Assert that help alone did not edit or revalidate, and cancellation remains.
        assert_eq!(draft.rows[0].definition, original_row);
        assert_eq!(draft.rows[0].name_error, field_error);
        assert_eq!(draft.error, dialog_error);
        assert!(definitions.as_slice().is_empty());
        let cancel = draft
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .unwrap();
        assert!(matches!(draft.update(cancel), Outcome::Cancel));
    }

    #[test]
    fn attributes_help_toggle_preserves_draft_and_errors() {
        let mut draft = State::new(&AttributeDefinitions::default());
        let id = draft.rows[0].definition.id;
        draft.update(Event::NameBlur(id));
        draft.report_save_error("Existing save error".into());
        let row = draft.rows[0].definition.clone();
        let field_error = draft.rows[0].name_error.clone();
        let dialog_error = draft.error.clone();
        assert!(!draft.help_open);
        for expected in [true, false] {
            assert!(matches!(
                draft.update(Event::Help(HelpEvent::Toggle)),
                Outcome::None
            ));
            assert_eq!(draft.help_open, expected);
        }
        assert_eq!(draft.rows[0].definition, row);
        assert_eq!(draft.rows[0].name_error, field_error);
        assert_eq!(draft.error, dialog_error);
    }

    #[test]
    fn attributes_help_keys_respect_nested_modal_precedence() {
        use keyboard::{Key, Modifiers, key::Named};

        for (child, initially_open) in [(false, false), (false, true), (true, false), (true, true)]
        {
            let mut draft = State::new(&AttributeDefinitions::default());
            if initially_open {
                draft.update(Event::Help(HelpEvent::Open));
            }
            if child {
                // Yes/No remains help-free even after Text gains its own help.
                draft.update(Event::Kind(0, AttributeType::YesNo));
                draft.update(Event::OpenTypeSettings(0));
            } else {
                draft.update(Event::Remove);
            }
            assert!(
                draft
                    .key_event(&Key::Named(Named::F1), Modifiers::empty())
                    .is_none()
            );
            assert!(matches!(
                draft.update(Event::Help(HelpEvent::Open)),
                Outcome::None
            ));
            assert_eq!(draft.help_open, initially_open);
            let escape = draft
                .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                .unwrap();
            assert!(matches!(draft.update(escape), Outcome::FocusName(0)));
            assert_eq!(draft.help_open, initially_open);
            if initially_open {
                let dismiss = draft
                    .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                    .unwrap();
                assert!(matches!(draft.update(dismiss), Outcome::None));
            }
            assert!(!draft.help_open);
            assert!(matches!(
                draft.key_event(&Key::Named(Named::Escape), Modifiers::empty()),
                Some(Event::Cancel)
            ));
        }
    }

    #[test]
    fn keyboard_shortcuts_respect_removal_confirmation() {
        use keyboard::{Key, Modifiers, key::Named};

        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "First").unwrap();
        let mut draft = State::new(&definitions);
        assert!(matches!(
            draft.key_event(
                &Key::Named(Named::ArrowUp),
                Modifiers::CTRL | Modifiers::SHIFT
            ),
            Some(Event::Reorder(true))
        ));
        assert!(forwards_captured_key(
            &Key::Named(Named::Tab),
            Modifiers::SHIFT
        ));
        assert!(!forwards_captured_key(
            &Key::Named(Named::Escape),
            Modifiers::empty()
        ));
        draft.update(Event::Select(0));
        draft.update(Event::Remove);
        assert!(
            draft
                .key_event(&Key::Named(Named::F9), Modifiers::empty())
                .is_none()
        );
        let cancel = draft
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .unwrap();
        assert!(matches!(draft.update(cancel), Outcome::FocusName(0)));
        assert!(matches!(
            draft.key_event(&Key::Named(Named::F9), Modifiers::empty()),
            Some(Event::Save)
        ));
    }

    #[test]
    fn reordering_keeps_ids_names_and_visibility_together() {
        let mut original = AttributeDefinitions::default();
        let first = original.insert_text(0, "First").unwrap();
        let last = original.insert_text(1, "Last").unwrap();
        let mut draft = State::new(&original);
        draft.update(Event::DragStart(0));
        draft.update(Event::Drop(1));
        draft.update(Event::Visible(0, false));
        draft.update(Event::Name(0, "Renamed".into()));
        draft.update(Event::Select(0));
        draft.update(Event::Insert);
        draft.update(Event::Name(1, "New".into()));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid reordered draft should save")
        };
        assert_eq!(
            saved
                .as_slice()
                .iter()
                .map(|d| d.name.as_str())
                .collect::<Vec<_>>(),
            ["Renamed", "New", "First"]
        );
        assert_eq!(saved.as_slice()[0].id, last);
        assert!(!saved.as_slice()[0].visible);
        assert_eq!(saved.as_slice()[2].id, first);
    }

    #[test]
    fn legacy_text_defaults_are_cleared_on_parent_save() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Name").unwrap();
        let mut draft = State::new(&definitions);
        draft.rows[0].definition.kind = AttributeType::Text {
            min_length: Some(3),
            max_length: Some(5),
        };
        draft.rows[0].definition.default_value = "x".into();
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("legacy Text defaults should be cleared before saving")
        };
        assert!(saved.as_slice()[0].default_value.is_empty());
        assert_eq!(
            saved.as_slice()[0].kind,
            AttributeType::Text {
                min_length: Some(3),
                max_length: Some(5),
            }
        );
        assert_eq!(definitions.as_slice()[0].default_value, "");
    }
}
