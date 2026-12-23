//! Defines attribute identities, types, settings, and value validation.

mod boolean;
mod choice;
mod currency;
mod date;
mod integer;
mod number;
mod text;

pub use boolean::{BooleanSettings, BooleanSettingsDraft, BooleanType};
use choice::ChoiceSettingsError;
pub use choice::{ChoiceSettings, ChoiceSettingsDraft, ChoiceType};
pub use currency::{CurrencySettings, CurrencySettingsDraft};
pub use date::{DateFormat, DatePresentation, DateSettings, DateSettingsDraft, DateType};
use integer::IntegerSettingsError;
pub use integer::{IntegerSettings, IntegerSettingsDraft, IntegerType};
use number::NumberSettingsError;
pub use number::{NumberSettings, NumberSettingsDraft, NumberType};
pub use text::{TextSettings, TextSettingsDraft, TextType};

use rust_decimal::Decimal;
use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

/// Defines type-specific settings, editing state, and value normalization.
pub trait AttributeDefinitionType {
    /// Validated settings stored by this type.
    type Settings;
    /// Editable, potentially invalid settings state.
    type Editor;

    /// Returns the stable name used to identify this type.
    fn type_name(&self) -> &'static str;
    /// Returns the current settings.
    fn settings(&self) -> Self::Settings;
    /// Validates and replaces the current settings.
    fn load_settings(&mut self, settings: Self::Settings) -> Result<(), String>;
    /// Creates an independent draft for editing the settings.
    fn edit_settings(&self) -> Self::Editor;
    /// Validates and normalizes a value according to the current settings.
    fn normalize_value(&self, value: &str) -> Result<String, String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeId(Uuid);

impl AttributeId {
    /// Creates a new UUID-backed attribute identity.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Restores an attribute identity from its persisted UUID.
    pub fn from_persisted(value: &str) -> Result<Self, uuid::Error> {
        value.parse()
    }
}

impl Default for AttributeId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for AttributeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for AttributeId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(value).map(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeDefinition {
    pub id: AttributeId,
    pub name: String,
    pub kind: AttributeType,
    pub visible: bool,
    pub default_value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttributeDefinitions {
    definitions: Vec<AttributeDefinition>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefinitionError {
    InvalidIndex(usize),
    EmptyName,
    DuplicateName(String),
    NameCount { expected: usize, actual: usize },
}

impl fmt::Display for DefinitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidIndex(index) => write!(formatter, "Invalid attribute index {index}."),
            Self::EmptyName => write!(formatter, "Attribute name cannot be empty."),
            Self::DuplicateName(name) => {
                write!(formatter, "Attribute name '{name}' appears more than once.")
            }
            Self::NameCount { expected, actual } => write!(
                formatter,
                "Expected {expected} attribute names, received {actual}."
            ),
        }
    }
}

impl std::error::Error for DefinitionError {}

impl AttributeDefinitions {
    /// Returns the ordered attribute definitions.
    pub fn as_slice(&self) -> &[AttributeDefinition] {
        &self.definitions
    }

    /// Replaces the ordered definitions after validating every name.
    pub fn replace_all(
        &mut self,
        definitions: Vec<AttributeDefinition>,
    ) -> Result<(), DefinitionError> {
        let names = definitions
            .iter()
            .map(|definition| definition.name.clone())
            .collect::<Vec<_>>();
        let mut seen = HashSet::new();
        for name in &names {
            let name = name.trim();
            if name.is_empty() {
                return Err(DefinitionError::EmptyName);
            }
            if !seen.insert(name) {
                return Err(DefinitionError::DuplicateName(name.to_owned()));
            }
        }
        self.definitions = definitions
            .into_iter()
            .zip(names)
            .map(|(mut definition, name)| {
                definition.name = name.trim().to_owned();
                if matches!(&definition.kind, AttributeType::Text { .. }) {
                    definition.default_value.clear();
                }
                definition
            })
            .collect();
        Ok(())
    }

    /// Inserts a text definition at an index after validating its name.
    pub fn insert_text(
        &mut self,
        index: usize,
        name: &str,
    ) -> Result<AttributeId, DefinitionError> {
        if index > self.definitions.len() {
            return Err(DefinitionError::InvalidIndex(index));
        }
        let name = name.trim();
        if name.is_empty() {
            return Err(DefinitionError::EmptyName);
        }
        if self
            .definitions
            .iter()
            .any(|definition| definition.name == name)
        {
            return Err(DefinitionError::DuplicateName(name.to_owned()));
        }
        let definition = AttributeDefinition::text(name.to_owned());
        let id = definition.id;
        self.definitions.insert(index, definition);
        Ok(id)
    }

