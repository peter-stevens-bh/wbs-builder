//! Implements the definitions editor's draft, messages, validation, and view.

mod settings_dialog;

use self::settings_dialog::SettingsDialog;
use crate::model::{
    AttributeDefinitionType, AttributeDefinitions, AttributeId, AttributeType, BooleanType,
    ChoiceType, CurrencyFormat, DateSettings, DateType, DefinitionError, IntegerType, NumberType,
};
use crate::ui::components::stdwidget_boolean_settings as boolean_settings;
use crate::ui::components::stdwidget_choice;
use crate::ui::components::stdwidget_choice_settings as choice_settings;
use crate::ui::components::stdwidget_currency_settings as currency_settings;
use crate::ui::components::stdwidget_date_settings as date_settings;
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::DialogAction;
use crate::ui::components::stdwidget_integer_settings as integer_settings;
use crate::ui::components::stdwidget_number_settings as number_settings;
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, selectable_input, stdwidget_table,
};
use crate::ui::number_locale::NumberLocale;
use crate::ui::style::{
    ACCENT_HOVER, DIALOG_ACTION_PADDING, DIALOG_ACTION_SPACING, DIALOG_CONTENT_HEIGHT,
    DIALOG_DEFINITIONS_HEIGHT, DIALOG_DEFINITIONS_WIDTH, DIALOG_FIELD_SPACING, DIALOG_INFO_HEIGHT,
    DIALOG_SECTION_SPACING, DIALOG_STANDARD_WIDTH, ERROR, INK, OVERLAY, attribute_input_style,
    control_style,
};
use currency_settings::{CurrencyChoice, CurrencyFormatChoice};
use iced::widget::{
    Space, button, checkbox, column, container, mouse_area, opaque, row, scrollable, stack, text,
    text_input,
};
use iced::{Color, Element, Fill, color, keyboard};

pub(crate) fn definition_input_id(index: usize) -> String {
    format!("definition-input-{index}")
}

#[derive(Debug, Clone)]
struct DraftRow {
    id: Option<AttributeId>,
    name_key: AttributeId,
    name: String,
    name_touched: bool,
    name_error: Option<String>,
    visible: bool,
    min_length: String,
    max_length: String,
    integer_min: String,
    integer_max: String,
    number_min: String,
    number_max: String,
    precision: String,
    currency: CurrencyChoice,
    currency_format: CurrencyFormatChoice,
    choices: String,
    default_value: String,
    date_settings: DateSettings,
    kind: DraftKind,
}

impl DraftRow {
    fn empty_text() -> Self {
        Self {
            id: None,
            name_key: AttributeId::new(),
            name: String::new(),
            name_touched: false,
            name_error: None,
            visible: true,
            min_length: String::new(),
            max_length: String::new(),
            integer_min: String::new(),
            integer_max: String::new(),
            number_min: String::new(),
            number_max: String::new(),
            precision: "2".to_owned(),
            currency: CurrencyChoice(iso_currency::Currency::USD),
            currency_format: CurrencyFormatChoice::Symbol,
            choices: String::new(),
            default_value: String::new(),
            date_settings: DateSettings::default(),
            kind: DraftKind::Text,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DraftKind {
    Text,
    YesNo,
    Integer,
    Number,
    Currency,
    Choice,
    Date,
}

impl std::fmt::Display for DraftKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Text => "Text",
            Self::YesNo => "Yes/No",
            Self::Integer => "Integer",
            Self::Number => "Number",
            Self::Currency => "Currency",
            Self::Choice => "Choice",
            Self::Date => "Date",
        })
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    original: AttributeDefinitions,
    rows: Vec<DraftRow>,
    selected: Option<usize>,
    menu: Option<usize>,
    confirming_removal: Option<usize>,
    active_settings: SettingsDialog,
    drag: Option<usize>,
    locale: Result<NumberLocale, String>,
    notice: Option<&'static str>,
    pub(crate) error: Option<String>,
}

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
    MinLength(usize, String),
    MaxLength(usize, String),
    DefaultValue(usize, String),
    Kind(usize, DraftKind),
    Reorder(bool),
    DragStart(usize),
    Drop(usize),
    CancelDrag,
    OpenTypeSettings(usize),
    MoveFocus(bool),
    IntegerSettings(integer_settings::Event),
    BooleanSettings(boolean_settings::Event),
    ChoiceSettings(choice_settings::Event),
    NumberSettings(number_settings::Event),
    CurrencySettings(currency_settings::Event),
    DateSettings(date_settings::Event),
    Save,
    Cancel,
}

pub(crate) enum Outcome {
    None,
    FocusName(usize),
    FocusControl(&'static str),
    MoveIntegerFocus(bool),
    MoveChoiceFocus(bool),
    MoveBooleanFocus(bool),
    BooleanTask(iced::Task<boolean_settings::Event>),
    MoveNumberFocus(bool),
    MoveCurrencyFocus(bool),
    MoveDateFocus(bool),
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
            Key::Named(Named::Tab | Named::F2 | Named::F3 | Named::F4 | Named::F9)
        )
}

impl State {
    /// Creates a definitions draft using the system number locale.
    pub(crate) fn new(definitions: &AttributeDefinitions) -> Self {
        Self::with_locale(definitions, NumberLocale::system())
    }