    /// Removes and returns the definition at an index.
    pub fn remove(&mut self, index: usize) -> Result<AttributeDefinition, DefinitionError> {
        if index >= self.definitions.len() {
            return Err(DefinitionError::InvalidIndex(index));
        }
        Ok(self.definitions.remove(index))
    }

    /// Changes whether a definition is visible in the table.
    pub fn set_visible(&mut self, index: usize, visible: bool) -> Result<(), DefinitionError> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or(DefinitionError::InvalidIndex(index))?;
        definition.visible = visible;
        Ok(())
    }

    /// Moves a definition between positions while preserving its identity.
    pub fn move_definition(&mut self, from: usize, to: usize) -> Result<(), DefinitionError> {
        if from >= self.definitions.len() {
            return Err(DefinitionError::InvalidIndex(from));
        }
        if to >= self.definitions.len() {
            return Err(DefinitionError::InvalidIndex(to));
        }
        let definition = self.definitions.remove(from);
        self.definitions.insert(to, definition);
        Ok(())
    }

    /// Validates and applies text constraints, clearing any legacy default.
    pub fn set_text_settings(
        &mut self,
        index: usize,
        min_length: Option<usize>,
        max_length: Option<usize>,
    ) -> Result<(), String> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or_else(|| format!("Invalid attribute index {index}."))?;
        let mut text = TextType::default();
        text.load_settings(TextSettings {
            min_length,
            max_length,
        })
        .map_err(|error| format!("'{}': {error}", definition.name))?;
        let settings = text.settings();
        let mut candidate = definition.clone();
        candidate.kind = AttributeType::Text {
            min_length: settings.min_length,
            max_length: settings.max_length,
        };
        candidate.default_value.clear();
        *definition = candidate;
        Ok(())
    }

    /// Validates and applies yes/no settings and the default value.
    pub fn set_yes_no_settings(
        &mut self,
        index: usize,
        default_value: String,
    ) -> Result<(), String> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or_else(|| format!("Invalid attribute index {index}."))?;
        let mut boolean = BooleanType::default();
        boolean
            .load_settings(BooleanSettings { default_value })
            .map_err(|error| format!("'{}' default: {error}", definition.name))?;
        let mut candidate = definition.clone();
        candidate.kind = AttributeType::YesNo;
        candidate.default_value = boolean.settings().default_value;
        *definition = candidate;
        Ok(())
    }

    /// Applies the initial Date settings with an empty default.
    pub fn set_date_settings(&mut self, index: usize) -> Result<(), String> {
        self.set_date_presentation(index, DateSettings::default())
    }

    /// Validates and applies Date presentation without changing stored values.
    pub fn set_date_presentation(
        &mut self,
        index: usize,
        settings: DateSettings,
    ) -> Result<(), String> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or_else(|| format!("Invalid attribute index {index}."))?;
        let mut date = DateType::default();
        date.load_settings(settings)
            .map_err(|error| format!("'{}': {error}", definition.name))?;
        let settings = date.settings();
        definition.kind = AttributeType::Date {
            presentation: settings.presentation,
            min: settings.min,
            max: settings.max,
        };
        definition.default_value = settings.default_value;
        Ok(())
    }

    /// Validates and applies integer bounds and the default value.
    pub fn set_integer_settings(
        &mut self,
        index: usize,
        min: Option<i64>,
        max: Option<i64>,
        default_value: String,
    ) -> Result<(), String> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or_else(|| format!("Invalid attribute index {index}."))?;
        let mut integer = IntegerType::default();
        integer
            .load_settings_detailed(IntegerSettings {
                min,
                max,
                default_value,
            })
            .map_err(|error| match error {
                IntegerSettingsError::InvalidRange => {
                    format!("'{}': minimum exceeds maximum.", definition.name)
                }
                IntegerSettingsError::InvalidDefault(error) => {
                    format!("'{}' default: {error}", definition.name)
                }
            })?;
        let settings = integer.settings();
        let mut candidate = definition.clone();
        candidate.kind = AttributeType::Integer {
            min: settings.min,
            max: settings.max,
        };
        candidate.default_value = settings.default_value;
        *definition = candidate;
        Ok(())
    }

    /// Validates and applies decimal precision, bounds, and default value.
    pub fn set_number_settings(
        &mut self,
        index: usize,
        precision: u32,
        min: Option<Decimal>,
        max: Option<Decimal>,
        default_value: String,
    ) -> Result<(), String> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or_else(|| format!("Invalid attribute index {index}."))?;
        let mut number = NumberType::default();
        number
            .load_settings_detailed(NumberSettings {
                precision,
                min,
                max,
                default_value,
            })
            .map_err(|error| match error {
                NumberSettingsError::Precision => {
                    format!("'{}': precision must be between 0 and 9.", definition.name)
                }
                NumberSettingsError::Range => {
                    format!("'{}': minimum exceeds maximum.", definition.name)
                }
                NumberSettingsError::Default(error) => {
                    format!("'{}' default: {error}", definition.name)
                }
            })?;
        let settings = number.settings();
        let mut candidate = definition.clone();
        candidate.kind = AttributeType::Number {
            precision: settings.precision,
            min: settings.min,
            max: settings.max,
        };
        candidate.default_value = settings.default_value;
        *definition = candidate;
        Ok(())
    }

    /// Validates and applies currency formatting, precision, and default value.
    pub fn set_currency_settings(
        &mut self,
        index: usize,
        currency: iso_currency::Currency,
        format: CurrencyFormat,
        precision: u32,
        default_value: String,
    ) -> Result<(), String> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or_else(|| format!("Invalid attribute index {index}."))?;
        currency::validate_precision(precision)
            .map_err(|error| format!("'{}': {error}", definition.name))?;
        let mut candidate = definition.clone();
        candidate.kind = AttributeType::Currency {
            currency,
            format,
            precision,
        };
        candidate.default_value = candidate
            .normalize_value(&default_value)
            .map_err(|error| format!("'{}' default: {error}", candidate.name))?;
        *definition = candidate;
        Ok(())
    }

    /// Validates and applies choice options and the default value.
    pub fn set_choice_settings(
        &mut self,
        index: usize,
        choices: Vec<String>,
        default_value: String,
    ) -> Result<(), String> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or_else(|| format!("Invalid attribute index {index}."))?;
        let mut choice = ChoiceType::default();
        choice
            .load_settings_detailed(ChoiceSettings {
                choices,
                default_value,
            })
            .map_err(|error| match error {
                ChoiceSettingsError::InvalidChoices(error) => {
                    format!("'{}': {error}", definition.name)
                }
                ChoiceSettingsError::InvalidDefault(error) => {
                    format!("'{}' default: {error}", definition.name)
                }
            })?;
        let settings = choice.settings();
        let mut candidate = definition.clone();
        candidate.kind = AttributeType::Choice {
            choices: settings.choices,
        };
        candidate.default_value = settings.default_value;
        *definition = candidate;
        Ok(())
    }

    /// Atomically renames the ordered definitions after validating all names.
    pub fn rename_all(&mut self, names: &[String]) -> Result<(), DefinitionError> {
        if names.len() != self.definitions.len() {
            return Err(DefinitionError::NameCount {
                expected: self.definitions.len(),
                actual: names.len(),
            });
        }
        let mut seen = HashSet::new();
        for name in names {
            let name = name.trim();
            if name.is_empty() {
                return Err(DefinitionError::EmptyName);
            }
            if !seen.insert(name) {
                return Err(DefinitionError::DuplicateName(name.to_owned()));
            }
        }
        for (definition, name) in self.definitions.iter_mut().zip(names) {
            definition.name = name.trim().to_owned();
        }
        Ok(())
    }

    /// Matches workbook names to existing definitions and adds missing ones.
    pub fn reconcile_workbook(
        &mut self,
        names: &[String],
    ) -> Result<Vec<AttributeId>, DefinitionError> {
        let mut seen = HashSet::new();
        for name in names {
            let name = name.trim();
            if name.is_empty() {
                return Err(DefinitionError::EmptyName);
            }
            if !seen.insert(name) {
                return Err(DefinitionError::DuplicateName(name.to_owned()));
            }
        }

        let mut ids = Vec::with_capacity(names.len());
        for name in names {
            let name = name.trim();
            let id = match self
                .definitions
                .iter()
                .find(|definition| definition.name == name)
            {
                Some(definition) => definition.id,
                None => self.insert_text(self.definitions.len(), name)?,
            };
            ids.push(id);
        }
        Ok(ids)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrencyFormat {
    Symbol,
    Code,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeType {
    Text {
        min_length: Option<usize>,
        max_length: Option<usize>,
    },
    YesNo,
    Date {
        presentation: DatePresentation,
        min: Option<String>,
        max: Option<String>,
    },
    Integer {
        min: Option<i64>,
        max: Option<i64>,
    },
    Number {
        precision: u32,
        min: Option<Decimal>,
        max: Option<Decimal>,
    },
    Currency {
        currency: iso_currency::Currency,
        format: CurrencyFormat,
        precision: u32,
    },
    Choice {
        choices: Vec<String>,
    },
}

impl AttributeType {
    pub const fn text() -> Self {
        Self::Text {
            min_length: None,
            max_length: None,
        }
    }

    pub const fn yes_no() -> Self {
        Self::YesNo
    }

    pub const fn integer() -> Self {
        Self::Integer {
            min: None,
            max: None,
        }
    }

    pub const fn number() -> Self {
        Self::Number {
            precision: 2,
            min: None,
            max: None,
        }
    }

    pub fn currency() -> Self {
        Self::Currency {
            currency: iso_currency::Currency::USD,
            format: CurrencyFormat::Code,
            precision: 2,
        }
    }

    pub fn choice() -> Self {
        Self::Choice {
            choices: Vec::new(),
        }
    }

    pub fn date() -> Self {
        Self::Date {
            presentation: DatePresentation::default(),
            min: None,
            max: None,
        }
    }

    pub fn all() -> [Self; 7] {
        [
            Self::text(),
            Self::yes_no(),
            Self::integer(),
            Self::number(),
            Self::currency(),
            Self::choice(),
            Self::date(),
        ]
    }

    pub fn kind_only(&self) -> Self {
        match self {
            Self::Text { .. } => Self::text(),
            Self::YesNo => Self::yes_no(),
            Self::Integer { .. } => Self::integer(),
            Self::Number { .. } => Self::number(),
            Self::Currency { .. } => Self::currency(),
            Self::Choice { .. } => Self::choice(),
            Self::Date { .. } => Self::date(),
        }
    }
}

impl fmt::Display for AttributeType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Text { .. } => "Text",
            Self::YesNo => "Yes/No",
            Self::Integer { .. } => "Integer",
            Self::Number { .. } => "Number",
            Self::Currency { .. } => "Currency",
            Self::Choice { .. } => "Choice",
            Self::Date { .. } => "Date",
        })
    }
}