    fn with_locale(
        definitions: &AttributeDefinitions,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        let mut locale_error = None;
        let mut format_number = |value: &str| match locale
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|locale| locale.format(value))
        {
            Ok(value) => value,
            Err(error) => {
                locale_error = Some(error);
                value.to_owned()
            }
        };
        let mut rows = definitions
            .as_slice()
            .iter()
            .map(|definition| {
                let (kind, min_length, max_length) = match &definition.kind {
                    AttributeType::Text {
                        min_length,
                        max_length,
                    } => (
                        DraftKind::Text,
                        min_length.map(|value| value.to_string()),
                        max_length.map(|value| value.to_string()),
                    ),
                    AttributeType::YesNo => (DraftKind::YesNo, None, None),
                    AttributeType::Integer { min, max } => (
                        DraftKind::Integer,
                        min.map(|value| value.to_string()),
                        max.map(|value| value.to_string()),
                    ),
                    AttributeType::Number { min, max, .. } => (
                        DraftKind::Number,
                        min.map(|value| format_number(&value.to_string())),
                        max.map(|value| format_number(&value.to_string())),
                    ),
                    AttributeType::Currency { .. } => (DraftKind::Currency, None, None),
                    AttributeType::Choice { .. } => (DraftKind::Choice, None, None),
                    AttributeType::Date { .. } => (DraftKind::Date, None, None),
                };
                DraftRow {
                    id: Some(definition.id),
                    name_key: definition.id,
                    name: definition.name.clone(),
                    name_touched: false,
                    name_error: None,
                    visible: definition.visible,
                    min_length: if kind == DraftKind::Text {
                        min_length.clone().unwrap_or_default()
                    } else {
                        String::new()
                    },
                    max_length: if kind == DraftKind::Text {
                        max_length.clone().unwrap_or_default()
                    } else {
                        String::new()
                    },
                    integer_min: if kind == DraftKind::Integer {
                        min_length.clone().unwrap_or_default()
                    } else {
                        String::new()
                    },
                    integer_max: if kind == DraftKind::Integer {
                        max_length.clone().unwrap_or_default()
                    } else {
                        String::new()
                    },
                    number_min: if kind == DraftKind::Number {
                        min_length.unwrap_or_default()
                    } else {
                        String::new()
                    },
                    number_max: if kind == DraftKind::Number {
                        max_length.unwrap_or_default()
                    } else {
                        String::new()
                    },
                    precision: match &definition.kind {
                        AttributeType::Number { precision, .. }
                        | AttributeType::Currency { precision, .. } => precision.to_string(),
                        _ => "2".to_owned(),
                    },
                    currency: CurrencyChoice(match &definition.kind {
                        AttributeType::Currency { currency, .. } => *currency,
                        _ => iso_currency::Currency::USD,
                    }),
                    currency_format: match &definition.kind {
                        AttributeType::Currency {
                            format: CurrencyFormat::Code,
                            ..
                        } => CurrencyFormatChoice::Code,
                        _ => CurrencyFormatChoice::Symbol,
                    },
                    choices: match &definition.kind {
                        AttributeType::Choice { choices } => choices.join(", "),
                        _ => String::new(),
                    },
                    default_value: if matches!(kind, DraftKind::Number | DraftKind::Currency) {
                        format_number(&definition.default_value)
                    } else {
                        definition.default_value.clone()
                    },
                    date_settings: match &definition.kind {
                        AttributeType::Date {
                            presentation,
                            min,
                            max,
                        } => DateSettings {
                            presentation: presentation.clone(),
                            min: min.clone(),
                            max: max.clone(),
                            default_value: definition.default_value.clone(),
                        },
                        _ => DateSettings::default(),
                    },
                    kind,
                }
            })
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
            drag: None,
            locale,
            notice: None,
            error: locale_error,
        }
    }

    /// Returns the row that should receive focus immediately after opening.
    pub(crate) fn initial_focus_index(&self) -> Option<usize> {
        (self.original.as_slice().is_empty() && !self.rows.is_empty()).then_some(0)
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
            *counts.entry(row.name.trim().to_owned()).or_insert(0usize) += 1;
        }
        for row in &mut self.rows {
            let name = row.name.trim();
            row.name_error = if !row.name_touched {
                None
            } else if name.is_empty() {
                Some(DefinitionError::EmptyName.to_string())
            } else if counts[name] > 1 {
                Some(DefinitionError::DuplicateName(name.to_owned()).to_string())
            } else {
                None
            };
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
        if let Event::NameBlur(key) = event {
            if let Some(row) = self.rows.iter_mut().find(|row| row.name_key == key) {
                row.name_touched = true;
                self.refresh_name_errors();
            }
            return Outcome::None;
        }
        if let SettingsDialog::Date(index, editor) = &mut self.active_settings {
            let event = match event {
                Event::DateSettings(event) => event,
                Event::Cancel => date_settings::Event::Dialog(DialogAction::Cancel),
                _ => return Outcome::None,
            };
            let index = *index;
            match editor.update(event) {
                date_settings::Outcome::None => return Outcome::None,
                date_settings::Outcome::MoveFocus(reverse) => {
                    return Outcome::MoveDateFocus(reverse);
                }
                date_settings::Outcome::Cancel => {
                    self.active_settings.close();
                    self.notice = Some("Settings cancelled; previous settings retained.");
                    return Outcome::FocusName(index);
                }
                date_settings::Outcome::Save(settings) => {
                    self.rows[index].date_settings = settings;
                    self.active_settings.close();
                    self.error = None;
                    self.notice = Some("Settings staged. Save Attributes to apply them.");
                    return Outcome::FocusName(index);
                }
            }
        }
        if let SettingsDialog::Integer(index, editor) = &mut self.active_settings {
            let event = match event {
                Event::IntegerSettings(event) => event,
                Event::Cancel => integer_settings::Event::Dialog(DialogAction::Cancel),
                _ => return Outcome::None,
            };
            let index = *index;
            return match editor.update(event) {
                integer_settings::Outcome::None => Outcome::None,
                integer_settings::Outcome::MoveFocus(reverse) => Outcome::MoveIntegerFocus(reverse),
                integer_settings::Outcome::Cancel => {
                    self.active_settings.close();
                    self.notice = Some("Settings cancelled; previous settings retained.");
                    Outcome::FocusName(index)
                }
                integer_settings::Outcome::Save(settings) => {
                    let row = &mut self.rows[index];
                    row.integer_min = settings
                        .min
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    row.integer_max = settings
                        .max
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    row.default_value = settings.default_value;
                    self.active_settings.close();
                    self.error = None;
                    self.notice = Some("Settings staged. Save Attributes to apply them.");
                    Outcome::FocusName(index)
                }
            };
        }
        if let SettingsDialog::Boolean(index, editor) = &mut self.active_settings {
            let event = match event {
                Event::BooleanSettings(event) => event,
                Event::Cancel => boolean_settings::Event::Dialog(DialogAction::Cancel),
                _ => return Outcome::None,
            };
            let index = *index;
            return match editor.update(event) {
                boolean_settings::Outcome::None => Outcome::None,
                boolean_settings::Outcome::MoveFocus(reverse) => Outcome::MoveBooleanFocus(reverse),
                boolean_settings::Outcome::Cancel => {
                    self.active_settings.close();
                    self.notice = Some("Settings cancelled; previous settings retained.");
                    Outcome::FocusName(index)
                }
                boolean_settings::Outcome::Save(settings) => {
                    self.rows[index].default_value = settings.default_value;
                    self.active_settings.close();
                    self.error = None;
                    self.notice = Some("Settings staged. Save Attributes to apply them.");
                    Outcome::FocusName(index)
                }
            };
        }
        if let SettingsDialog::Choice(index, editor) = &mut self.active_settings {
            let event = match event {
                Event::ChoiceSettings(event) => event,
                Event::Cancel => choice_settings::Event::Dialog(DialogAction::Cancel),
                _ => return Outcome::None,
            };
            let index = *index;
            return match editor.update(event) {
                choice_settings::Outcome::None => Outcome::None,
                choice_settings::Outcome::MoveFocus(reverse) => Outcome::MoveChoiceFocus(reverse),
                choice_settings::Outcome::Cancel => {
                    self.active_settings.close();
                    self.notice = Some("Settings cancelled; previous settings retained.");
                    Outcome::FocusName(index)
                }
                choice_settings::Outcome::Save(settings) => {
                    self.rows[index].choices = settings.choices.join(", ");
                    self.rows[index].default_value = settings.default_value;
                    self.active_settings.close();
                    self.error = None;
                    self.notice = Some("Settings staged. Save Attributes to apply them.");
                    Outcome::FocusName(index)
                }
            };
        }
        if let SettingsDialog::Number(index, editor) = &mut self.active_settings {
            let event = match event {
                Event::NumberSettings(event) => event,
                Event::Cancel => number_settings::Event::Dialog(DialogAction::Cancel),
                _ => return Outcome::None,
            };
            let index = *index;
            return match editor.update(event) {
                number_settings::Outcome::None => Outcome::None,
                number_settings::Outcome::MoveFocus(reverse) => Outcome::MoveNumberFocus(reverse),
                number_settings::Outcome::Cancel => {
                    self.active_settings.close();
                    self.notice = Some("Settings cancelled; previous settings retained.");
                    Outcome::FocusName(index)
                }
                number_settings::Outcome::Save(settings) => {
                    let row = &mut self.rows[index];
                    row.precision = settings.precision;
                    row.number_min = settings.min;
                    row.number_max = settings.max;
                    row.default_value = settings.default_value;
                    self.active_settings.close();
                    self.error = None;
                    self.notice = Some("Settings staged. Save Attributes to apply them.");
                    Outcome::FocusName(index)
                }
            };
        }
        if let SettingsDialog::Currency(index, editor) = &mut self.active_settings {
            let event = match event {
                Event::CurrencySettings(event) => event,
                Event::Cancel => currency_settings::Event::Dialog(DialogAction::Cancel),
                _ => return Outcome::None,
            };
            let index = *index;
            return match editor.update(event) {
                currency_settings::Outcome::None => Outcome::None,
                currency_settings::Outcome::MoveFocus(reverse) => {
                    Outcome::MoveCurrencyFocus(reverse)
                }
                currency_settings::Outcome::Cancel => {
                    self.active_settings.close();
                    self.notice = Some("Settings cancelled; previous settings retained.");
                    Outcome::FocusName(index)
                }
                currency_settings::Outcome::Save(settings) => {
                    let row = &mut self.rows[index];
                    row.currency = settings.currency;
                    row.currency_format = settings.format;
                    row.precision = settings.precision;
                    row.default_value = settings.default_value;
                    self.active_settings.close();
                    self.error = None;
                    self.notice = Some("Settings staged. Save Attributes to apply them.");
                    Outcome::FocusName(index)
                }
            };
        }
        if let Some(index) = self.confirming_removal {
            return match event {
                Event::MoveFocus(reverse) => Outcome::MoveConfirmationFocus(reverse),
                Event::ConfirmRemove => {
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
                Event::CancelRemove | Event::Cancel => {
                    self.confirming_removal = None;
                    self.notice = Some("Removal cancelled.");
                    Outcome::FocusName(index)
                }
                _ => Outcome::None,
            };
        }
        match event {
            Event::Select(index) if index < self.rows.len() => {
                self.selected = Some(index);
                self.menu = None;
            }
            Event::OpenMenu(index) if index < self.rows.len() => {
                self.selected = Some(index);
                self.menu = Some(index);
            }
            Event::Move(reverse) if !self.rows.is_empty() => {
                let index = match self.selected {
                    Some(index) if reverse => index.checked_sub(1).unwrap_or(self.rows.len() - 1),
                    Some(index) => (index + 1) % self.rows.len(),
                    None if reverse => self.rows.len() - 1,
                    None => 0,
                };
                self.selected = Some(index);
                self.menu = None;
                return Outcome::FocusName(index);
            }
            Event::Insert => {
                let index = self.selected.map_or(self.rows.len(), |index| index + 1);
                self.rows.insert(index, DraftRow::empty_text());
                self.selected = Some(index);
                self.menu = None;
                self.error = None;
                return Outcome::FocusName(index);
            }
            Event::Remove => {
                if let Some(index) = self.selected {
                    self.confirming_removal = Some(index);
                    self.menu = None;
                    return Outcome::OpenConfirmation;
                }
            }
            Event::MoveFocus(reverse) => return Outcome::MoveDefinitionsFocus(reverse),
            Event::Name(index, name) if index < self.rows.len() => {
                self.rows[index].name = name;
                self.selected = Some(index);
                self.error = None;
                self.refresh_name_errors();
            }
            Event::Visible(index, visible) if index < self.rows.len() => {
                self.rows[index].visible = visible;
                self.selected = Some(index);
                self.menu = None;
                self.error = None;
            }
            Event::MinLength(index, value) if index < self.rows.len() => {
                match self.rows[index].kind {
                    DraftKind::Integer => self.rows[index].integer_min = value,
                    DraftKind::Number => self.rows[index].number_min = value,
                    _ => self.rows[index].min_length = value,
                }
                self.selected = Some(index);
                self.error = None;
            }
            Event::MaxLength(index, value) if index < self.rows.len() => {
                match self.rows[index].kind {
                    DraftKind::Integer => self.rows[index].integer_max = value,
                    DraftKind::Number => self.rows[index].number_max = value,
                    _ => self.rows[index].max_length = value,
                }
                self.selected = Some(index);
                self.error = None;
            }
            Event::DefaultValue(index, value) if index < self.rows.len() => {
                self.rows[index].default_value = value;
                self.selected = Some(index);
                self.error = None;
            }
            Event::Kind(index, kind) if index < self.rows.len() => {
                let row = &mut self.rows[index];
                if kind == DraftKind::Choice
                    && matches!(
                        row.kind,
                        DraftKind::Integer | DraftKind::Number | DraftKind::Currency
                    )
                    && row.choices.trim().is_empty()
                {
                    row.default_value.clear();
                }
                if row.kind == DraftKind::YesNo
                    && matches!(
                        kind,
                        DraftKind::Integer | DraftKind::Number | DraftKind::Currency
                    )
                {
                    match row.default_value.trim().to_ascii_lowercase().as_str() {
                        "no" | "false" => row.default_value = "0".to_owned(),
                        "yes" | "true" => row.default_value = "1".to_owned(),
                        _ => {}
                    }
                }
                if kind == DraftKind::Date && row.kind != kind {
                    row.default_value.clear();
                }
                if kind == DraftKind::YesNo && row.kind != kind && row.default_value.is_empty() {
                    row.default_value = "No".to_owned();
                }
                row.kind = kind;
                self.selected = Some(index);
                self.error = None;
            }
            Event::Reorder(up) => {
                if let Some(from) = self.selected {
                    let to = if up {
                        from.checked_sub(1)
                    } else {
                        (from + 1 < self.rows.len()).then_some(from + 1)
                    };
                    if let Some(to) = to {
                        self.rows.swap(from, to);
                        self.selected = Some(to);
                        self.menu = None;
                        return Outcome::FocusName(to);
                    }
                }
            }
            Event::DragStart(index) if index < self.rows.len() => {
                self.drag = Some(index);
                self.selected = Some(index);
                self.menu = None;
            }
            Event::Drop(to) if to < self.rows.len() => {
                if let Some(from) = self.drag.take() {
                    let item = self.rows.remove(from);
                    self.rows.insert(to, item);
                    self.selected = Some(to);
                }
            }
            Event::CancelDrag => self.drag = None,
            Event::OpenTypeSettings(index) => {
                if let Some(row) = self.rows.get(index) {
                    let focus = match row.kind {
                        DraftKind::Integer => {
                            let mut draft = IntegerType::default().edit_settings();
                            draft.min.clone_from(&row.integer_min);
                            draft.max.clone_from(&row.integer_max);
                            draft.default_value.clone_from(&row.default_value);
                            self.active_settings =
                                SettingsDialog::Integer(index, integer_settings::State::new(draft));
                            integer_settings::MINIMUM_INPUT_ID
                        }
                        DraftKind::YesNo => {
                            let mut draft = BooleanType::default().edit_settings();
                            draft.default_value.clone_from(&row.default_value);
                            self.active_settings =
                                SettingsDialog::Boolean(index, boolean_settings::State::new(draft));
                            boolean_settings::DEFAULT_INPUT_ID
                        }
                        DraftKind::Choice => {
                            let mut draft = ChoiceType::default().edit_settings();
                            draft.choices.clone_from(&row.choices);
                            draft.default_value.clone_from(&row.default_value);
                            self.active_settings =
                                SettingsDialog::Choice(index, choice_settings::State::new(draft));
                            choice_settings::CHOICES_INPUT_ID
                        }
                        DraftKind::Number => {
                            let mut draft = NumberType::default().edit_settings();
                            draft.precision.clone_from(&row.precision);
                            draft.min.clone_from(&row.number_min);
                            draft.max.clone_from(&row.number_max);
                            draft.default_value.clone_from(&row.default_value);
                            self.active_settings = SettingsDialog::Number(
                                index,
                                number_settings::State::new(draft, self.locale.clone()),
                            );
                            number_settings::PRECISION_INPUT_ID
                        }
                        DraftKind::Currency => {
                            let draft = currency_settings::Draft {
                                currency: row.currency,
                                format: row.currency_format,
                                precision: row.precision.clone(),
                                default_value: row.default_value.clone(),
                            };
                            self.active_settings = SettingsDialog::Currency(
                                index,
                                currency_settings::State::new(draft, self.locale.clone()),
                            );
                            currency_settings::CURRENCY_INPUT_ID
                        }
                        DraftKind::Date => {
                            let mut date = DateType::default();
                            if let Err(error) = date.load_settings(row.date_settings.clone()) {
                                self.error = Some(error);
                                return Outcome::None;
                            }
                            let draft = date.edit_settings();
                            self.active_settings =
                                SettingsDialog::Date(index, date_settings::State::new(draft));
                            date_settings::FORMAT_INPUT_ID
                        }
                        _ => return Outcome::None,
                    };
                    self.selected = Some(index);
                    self.menu = None;
                    return Outcome::FocusControl(focus);
                }
            }
            Event::Save => {
                for row in &mut self.rows {
                    row.name_touched = true;
                }
                self.refresh_name_errors();
                if let Some(index) = self.rows.iter().position(|row| row.name_error.is_some()) {
                    return Outcome::FocusName(index);
                }
                let mut definitions = self.original.clone();
                let mut removed = Vec::new();
                for index in (0..definitions.as_slice().len()).rev() {
                    let id = definitions.as_slice()[index].id;
                    if !self.rows.iter().any(|row| row.id == Some(id)) {
                        removed.push(id);
                        if let Err(error) = definitions.remove(index) {
                            self.error = Some(error.to_string());
                            return Outcome::None;
                        }
                    }
                }
                let names: Vec<_> = definitions
                    .as_slice()
                    .iter()
                    .map(|definition| {
                        self.rows
                            .iter()
                            .find(|row| row.id == Some(definition.id))
                            .expect("remaining definition exists in draft")
                            .name
                            .clone()
                    })
                    .collect();
                if let Err(error) = definitions.rename_all(&names) {
                    self.error = Some(error.to_string());
                    return Outcome::None;
                }
                for (to, row) in self.rows.iter().filter(|row| row.id.is_some()).enumerate() {
                    let from = definitions
                        .as_slice()
                        .iter()
                        .position(|definition| Some(definition.id) == row.id)
                        .expect("remaining definition exists in draft");
                    if let Err(error) = definitions.move_definition(from, to) {
                        self.error = Some(error.to_string());
                        return Outcome::None;
                    }
                }
                for (index, row) in self.rows.iter().enumerate() {
                    if row.id.is_none()
                        && let Err(error) = definitions.insert_text(index, &row.name)
                    {
                        self.error = Some(error.to_string());
                        return Outcome::None;
                    }
                    if let Err(error) = definitions.set_visible(index, row.visible) {
                        self.error = Some(error.to_string());
                        return Outcome::None;
                    }
                    let result = match row.kind {
                        DraftKind::Text => {
                            let parse_length = |value: &str| {
                                if value.trim().is_empty() {
                                    Ok(None)
                                } else {
                                    value.trim().parse::<usize>().map(Some)
                                }
                            };
                            let (Ok(min), Ok(max)) =
                                (parse_length(&row.min_length), parse_length(&row.max_length))
                            else {
                                self.error = Some(format!(
                                    "'{}': lengths must be non-negative whole numbers.",
                                    row.name
                                ));
                                return Outcome::None;
                            };
                            definitions.set_text_settings(
                                index,
                                min,
                                max,
                                row.default_value.clone(),
                            )
                        }
                        DraftKind::YesNo => {
                            definitions.set_yes_no_settings(index, row.default_value.clone())
                        }
                        DraftKind::Integer => {
                            let parse_bound = |value: &str| {
                                if value.trim().is_empty() {
                                    Ok(None)
                                } else {
                                    value.trim().parse::<i64>().map(Some)
                                }
                            };
                            let (Ok(min), Ok(max)) =
                                (parse_bound(&row.integer_min), parse_bound(&row.integer_max))
                            else {
                                self.error = Some(format!(
                                    "'{}': bounds must be signed 64-bit whole numbers.",
                                    row.name
                                ));
                                return Outcome::None;
                            };
                            definitions.set_integer_settings(
                                index,
                                min,
                                max,
                                row.default_value.clone(),
                            )
                        }
                        DraftKind::Number => {
                            let parsed = || -> Result<_, String> {
                                let locale = self.locale.as_ref().map_err(Clone::clone)?;
                                let precision =
                                    row.precision.trim().parse::<u32>().map_err(|_| {
                                        "precision must be a whole number between 0 and 9."
                                            .to_owned()
                                    })?;
                                let bound =
                                    |value: &str| -> Result<Option<rust_decimal::Decimal>, String> {
                                        if value.trim().is_empty() {
                                            return Ok(None);
                                        }
                                        let canonical = locale.parse(value)?;
                                        rust_decimal::Decimal::from_str_exact(&canonical)
                                            .map(Some)
                                            .map_err(|error| error.to_string())
                                    };
                                Ok((
                                    precision,
                                    bound(&row.number_min)?,
                                    bound(&row.number_max)?,
                                    locale.parse(&row.default_value)?,
                                ))
                            };
                            match parsed() {
                                Ok((precision, min, max, default)) => definitions
                                    .set_number_settings(index, precision, min, max, default),
                                Err(error) => Err(format!("'{}': {error}", row.name)),
                            }
                        }
                        DraftKind::Currency => {
                            let parsed = || -> Result<_, String> {
                                let locale = self.locale.as_ref().map_err(Clone::clone)?;
                                let precision = row
                                    .precision
                                    .trim()
                                    .parse::<u32>()
                                    .map_err(|_| "precision must be 0 or 2.".to_owned())?;
                                let default = locale.parse_currency(
                                    row.currency.0,
                                    row.currency_format.into(),
                                    &row.default_value,
                                )?;
                                Ok((precision, default))
                            };
                            match parsed() {
                                Ok((precision, default)) => definitions.set_currency_settings(
                                    index,
                                    row.currency.0,
                                    row.currency_format.into(),
                                    precision,
                                    default,
                                ),
                                Err(error) => Err(format!("'{}': {error}", row.name)),
                            }
                        }
                        DraftKind::Choice => definitions.set_choice_settings(
                            index,
                            row.choices.split(',').map(str::to_owned).collect(),
                            row.default_value.clone(),
                        ),
                        DraftKind::Date => {
                            definitions.set_date_presentation(index, row.date_settings.clone())
                        }
                    };
                    if let Err(error) = result {
                        self.error = Some(error);
                        return Outcome::None;
                    }
                }
                return Outcome::Save(definitions, removed);
            }
            Event::Cancel => return Outcome::Cancel,
            _ => {}
        }
        Outcome::None
    }
}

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
        panel(self.state)
    }
}