impl AttributeDefinition {
    /// Creates a visible text definition with a new identity and no constraints.
    pub fn text(name: String) -> Self {
        Self {
            id: AttributeId::new(),
            name,
            kind: AttributeType::Text {
                min_length: None,
                max_length: None,
            },
            visible: true,
            default_value: String::new(),
        }
    }

    /// Changes the definition type while applying accepted cross-type defaults.
    pub fn change_type(&mut self, kind: AttributeType) {
        if self.kind == kind {
            if matches!(&kind, AttributeType::Text { .. }) {
                self.default_value.clear();
            }
            return;
        }
        let previous_is_text = matches!(&self.kind, AttributeType::Text { .. });
        let previous_is_boolean = matches!(self.kind, AttributeType::YesNo);
        let next_is_numeric = matches!(
            kind,
            AttributeType::Integer { .. }
                | AttributeType::Number { .. }
                | AttributeType::Currency { .. }
        );
        if previous_is_boolean && next_is_numeric {
            self.default_value = match self.default_value.trim().to_ascii_lowercase().as_str() {
                "no" | "false" => "0".to_owned(),
                "yes" | "true" => "1".to_owned(),
                _ => self.default_value.clone(),
            };
        }
        if matches!(
            kind,
            AttributeType::Choice { .. } | AttributeType::Date { .. }
        ) && matches!(
            self.kind,
            AttributeType::Integer { .. }
                | AttributeType::Number { .. }
                | AttributeType::Currency { .. }
        ) {
            self.default_value.clear();
        }
        if matches!(kind, AttributeType::Date { .. }) {
            self.default_value.clear();
        }
        if previous_is_text || matches!(&kind, AttributeType::Text { .. }) {
            self.default_value.clear();
        }
        if matches!(kind, AttributeType::YesNo) && self.default_value.is_empty() {
            self.default_value = "No".to_owned();
        }
        self.kind = kind;
    }