fn panel(state: &State) -> Element<'static, Event> {
    if let Some(index) = state.confirming_removal {
        if let Some(value) = remove_attribute_definition(state, index) {
            return value;
        }
    }
    let rows = get_rows(state);
    let columns = column_headers();
    let table = stdwidget_table(
        columns,
        rows,
        TableOptions {
            enabled: false,
            on_start_resize: None,
        },
    );
    let mut content = column![
        text("Attributes").size(22).color(INK),
        text(
            "Ctrl+Up/Down selects; Ctrl+Shift+Up/Down reorders; F2 inserts; F3 opens type settings; F4 removes; F9 saves."
        )
        .size(13)
        .color(INK),
        definition_button(
            "Type settings", 14, [8, 12],
            state.selected
                .filter(|index| matches!(state.rows[*index].kind, DraftKind::Integer | DraftKind::YesNo | DraftKind::Choice | DraftKind::Number | DraftKind::Currency | DraftKind::Date))
                .map(Event::OpenTypeSettings),
        ),
        scrollable(table)
            .direction(scrollable::Direction::Both {
                vertical: scrollable::Scrollbar::default(),
                horizontal: scrollable::Scrollbar::default(),
            })
            .height(DIALOG_CONTENT_HEIGHT)
            .width(Fill),
        row![
            definition_button("Insert", 15, DIALOG_ACTION_PADDING, Some(Event::Insert)),
            definition_button("Remove", 15, DIALOG_ACTION_PADDING, state.selected.map(|_| Event::Remove)),
            definition_button(
                "Up", 15, [10, 8],
                state.selected.filter(|index| *index > 0).map(|_| Event::Reorder(true)),
            ),
            definition_button(
                "Down", 15, [10, 8],
                state.selected.filter(|index| *index + 1 < state.rows.len()).map(|_| Event::Reorder(false)),
            ),
        ]
        .spacing(DIALOG_ACTION_SPACING),
    ]
    .spacing(DIALOG_SECTION_SPACING);
    if let Some(notice) = state.notice {
        content = content.push(text(notice).size(14).color(INK));
    }
    if let Some(error) = &state.error {
        content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
    }
    let parent = stdwidget_dialog::panel(
        stdwidget_dialog::DEFINITIONS_SCOPE,
        DIALOG_DEFINITIONS_WIDTH,
        DIALOG_DEFINITIONS_HEIGHT,
        content,
        stdwidget_dialog::save_cancel(Event::Save, Event::Cancel),
    );
    let child = match &state.active_settings {
        SettingsDialog::Integer(_, editor) => Some(editor.view().map(Event::IntegerSettings)),
        SettingsDialog::Boolean(_, editor) => Some(editor.view().map(Event::BooleanSettings)),
        SettingsDialog::Choice(_, editor) => Some(editor.view().map(Event::ChoiceSettings)),
        SettingsDialog::Number(_, editor) => Some(editor.view().map(Event::NumberSettings)),
        SettingsDialog::Currency(_, editor) => Some(editor.view().map(Event::CurrencySettings)),
        SettingsDialog::Date(_, editor) => Some(editor.view().map(Event::DateSettings)),
        SettingsDialog::Closed => None,
    };
    if let Some(child) = child {
        let overlay = container(opaque(child))
            .center_x(Fill)
            .center_y(Fill)
            .style(|_| {
                container::Style::default()
                    .background(Color::from_rgba(OVERLAY.r, OVERLAY.g, OVERLAY.b, 0.68))
            });
        stack![parent, opaque(overlay)]
            .width(DIALOG_DEFINITIONS_WIDTH)
            .into()
    } else {
        parent
    }
}