    /// Checks whether a value is valid for this definition.
    pub fn validate_value(&self, value: &str) -> Result<(), String> {
        self.normalize_value(value).map(|_| ())
    }

    /// Validates and normalizes a value according to this definition's type.
    pub fn normalize_value(&self, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        match &self.kind {
            AttributeType::Text {
                min_length,
                max_length,
            } => return TextType::with_bounds(*min_length, *max_length).normalize_value(value),
            AttributeType::YesNo => return BooleanType::default().normalize_value(value),
            AttributeType::Date { min, max, .. } => {
                return DateType::with_bounds(min.clone(), max.clone()).normalize_value(value);
            }
            AttributeType::Integer { min, max } => {
                return IntegerType::with_bounds(*min, *max).normalize_value(value);
            }
            AttributeType::Number {
                precision,
                min,
                max,
            } => {
                return NumberType::with_constraints(*precision, *min, *max).normalize_value(value);
            }
            AttributeType::Currency { precision, .. } => {
                return currency::normalize_value(*precision, value);
            }
            AttributeType::Choice { choices } => {
                return ChoiceType::normalize_choices(choices, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AttributeDefinition, AttributeDefinitions, AttributeId, AttributeType, CurrencyFormat,
        DefinitionError,
    };
    use rust_decimal::Decimal;
    use std::str::FromStr;

    const PERSISTED_ATTRIBUTE_ID: &str = "550e8400-e29b-41d4-a716-446655440000";

    #[test]
    fn attribute_id_parses_canonical_persisted_uuid() {
        let id = AttributeId::from_persisted(PERSISTED_ATTRIBUTE_ID).unwrap();

        assert_eq!(id.to_string(), PERSISTED_ATTRIBUTE_ID);
    }

    #[test]
    fn attribute_id_display_round_trips() {
        let id = PERSISTED_ATTRIBUTE_ID.parse::<AttributeId>().unwrap();

        assert_eq!(id.to_string().parse::<AttributeId>().unwrap(), id);
    }

    #[test]
    fn attribute_id_rejects_invalid_uuid() {
        assert!(AttributeId::from_persisted("not-a-uuid").is_err());
        assert!("not-a-uuid".parse::<AttributeId>().is_err());
    }

    #[test]
    fn attribute_id_persistence_does_not_reassign_identity() {
        let first = AttributeId::from_persisted(PERSISTED_ATTRIBUTE_ID).unwrap();
        let second = AttributeId::from_persisted(PERSISTED_ATTRIBUTE_ID).unwrap();

        assert_eq!(first, second);
    }

    #[test]
    fn text_defaults_are_cleared_when_definitions_are_replaced_or_retyped() {
        let mut text = AttributeDefinition::text("Summary".into());
        text.default_value = "Legacy text".into();
        let mut numeric = AttributeDefinition::text("Count".into());
        numeric.change_type(AttributeType::integer());
        numeric.default_value = "3".into();

        let mut definitions = AttributeDefinitions::default();
        definitions
            .replace_all(vec![text, numeric.clone()])
            .unwrap();

        assert!(definitions.as_slice()[0].default_value.is_empty());
        assert_eq!(definitions.as_slice()[1].default_value, "3");

        numeric.change_type(AttributeType::text());
        assert!(numeric.default_value.is_empty());
        numeric.default_value = "Legacy text".into();
        numeric.change_type(AttributeType::text());
        assert!(numeric.default_value.is_empty());
    }

    #[test]
    fn choices_validate_and_normalize_with_unicode_case_folding() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Status").unwrap();
        definitions
            .set_choice_settings(0, vec![" Open ".into(), "Straße".into()], " open ".into())
            .unwrap();
        let status = &definitions.as_slice()[0];
        assert_eq!(status.default_value, "Open");
        assert_eq!(status.normalize_value(" STRASSE ").unwrap(), "Straße");
        assert_eq!(status.normalize_value("  ").unwrap(), "");
        assert!(status.normalize_value("unknown").is_err());
        let before = definitions.clone();
        for choices in [
            vec![],
            vec!["Open".into(), "".into()],
            vec!["Straße".into(), "STRASSE".into()],
            vec!["One,Two".into()],
        ] {
            assert!(
                definitions
                    .set_choice_settings(0, choices, "".into())
                    .is_err()
            );
            assert_eq!(definitions, before);
        }
        assert!(
            definitions
                .set_choice_settings(0, vec!["Open".into()], "missing".into())
                .is_err()
        );
        assert_eq!(definitions, before);
    }

    #[test]
    fn currency_rounds_at_the_selected_precision() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Cost").unwrap();
        definitions
            .set_currency_settings(
                0,
                iso_currency::Currency::USD,
                CurrencyFormat::Symbol,
                2,
                "".into(),
            )
            .unwrap();
        let currency = &definitions.as_slice()[0];
        assert_eq!(currency.normalize_value("1.005").unwrap(), "1.01");
        assert_eq!(currency.normalize_value("-1.005").unwrap(), "-1.01");
        assert!(currency.normalize_value("not money").is_err());
        assert!(
            definitions
                .set_currency_settings(
                    0,
                    iso_currency::Currency::USD,
                    CurrencyFormat::Code,
                    1,
                    "".into()
                )
                .is_err()
        );
        definitions
            .set_currency_settings(
                0,
                iso_currency::Currency::USD,
                CurrencyFormat::Code,
                0,
                "".into(),
            )
            .unwrap();
        assert_eq!(
            definitions.as_slice()[0].normalize_value("-1.5").unwrap(),
            "-2"
        );
    }

    #[test]
    fn number_rounds_exact_midpoints_and_checks_original_and_rounded_range() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Number").unwrap();
        definitions
            .set_number_settings(0, 2, None, None, "".into())
            .unwrap();
        let number = &definitions.as_slice()[0];
        assert_eq!(number.normalize_value("1.005").unwrap(), "1.01");
        assert_eq!(number.normalize_value("-1.005").unwrap(), "-1.01");
        assert_eq!(number.normalize_value("2").unwrap(), "2.00");
        assert!(number.normalize_value("NaN").is_err());
        definitions
            .set_number_settings(
                0,
                2,
                Some(Decimal::from_str("1.234").unwrap()),
                Some(Decimal::from_str("2").unwrap()),
                "".into(),
            )
            .unwrap();
        let number = &definitions.as_slice()[0];
        assert!(number.normalize_value("1.2339").is_err());
        assert!(
            number
                .normalize_value("1.234")
                .unwrap_err()
                .contains("round")
        );
        assert_eq!(number.normalize_value("1.235").unwrap(), "1.24");
        assert!(number.normalize_value("2.001").is_err());
        assert!(
            definitions
                .set_number_settings(0, 10, None, None, "".into())
                .is_err()
        );
    }