fn column_headers() -> Vec<TableColumn<'static, DisplayRow, Event>> {
    let columns = vec![
        TableColumn::new(column_header("", 35.0), 35.0, drag_cell),
        TableColumn::new(column_header("Name", 225.0), 225.0, name_cell),
        TableColumn::new(column_header("Type", 100.0), 100.0, type_cell),
        TableColumn::new(column_header("Settings", 100.0), 100.0, type_settings_cell),
        TableColumn::new(column_header("Currency", 200.0), 200.0, currency_cell),
        TableColumn::new(column_header("Format", 120.0), 120.0, currency_format_cell),
        TableColumn::new(column_header("Choices", 220.0), 220.0, choices_cell),
        TableColumn::new(column_header("Show", 70.0), 70.0, visible_cell),
        TableColumn::new(column_header("Min", 110.0), 110.0, min_length_cell),
        TableColumn::new(column_header("Max", 110.0), 110.0, max_length_cell),
        TableColumn::new(column_header("Precision", 100.0), 100.0, precision_cell),
        TableColumn::new(column_header("Default", 200.0), 200.0, default_cell),
    ];
    columns
}

fn get_rows(state: &State) -> Vec<DisplayRow> {
    let mut rows = Vec::new();
    for (index, item) in state.rows.iter().enumerate() {
        rows.push(DisplayRow::Definition {
            index,
            item: Box::new(item.clone()),
            selected: state.selected == Some(index),
        });
        if state.menu == Some(index) {
            rows.push(DisplayRow::Menu);
        }
    }
    rows
}