    #[test]
    fn insertion_preserves_existing_ids_and_order() {
        let mut definitions = AttributeDefinitions::default();
        let first = definitions.insert_text(0, " First ").unwrap();
        let last = definitions.insert_text(1, "Last").unwrap();
        let middle = definitions.insert_text(1, "Middle").unwrap();
        assert_eq!(
            definitions
                .as_slice()
                .iter()
                .map(|d| (&*d.name, d.id))
                .collect::<Vec<_>>(),
            [("First", first), ("Middle", middle), ("Last", last)]
        );
        assert_ne!(first, middle);
        assert_ne!(middle, last);
        assert_ne!(first, last);
    }

    #[test]
    fn workbook_reconciliation_retains_definitions_and_maps_import_order() {
        let mut definitions = AttributeDefinitions::default();
        let owner = definitions.insert_text(0, "Owner").unwrap();
        let extra = definitions.insert_text(1, "Extra").unwrap();
        let ids = definitions
            .reconcile_workbook(&["Budget".into(), "Owner".into()])
            .unwrap();
        let budget = definitions.as_slice()[2].id;
        assert_eq!(ids, [budget, owner]);
        assert_eq!(
            definitions
                .as_slice()
                .iter()
                .map(|d| d.id)
                .collect::<Vec<_>>(),
            [owner, extra, budget]
        );
        assert_eq!(
            definitions.reconcile_workbook(&["Budget".into()]).unwrap(),
            [budget]
        );
    }

    #[test]
    fn invalid_changes_leave_definitions_unchanged() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Owner").unwrap();
        let before = definitions.clone();
        assert_eq!(
            definitions.insert_text(1, "  "),
            Err(DefinitionError::EmptyName)
        );
        assert_eq!(
            definitions.insert_text(1, " Owner "),
            Err(DefinitionError::DuplicateName("Owner".into()))
        );
        assert_eq!(
            definitions.insert_text(3, "Cost"),
            Err(DefinitionError::InvalidIndex(3))
        );
        assert_eq!(
            definitions.reconcile_workbook(&["New".into(), "New".into()]),
            Err(DefinitionError::DuplicateName("New".into()))
        );
        assert_eq!(definitions, before);
    }
}