fn remove_attribute_definition(state: &State, index: usize) -> Option<Element<'static, Event>> {
    let name = &state.rows[index].name;
    Some(stdwidget_dialog::panel(
        stdwidget_dialog::CONFIRM_SCOPE,
        DIALOG_STANDARD_WIDTH,
        DIALOG_INFO_HEIGHT,
        column![
            text("Remove attribute?").size(22).color(INK),
            text(format!(
                "Remove '{name}' and its work-package values? Changes take effect only when you save."
            ))
            .size(15)
            .color(INK),
            text("Tab or Enter moves; Space selects; Escape cancels.").size(13).color(INK),
        ]
        .spacing(DIALOG_SECTION_SPACING),
        row![
            Space::new().width(Fill),
            stdwidget_dialog::action("Yes", Event::ConfirmRemove, true),
            stdwidget_dialog::action("No", Event::CancelRemove, false),
        ]
        .spacing(DIALOG_ACTION_SPACING),
    ))
}

#[derive(Clone)]
enum DisplayRow {
    Definition {
        index: usize,
        item: Box<DraftRow>,
        selected: bool,
    },
    Menu,
}

fn definition_button<Renderer: iced::advanced::text::Renderer + 'static>(
    label: &'static str,
    size: u32,
    padding: impl Into<iced::Padding>,
    event: Option<Event>,
) -> Element<'static, Event, iced::Theme, Renderer> {
    let content = button(text(label).size(size))
        .padding(padding)
        .style(|_, status| control_style(status, false, false))
        .on_press_maybe(event.clone())
        .into();
    match event {
        Some(event) => stdwidget_dialog::focusable_control(content, event),
        None => content,
    }
}

fn name_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => row![
            definition_button("Insert", 14, [6, 12], Some(Event::Insert)),
            definition_button("Remove", 14, [6, 12], Some(Event::Remove)),
        ]
        .spacing(6)
        .into(),
        DisplayRow::Definition { index, item, .. } => {
            let invalid = item.name_error.is_some();
            let name = text_input("Attribute name", &item.name)
                .id(definition_input_id(index))
                .on_input(move |value| Event::Name(index, value))
                .padding([8, 12])
                .size(14)
                .style(move |theme, status| {
                    let mut style = attribute_input_style(theme, status);
                    if invalid {
                        style.border.color = ERROR;
                    }
                    style
                })
                .width(Fill);
            let name = stdwidget_dialog::observe_blur(name, Event::NameBlur(item.name_key));
            let name = selectable_input(name, true, Event::Select(index));
            let mut field = column![name].spacing(DIALOG_FIELD_SPACING);
            if let Some(error) = &item.name_error {
                field = field.push(text(error.clone()).size(14).color(ERROR));
            }
            mouse_area(field)
                .on_right_press(Event::OpenMenu(index))
                .on_release(Event::Drop(index))
                .into()
        }
    }
}

fn type_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition { index, item, .. } => mouse_area(type_selector(index, item.kind))
            .on_right_press(Event::OpenMenu(index))
            .on_release(Event::Drop(index))
            .into(),
    }
}

fn type_selector<Renderer: iced::advanced::text::Renderer + 'static>(
    index: usize,
    kind: DraftKind,
) -> Element<'static, Event, iced::Theme, Renderer> {
    stdwidget_choice::focusable(
        vec![
            DraftKind::Text,
            DraftKind::YesNo,
            DraftKind::Integer,
            DraftKind::Number,
            DraftKind::Currency,
            DraftKind::Choice,
            DraftKind::Date,
        ],
        Some(kind),
        move |kind| Event::Kind(index, kind),
        None,
    )
}

fn type_settings_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Definition { index, item, .. }
            if matches!(
                item.kind,
                DraftKind::Integer
                    | DraftKind::YesNo
                    | DraftKind::Choice
                    | DraftKind::Number
                    | DraftKind::Currency
                    | DraftKind::Date
            ) =>
        {
            stdwidget_dialog::focusable_control(
                button(text("Edit...").size(14))
                    .padding([8, 12])
                    .width(Fill)
                    .style(|_, status| control_style(status, false, false))
                    .on_press(Event::OpenTypeSettings(index))
                    .into(),
                Event::OpenTypeSettings(index),
            )
        }
        _ => Space::new().into(),
    }
}

fn visible_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition { index, item, .. } => {
            mouse_area(visibility_control(index, item.visible))
                .on_release(Event::Drop(index))
                .into()
        }
    }
}

fn visibility_control<Renderer: iced::advanced::text::Renderer + 'static>(
    index: usize,
    visible: bool,
) -> Element<'static, Event, iced::Theme, Renderer> {
    stdwidget_dialog::focusable_control(
        container(checkbox(visible).on_toggle(move |value| Event::Visible(index, value)))
            .padding([8, 12])
            .into(),
        Event::Visible(index, !visible),
    )
}

fn drag_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition {
            index, selected, ..
        } => mouse_area(
            container(text("::").size(16).color(INK))
                .padding([8, 10])
                .width(Fill)
                .style(move |_| {
                    if selected {
                        container::Style::default().background(ACCENT_HOVER)
                    } else {
                        container::Style::default()
                    }
                }),
        )
        .on_press(Event::DragStart(index))
        .on_release(Event::Drop(index))
        .interaction(iced::mouse::Interaction::Grab)
        .into(),
    }
}

fn setting_cell(
    row: DisplayRow,
    get: impl FnOnce(&DraftRow) -> &str,
    event: fn(usize, String) -> Event,
) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition { index, item, .. } => mouse_area(
            text_input("", get(&item))
                .on_input(move |value| event(index, value))
                .padding([8, 12])
                .size(14)
                .style(attribute_input_style)
                .width(Fill),
        )
        .on_release(Event::Drop(index))
        .on_right_press(Event::OpenMenu(index))
        .into(),
    }
}

fn min_length_cell(row: DisplayRow) -> Element<'static, Event> {
    if let DisplayRow::Definition { index, item, .. } = &row
        && matches!(item.kind, DraftKind::Integer | DraftKind::Number)
    {
        return type_setting_cell(
            *index,
            if item.kind == DraftKind::Integer {
                &item.integer_min
            } else {
                &item.number_min
            },
        );
    }
    if matches!(&row, DisplayRow::Definition { item, .. } if matches!(item.kind, DraftKind::YesNo | DraftKind::Currency | DraftKind::Choice | DraftKind::Date))
    {
        return Space::new().into();
    }
    setting_cell(
        row,
        |item| match item.kind {
            DraftKind::Integer => &item.integer_min,
            DraftKind::Number => &item.number_min,
            _ => &item.min_length,
        },
        Event::MinLength,
    )
}

fn max_length_cell(row: DisplayRow) -> Element<'static, Event> {
    if let DisplayRow::Definition { index, item, .. } = &row
        && matches!(item.kind, DraftKind::Integer | DraftKind::Number)
    {
        return type_setting_cell(
            *index,
            if item.kind == DraftKind::Integer {
                &item.integer_max
            } else {
                &item.number_max
            },
        );
    }
    if matches!(&row, DisplayRow::Definition { item, .. } if matches!(item.kind, DraftKind::YesNo | DraftKind::Currency | DraftKind::Choice | DraftKind::Date))
    {
        return Space::new().into();
    }
    setting_cell(
        row,
        |item| match item.kind {
            DraftKind::Integer => &item.integer_max,
            DraftKind::Number => &item.number_max,
            _ => &item.max_length,
        },
        Event::MaxLength,
    )
}

fn precision_cell(row: DisplayRow) -> Element<'static, Event> {
    if let DisplayRow::Definition { index, item, .. } = &row
        && matches!(item.kind, DraftKind::Number | DraftKind::Currency)
    {
        return type_setting_cell(*index, &item.precision);
    }
    Space::new().into()
}

fn currency_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Definition { index, item, .. } if item.kind == DraftKind::Currency => {
            type_setting_cell(index, &item.currency.to_string())
        }
        _ => Space::new().into(),
    }
}

fn currency_format_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Definition { index, item, .. } if item.kind == DraftKind::Currency => {
            type_setting_cell(index, &item.currency_format.to_string())
        }
        _ => Space::new().into(),
    }
}

fn default_cell(row: DisplayRow) -> Element<'static, Event> {
    if matches!(&row, DisplayRow::Definition { item, .. } if item.kind == DraftKind::Date) {
        return Space::new().into();
    }
    if let DisplayRow::Definition { index, item, .. } = &row
        && matches!(
            item.kind,
            DraftKind::Integer
                | DraftKind::YesNo
                | DraftKind::Choice
                | DraftKind::Number
                | DraftKind::Currency
        )
    {
        return type_setting_cell(*index, &item.default_value);
    }
    setting_cell(row, |item| &item.default_value, Event::DefaultValue)
}

fn type_setting_cell(index: usize, value: &str) -> Element<'static, Event> {
    let label = if value.is_empty() {
        "Set...".to_owned()
    } else {
        value.to_owned()
    };
    button(text(label).size(14))
        .padding([8, 12])
        .width(Fill)
        .style(|_, status| control_style(status, false, false))
        .on_press(Event::OpenTypeSettings(index))
        .into()
}

fn choices_cell(row: DisplayRow) -> Element<'static, Event> {
    if let DisplayRow::Definition { index, item, .. } = &row
        && item.kind == DraftKind::Choice
    {
        return type_setting_cell(*index, &item.choices);
    }
    Space::new().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_settings_dialogs_are_mounted_after_opening() {
        use iced::advanced::widget::Tree;

        fn widget_count(tree: &Tree) -> usize {
            1 + tree.children.iter().map(widget_count).sum::<usize>()
        }

        for kind in [
            DraftKind::YesNo,
            DraftKind::Integer,
            DraftKind::Choice,
            DraftKind::Number,
            DraftKind::Currency,
            DraftKind::Date,
        ] {
            let mut state = State::new(&AttributeDefinitions::default());
            assert_eq!(state.active_settings.index(), None);
            state.update(Event::Kind(0, kind));
            assert!(matches!(
                state.update(Event::OpenTypeSettings(0)),
                Outcome::FocusControl(_)
            ));
            assert_eq!(state.active_settings.index(), Some(0));

            let open_count = widget_count(&Tree::new(&panel(&state)));
            state.update(Event::Cancel);
            assert_eq!(state.active_settings.index(), None);
            let closed_count = widget_count(&Tree::new(&panel(&state)));
            assert!(
                open_count > closed_count,
                "{kind:?} settings must be mounted when opened and removed on cancellation"
            );
        }
    }

    #[test]
    fn active_settings_blocks_other_dialogs_and_preserves_its_draft() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Flag").unwrap();
        definitions.insert_text(1, "Count").unwrap();
        let mut state = State::new(&definitions);
        state.update(Event::Kind(0, DraftKind::YesNo));
        state.update(Event::Kind(1, DraftKind::Integer));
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
        assert!(matches!(
            state.active_settings,
            SettingsDialog::Boolean(0, _)
        ));
        assert!(matches!(
            state.update(Event::BooleanSettings(boolean_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(state.rows[0].default_value, "Yes");
        assert!(matches!(state.active_settings, SettingsDialog::Closed));
        assert_eq!(state.active_settings.index(), None);
        assert!(matches!(
            state.update(Event::OpenTypeSettings(1)),
            Outcome::FocusControl(integer_settings::MINIMUM_INPUT_ID)
        ));
        assert!(matches!(
            state.active_settings,
            SettingsDialog::Integer(1, _)
        ));
        assert_eq!(state.active_settings.index(), Some(1));
    }

    #[test]
    fn empty_definitions_create_one_untouched_text_draft_focused_at_zero() {
        let definitions = AttributeDefinitions::default();
        let state = State::with_locale(&definitions, NumberLocale::new("en-US"));

        assert_eq!(state.rows.len(), 1);
        assert_eq!(state.selected, Some(0));
        let row = &state.rows[0];
        assert_eq!(row.id, None);
        assert_eq!(row.name, "");
        assert!(!row.name_touched);
        assert_eq!(row.name_error, None);
        assert!(row.visible);
        assert_eq!(row.kind, DraftKind::Text);
        assert_eq!(row.precision, "2");
        assert_eq!(row.currency, CurrencyChoice(iso_currency::Currency::USD));
        assert_eq!(row.currency_format, CurrencyFormatChoice::Symbol);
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
        assert!(state.rows.iter().all(|row| row.id.is_some()));
    }

    #[test]
    fn empty_draft_save_validates_blur_and_save_without_mutating_originals() {
        let definitions = AttributeDefinitions::default();
        let mut state = State::new(&definitions);

        let key = state.rows[0].name_key;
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
        assert_eq!(row.id, None);
        assert_eq!(row.name, "");
        assert!(!row.name_touched);
        assert!(row.visible);
        assert_eq!(row.kind, DraftKind::Text);
        assert_eq!(row.precision, "2");
        assert_eq!(row.default_value, "");
    }

    #[test]
    fn reopening_empty_definitions_creates_a_fresh_draft_key() {
        let definitions = AttributeDefinitions::default();
        let first = State::new(&definitions);
        let first_key = first.rows[0].name_key;
        let second = State::new(&definitions);

        assert_ne!(first_key, second.rows[0].name_key);
        assert_eq!(second.rows.len(), 1);
        assert_eq!(second.rows[0].name, "");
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
        state.update(Event::NameBlur(state.rows[0].name_key));
        assert_eq!(
            state.rows[0].name_error.as_deref(),
            Some("Attribute name cannot be empty.")
        );
        state.update(Event::Name(0, " Second ".into()));
        state.update(Event::NameBlur(state.rows[1].name_key));
        assert!(state.rows.iter().all(|row| row.name_error.is_some()));
        state.update(Event::Name(1, "Other".into()));
        assert!(state.rows.iter().all(|row| row.name_error.is_none()));
        state.update(Event::Name(0, String::new()));
        let moved_key = state.rows[0].name_key;
        state.update(Event::Select(0));
        state.update(Event::Reorder(false));
        state.update(Event::NameBlur(moved_key));
        assert_eq!(state.rows[1].name, "");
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
        let key = state.rows[0].name_key;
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
        state.update(Event::Kind(0, DraftKind::YesNo));
        state.update(Event::OpenTypeSettings(0));
        state.update(Event::NameBlur(state.rows[0].name_key));
        assert!(matches!(state.active_settings, SettingsDialog::Boolean(..)));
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

        let mut controls: Element<'_, Event, Theme, ()> = row![
            definition_button("Insert", 15, [8, 12], Some(Event::Insert)),
            definition_button("Remove", 15, [8, 12], None),
            visibility_control(0, true),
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
        state.update(choose(type_selector(1, DraftKind::Text), 4));
        assert_eq!(state.rows[1].kind, DraftKind::Currency);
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
        assert_eq!(state.rows[1].currency, second);
        assert_eq!(state.rows[1].currency_format, CurrencyFormatChoice::Code);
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
        assert!(matches!(draft.active_settings, SettingsDialog::Date(..)));
        assert_eq!(
            draft.rows[0].date_settings.presentation,
            DatePresentation::Medium
        );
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
        assert_eq!(
            restored.rows[0].date_settings.presentation,
            DatePresentation::Custom("mmm/yy".into())
        );
    }

    #[test]
    fn date_dialog_is_modal_and_parent_save_stages_creation() {
        let mut definitions = AttributeDefinitions::default();
        let id = definitions.insert_text(0, "Due").unwrap();
        let mut draft = State::new(&definitions);
        draft.update(Event::Kind(0, DraftKind::Date));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl(date_settings::FORMAT_INPUT_ID)
        ));
        assert!(matches!(
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::Enter),
                keyboard::Modifiers::CTRL
            ),
            Some(Event::DateSettings(date_settings::Event::Dialog(
                DialogAction::Save
            )))
        ));
        assert!(matches!(
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::Escape),
                keyboard::Modifiers::empty()
            ),
            Some(Event::DateSettings(date_settings::Event::Dialog(
                DialogAction::Cancel
            )))
        ));
        assert!(matches!(
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::Tab),
                keyboard::Modifiers::empty()
            ),
            Some(Event::DateSettings(date_settings::Event::Dialog(
                DialogAction::MoveFocus(false)
            )))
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
        assert_eq!(State::new(&saved).rows[0].kind, DraftKind::Date);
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
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::Tab),
                keyboard::Modifiers::default()
            ),
            Some(Event::BooleanSettings(boolean_settings::Event::Dialog(
                DialogAction::MoveFocus(false)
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
        assert!(matches!(draft.active_settings, SettingsDialog::Boolean(..)));
        assert_eq!(draft.rows[0].default_value, "No");
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(matches!(
            draft.update(Event::BooleanSettings(boolean_settings::Event::Dialog(
                DialogAction::Cancel
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(draft.rows[0].default_value, "No");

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
        assert_eq!(draft.rows[0].default_value, "Yes");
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
            Outcome::None
        ));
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
        assert_eq!(draft.rows[1].integer_max, "5");
        assert!(matches!(
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::F3),
                keyboard::Modifiers::default()
            ),
            Some(Event::OpenTypeSettings(1))
        ));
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
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::Tab),
                keyboard::Modifiers::default()
            ),
            Some(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::MoveFocus(false)
            )))
        ));
        assert!(matches!(
            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::MoveFocus(false)
            ))),
            Outcome::MoveIntegerFocus(false)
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
        assert!(matches!(draft.active_settings, SettingsDialog::Integer(..)));
        assert_eq!(draft.rows[0].integer_min, "0");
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
        assert_eq!(draft.rows[0].integer_min, "0");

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
        assert_eq!(draft.rows[0].integer_min, "4");
        assert_eq!(draft.rows[0].default_value, "5");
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
    fn settings_keyboard_shortcuts_route_to_the_active_dialog() {
        use keyboard::{Key, Modifiers, key::Named};
        for kind in [
            DraftKind::Integer,
            DraftKind::Number,
            DraftKind::Currency,
            DraftKind::YesNo,
            DraftKind::Choice,
            DraftKind::Date,
        ] {
            let mut definitions = AttributeDefinitions::default();
            definitions.insert_text(0, "Value").unwrap();
            let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
            draft.update(Event::Kind(0, kind));
            draft.update(Event::OpenTypeSettings(0));
            if kind == DraftKind::Choice {
                draft.update(Event::ChoiceSettings(choice_settings::Event::Choices(
                    "Ready".into(),
                )));
            }
            for (key, modifiers, reverse) in [
                (Named::Enter, Modifiers::empty(), false),
                (Named::ArrowDown, Modifiers::empty(), false),
                (Named::ArrowUp, Modifiers::empty(), true),
                (Named::Tab, Modifiers::empty(), false),
                (Named::Tab, Modifiers::SHIFT, true),
            ] {
                let event = draft.key_event(&Key::Named(key), modifiers).unwrap();
                let outcome = draft.update(event);
                assert!(match (kind, outcome) {
                    (DraftKind::Integer, Outcome::MoveIntegerFocus(actual))
                    | (DraftKind::Number, Outcome::MoveNumberFocus(actual)) => actual == reverse,
                    (DraftKind::Currency, Outcome::MoveCurrencyFocus(actual)) => actual == reverse,
                    (DraftKind::YesNo, Outcome::MoveBooleanFocus(actual)) => actual == reverse,
                    (DraftKind::Choice, Outcome::MoveChoiceFocus(actual)) => actual == reverse,
                    (DraftKind::Date, Outcome::MoveDateFocus(actual)) => actual == reverse,
                    _ => false,
                });
            }
            assert!(
                draft
                    .key_event(&Key::Named(Named::ArrowDown), Modifiers::ALT)
                    .is_none()
            );
            assert!(
                draft
                    .key_event(&Key::Named(Named::F9), Modifiers::empty())
                    .is_none()
            );
            let save = draft
                .key_event(&Key::Named(Named::Enter), Modifiers::CTRL)
                .unwrap();
            assert!(matches!(
                (kind, &save),
                (
                    DraftKind::Integer,
                    Event::IntegerSettings(integer_settings::Event::Dialog(DialogAction::Save))
                ) | (
                    DraftKind::Number,
                    Event::NumberSettings(number_settings::Event::Dialog(DialogAction::Save))
                ) | (
                    DraftKind::Currency,
                    Event::CurrencySettings(currency_settings::Event::Dialog(DialogAction::Save))
                ) | (
                    DraftKind::YesNo,
                    Event::BooleanSettings(boolean_settings::Event::Dialog(DialogAction::Save))
                ) | (
                    DraftKind::Choice,
                    Event::ChoiceSettings(choice_settings::Event::Dialog(DialogAction::Save))
                ) | (
                    DraftKind::Date,
                    Event::DateSettings(date_settings::Event::Dialog(DialogAction::Save))
                )
            ));
            assert!(matches!(draft.update(save), Outcome::FocusName(0)));
            assert!(matches!(
                draft.update(Event::OpenTypeSettings(0)),
                Outcome::FocusControl(_)
            ));
            let cancel = draft
                .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                .unwrap();
            assert!(matches!(
                (kind, &cancel),
                (
                    DraftKind::Integer,
                    Event::IntegerSettings(integer_settings::Event::Dialog(DialogAction::Cancel))
                ) | (
                    DraftKind::Number,
                    Event::NumberSettings(number_settings::Event::Dialog(DialogAction::Cancel))
                ) | (
                    DraftKind::Currency,
                    Event::CurrencySettings(currency_settings::Event::Dialog(DialogAction::Cancel))
                ) | (
                    DraftKind::YesNo,
                    Event::BooleanSettings(boolean_settings::Event::Dialog(DialogAction::Cancel))
                ) | (
                    DraftKind::Choice,
                    Event::ChoiceSettings(choice_settings::Event::Dialog(DialogAction::Cancel))
                ) | (
                    DraftKind::Date,
                    Event::DateSettings(date_settings::Event::Dialog(DialogAction::Cancel))
                )
            ));
            assert!(matches!(draft.update(cancel), Outcome::FocusName(0)));
            assert!(matches!(
                draft.key_event(&Key::Named(Named::F9), Modifiers::empty()),
                Some(Event::Save)
            ));
        }
    }

    #[test]
    fn yes_no_defaults_convert_when_changing_to_numeric_types() {
        for (boolean, numeric) in [("No", "0"), ("Yes", "1"), ("", "")] {
            for kind in [DraftKind::Integer, DraftKind::Number, DraftKind::Currency] {
                let mut definitions = AttributeDefinitions::default();
                definitions.insert_text(0, "Value").unwrap();
                definitions.set_yes_no_settings(0, boolean.into()).unwrap();
                let mut draft = State::with_locale(&definitions, NumberLocale::new("de-DE"));
                draft.update(Event::Kind(0, kind));
                assert_eq!(draft.rows[0].default_value, numeric);
                match kind {
                    DraftKind::Integer => {
                        draft.update(Event::OpenTypeSettings(0));
                        assert!(matches!(
                            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                                DialogAction::Save
                            ))),
                            Outcome::FocusName(0)
                        ));
                    }
                    DraftKind::Number => {
                        draft.update(Event::OpenTypeSettings(0));
                        assert!(matches!(
                            draft.update(Event::NumberSettings(number_settings::Event::Dialog(
                                DialogAction::Save
                            ))),
                            Outcome::FocusName(0)
                        ));
                    }
                    DraftKind::Currency => {}
                    _ => unreachable!(),
                }
                let Outcome::Save(saved, _) = draft.update(Event::Save) else {
                    panic!("numeric default should save: {:?}", draft.error);
                };
                let expected = if numeric.is_empty() || kind == DraftKind::Integer {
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
    fn numeric_conversion_does_not_replace_non_boolean_or_invalid_defaults() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Value").unwrap();
        let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
        draft.update(Event::DefaultValue(0, "No".into()));
        draft.update(Event::Kind(0, DraftKind::Number));
        draft.update(Event::OpenTypeSettings(0));
        assert!(matches!(
            draft.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(matches!(draft.active_settings, SettingsDialog::Number(..)));
        assert_eq!(draft.rows[0].default_value, "No");

        let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
        draft.update(Event::Kind(0, DraftKind::YesNo));
        draft.update(Event::DefaultValue(0, "invalid".into()));
        draft.update(Event::Kind(0, DraftKind::Integer));
        assert_eq!(draft.rows[0].default_value, "invalid");
        draft.update(Event::OpenTypeSettings(0));
        assert!(matches!(
            draft.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        assert!(matches!(draft.active_settings, SettingsDialog::Integer(..)));
    }

    #[test]
    fn choice_draft_validates_and_round_trips() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Status").unwrap();
        let mut draft = State::new(&definitions);
        draft.update(Event::Kind(0, DraftKind::Choice));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl("choice-settings-choices")
        ));
        assert!(matches!(
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::Tab),
                keyboard::Modifiers::default()
            ),
            Some(Event::ChoiceSettings(choice_settings::Event::Dialog(
                DialogAction::MoveFocus(false)
            )))
        ));
        assert!(matches!(
            draft.update(Event::ChoiceSettings(choice_settings::Event::Dialog(
                DialogAction::MoveFocus(false)
            ))),
            Outcome::MoveChoiceFocus(false)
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
        assert!(matches!(draft.active_settings, SettingsDialog::Choice(..)));
        assert!(draft.rows[0].choices.is_empty());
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
        assert_eq!(draft.rows[0].choices, "Open, Done");
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid choices should save: {:?}", draft.error);
        };
        assert_eq!(saved.as_slice()[0].default_value, "Done");
        assert_eq!(State::new(&saved).rows[0].choices, "Open, Done");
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
        draft.update(Event::Kind(0, DraftKind::Choice));
        assert_eq!(draft.rows[0].default_value, "");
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
        draft.update(Event::Kind(0, DraftKind::Currency));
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
        assert!(matches!(
            draft.active_settings,
            SettingsDialog::Currency(..)
        ));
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
        assert_eq!(restored.rows[0].default_value, "1,24");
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
        assert_eq!(
            cancelled.rows[0].currency,
            CurrencyChoice(iso_currency::Currency::EUR)
        );
        assert_eq!(cancelled.rows[0].default_value, "1,24");
        assert_eq!(saved.as_slice()[0].default_value, "1.24");
    }

    #[test]
    fn number_settings_use_regional_input_and_round_trip() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        let mut draft = State::with_locale(&definitions, NumberLocale::new("de-DE"));
        draft.update(Event::Kind(0, DraftKind::Number));
        assert!(matches!(
            draft.update(Event::OpenTypeSettings(0)),
            Outcome::FocusControl("number-settings-precision")
        ));
        assert!(matches!(
            draft.key_event(
                &keyboard::Key::Named(keyboard::key::Named::Tab),
                keyboard::Modifiers::SHIFT
            ),
            Some(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::MoveFocus(true)
            )))
        ));
        assert!(matches!(
            draft.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::MoveFocus(true)
            ))),
            Outcome::MoveNumberFocus(true)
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
        assert_eq!(draft.rows[0].default_value, "1,24");
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid Number settings should save: {:?}", draft.error);
        };
        assert_eq!(saved.as_slice()[0].default_value, "1.24");
        let restored = State::with_locale(&saved, NumberLocale::new("de-DE"));
        assert_eq!(restored.rows[0].number_min, "-1,50");
        assert_eq!(restored.rows[0].default_value, "1,24");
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
        assert!(matches!(
            invalid.active_settings,
            SettingsDialog::Number(..)
        ));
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
        assert_eq!(invalid.rows[0].number_min, "-1,50");
        assert_eq!(invalid.rows[0].default_value, "1,24");
    }

    #[test]
    fn number_blur_validation_routes_through_the_definitions_editor() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
        draft.update(Event::Kind(0, DraftKind::Number));
        draft.update(Event::OpenTypeSettings(0));
        draft.update(Event::NumberSettings(number_settings::Event::Minimum(
            "not a number".into(),
        )));
        draft.update(Event::NumberSettings(number_settings::Event::Blur(
            number_settings::Field::Minimum,
        )));
        let SettingsDialog::Number(_, settings) = &draft.active_settings else {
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
        let SettingsDialog::Number(_, settings) = &draft.active_settings else {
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
        assert!(draft.rows[0].number_min.is_empty());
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
    fn text_settings_are_validated_in_the_draft() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Name").unwrap();
        let mut draft = State::new(&definitions);
        draft.update(Event::MinLength(0, "bad".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::MinLength(0, "3".into()));
        draft.update(Event::MaxLength(0, "2".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::MaxLength(0, "5".into()));
        draft.update(Event::DefaultValue(0, "x".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::DefaultValue(0, "Good".into()));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid text settings should save")
        };
        assert_eq!(saved.as_slice()[0].default_value, "Good");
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
