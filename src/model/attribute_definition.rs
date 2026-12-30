//! Defines attribute identities, types, settings, and value validation.

mod boolean;
mod choice;
mod currency;
mod date;
mod emoticon;
mod hyperlink;
mod integer;
mod number;
mod text;

pub use boolean::{BooleanSettings, BooleanSettingsDraft, BooleanType};
use choice::ChoiceSettingsError;
pub use choice::{ChoiceSettings, ChoiceSettingsDraft, ChoiceType};
pub use currency::{CurrencySettings, CurrencySettingsDraft};
pub use date::{DateFormat, DatePresentation, DateSettings, DateSettingsDraft, DateType};
pub use emoticon::{
    EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId, EmoticonSettings, EmoticonType,
};
pub use hyperlink::{HyperlinkType, HyperlinkValue, validate_url as validate_hyperlink_url};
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
    // Raw definitions enter through replace_all or strict persistence restoration;
    // mutators do not expose mutable definitions.
    definitions: Vec<AttributeDefinition>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefinitionError {
    InvalidIndex(usize),
    EmptyName,
    DuplicateName(String),
    InvalidSettings { name: String, reason: String },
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
            Self::InvalidSettings { name, reason } => {
                write!(
                    formatter,
                    "Attribute '{name}' has invalid settings: {reason}"
                )
            }
            Self::NameCount { expected, actual } => write!(
                formatter,
                "Expected {expected} attribute names, received {actual}."
            ),
        }
    }
}

impl std::error::Error for DefinitionError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DefinitionRestorationError {
    Definition(DefinitionError),
    DuplicateId(AttributeId),
    InvalidDefinition {
        id: AttributeId,
        name: String,
        reason: String,
    },
}

impl fmt::Display for DefinitionRestorationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Definition(error) => error.fmt(formatter),
            Self::DuplicateId(id) => {
                write!(
                    formatter,
                    "Attribute definition ID '{id}' appears more than once."
                )
            }
            Self::InvalidDefinition { name, reason, .. } => {
                write!(
                    formatter,
                    "Attribute definition '{name}' is invalid: {reason}"
                )
            }
        }
    }
}

impl std::error::Error for DefinitionRestorationError {}

impl AttributeDefinitions {
    /// Rejects converting an already committed definition into a Hyperlink.
    pub fn validate_hyperlink_conversions(&self, proposed: &Self) -> Result<(), String> {
        for definition in proposed.as_slice() {
            if matches!(definition.kind, AttributeType::Hyperlink)
                && self.as_slice().iter().any(|old| {
                    old.id == definition.id && !matches!(old.kind, AttributeType::Hyperlink)
                })
            {
                return Err(format!(
                    "Converting existing attribute '{}' to Hyperlink is not supported.",
                    definition.name
                ));
            }
        }
        Ok(())
    }

    /// Restores complete persisted definitions with their identities and ordering.
    pub(crate) fn from_persisted(
        definitions: Vec<AttributeDefinition>,
    ) -> Result<Self, DefinitionRestorationError> {
        let mut restored = Vec::with_capacity(definitions.len());
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for mut definition in definitions {
            definition.name = definition.name.trim().to_owned();
            if !ids.insert(definition.id) {
                return Err(DefinitionRestorationError::DuplicateId(definition.id));
            }
            if definition.name.is_empty() {
                return Err(DefinitionRestorationError::Definition(
                    DefinitionError::EmptyName,
                ));
            }
            if !names.insert(definition.name.clone()) {
                return Err(DefinitionRestorationError::Definition(
                    DefinitionError::DuplicateName(definition.name),
                ));
            }
            definition = restore_definition(definition)?;
            restored.push(definition);
        }
        Ok(Self {
            definitions: restored,
        })
    }

    /// Returns the ordered attribute definitions.
    pub fn as_slice(&self) -> &[AttributeDefinition] {
        &self.definitions
    }

    /// Atomically replaces ordered definitions, validating names and applicable settings.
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
        let mut definitions: Vec<AttributeDefinition> = definitions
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
        for definition in &mut definitions {
            normalize_definition_settings(definition).map_err(|reason| {
                DefinitionError::InvalidSettings {
                    name: definition.name.clone(),
                    reason,
                }
            })?;
        }
        self.definitions = definitions;
        Ok(())
    }

    /// Validates and canonicalizes Emoticon settings without changing state on failure.
    ///
    /// Collections created and modified through this API already satisfy this invariant.
    pub fn validate_and_normalize_emoticon_settings(&mut self) -> Result<(), String> {
        let mut definitions = self.definitions.clone();
        for definition in &mut definitions {
            normalize_definition_settings(definition)
                .map_err(|reason| format!("'{}': {reason}", definition.name))?;
        }
        self.definitions = definitions;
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

    /// Validates and applies Emoticon options and an optional default option.
    pub fn set_emoticon_settings(
        &mut self,
        index: usize,
        options: Vec<EmoticonOption>,
        default_option_id: Option<EmoticonOptionId>,
    ) -> Result<(), String> {
        let definition = self
            .definitions
            .get_mut(index)
            .ok_or_else(|| format!("Invalid attribute index {index}."))?;
        let mut emoticon = EmoticonType::default();
        emoticon
            .load_settings(EmoticonSettings {
                options,
                default_option_id,
            })
            .map_err(|error| format!("'{}': {error}", definition.name))?;
        let (options, default_value) = emoticon.settings().into_definition_parts();
        let mut candidate = definition.clone();
        candidate.kind = AttributeType::Emoticon { options };
        candidate.default_value = default_value;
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

fn normalize_definition_settings(definition: &mut AttributeDefinition) -> Result<(), String> {
    if matches!(definition.kind, AttributeType::Hyperlink) && !definition.default_value.is_empty() {
        return Err("Hyperlink attributes cannot have a default value.".into());
    }
    if let AttributeType::Emoticon { options } = &definition.kind {
        let (options, default_value) =
            emoticon::normalize_definition_settings(options.clone(), &definition.default_value)?;
        definition.kind = AttributeType::Emoticon { options };
        definition.default_value = default_value;
    }
    Ok(())
}

fn restore_definition(
    mut definition: AttributeDefinition,
) -> Result<AttributeDefinition, DefinitionRestorationError> {
    let id = definition.id;
    let name = definition.name.clone();
    let restored = (|| match definition.kind.clone() {
        AttributeType::Text {
            min_length,
            max_length,
        } => {
            let mut text = TextType::default();
            text.load_settings(TextSettings {
                min_length,
                max_length,
            })?;
            let settings = text.settings();
            if !definition.default_value.is_empty() {
                return Err("Text attributes cannot have a persisted default value.".into());
            }

            let default_value = text.normalize_value(&definition.default_value)?;
            Ok((
                AttributeType::Text {
                    min_length: settings.min_length,
                    max_length: settings.max_length,
                },
                default_value,
            ))
        }
        AttributeType::YesNo => {
            let mut boolean = BooleanType::default();
            boolean.load_settings(BooleanSettings {
                default_value: definition.default_value.clone(),
            })?;
            Ok((AttributeType::YesNo, boolean.settings().default_value))
        }
        AttributeType::Date {
            presentation,
            min,
            max,
        } => {
            let mut date = DateType::default();
            date.load_settings(DateSettings {
                presentation,
                min,
                max,
                default_value: definition.default_value.clone(),
            })?;
            let settings = date.settings();
            Ok((
                AttributeType::Date {
                    presentation: settings.presentation,
                    min: settings.min,
                    max: settings.max,
                },
                settings.default_value,
            ))
        }
        AttributeType::Integer { min, max } => {
            let mut integer = IntegerType::default();
            integer.load_settings(IntegerSettings {
                min,
                max,
                default_value: definition.default_value.clone(),
            })?;
            let settings = integer.settings();
            Ok((
                AttributeType::Integer {
                    min: settings.min,
                    max: settings.max,
                },
                settings.default_value,
            ))
        }
        AttributeType::Number {
            precision,
            min,
            max,
        } => {
            let mut number = NumberType::default();
            number.load_settings(NumberSettings {
                precision,
                min,
                max,
                default_value: definition.default_value.clone(),
            })?;
            let settings = number.settings();
            Ok((
                AttributeType::Number {
                    precision: settings.precision,
                    min: settings.min,
                    max: settings.max,
                },
                settings.default_value,
            ))
        }
        AttributeType::Currency {
            currency,
            format,
            precision,
        } => {
            currency::validate_precision(precision)?;
            let default_value = currency::normalize_value(precision, &definition.default_value)?;
            Ok((
                AttributeType::Currency {
                    currency,
                    format,
                    precision,
                },
                default_value,
            ))
        }
        AttributeType::Choice { choices } => {
            let mut choice = ChoiceType::default();
            choice.load_settings(ChoiceSettings {
                choices,
                default_value: definition.default_value.clone(),
            })?;
            let settings = choice.settings();
            Ok((
                AttributeType::Choice {
                    choices: settings.choices,
                },
                settings.default_value,
            ))
        }
        AttributeType::Emoticon { options } => {
            let (options, default_value) =
                emoticon::normalize_definition_settings(options, &definition.default_value)?;
            Ok((AttributeType::Emoticon { options }, default_value))
        }
        AttributeType::Hyperlink => {
            if !definition.default_value.is_empty() {
                return Err("Hyperlink attributes cannot have a persisted default value.".into());
            }
            Ok((AttributeType::Hyperlink, String::new()))
        }
    })()
    .map_err(|reason| DefinitionRestorationError::InvalidDefinition { id, name, reason })?;
    (definition.kind, definition.default_value) = restored;
    Ok(definition)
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
    Hyperlink,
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
    Emoticon {
        options: Vec<EmoticonOption>,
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

    pub fn all() -> [Self; 9] {
        [
            Self::text(),
            Self::yes_no(),
            Self::integer(),
            Self::number(),
            Self::currency(),
            Self::choice(),
            Self::Emoticon {
                options: Vec::new(),
            },
            Self::date(),
            Self::Hyperlink,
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
            Self::Emoticon { .. } => Self::Emoticon {
                options: Vec::new(),
            },
            Self::Date { .. } => Self::date(),
            Self::Hyperlink => Self::Hyperlink,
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
            Self::Emoticon { .. } => "Emoticon",
            Self::Date { .. } => "Date",
            Self::Hyperlink => "Hyperlink",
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
        let previous_is_emoticon = matches!(&self.kind, AttributeType::Emoticon { .. });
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
        if matches!(kind, AttributeType::Hyperlink) {
            self.default_value.clear();
        }
        if previous_is_text || matches!(&kind, AttributeType::Text { .. }) {
            self.default_value.clear();
        }
        if previous_is_emoticon || matches!(&kind, AttributeType::Emoticon { .. }) {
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
            AttributeType::Emoticon { options } => {
                return emoticon::normalize_value(options, value);
            }
            AttributeType::Hyperlink => HyperlinkType.normalize_value(value),
        }
    }

    /// Normalizes a workbook value, matching Emoticon values by description.
    pub fn normalize_import_value(&self, value: &str) -> Result<String, String> {
        if let AttributeType::Emoticon { options } = &self.kind {
            return emoticon::normalize_import_value(options, &self.default_value, value);
        }
        self.normalize_value(value)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AttributeDefinition, AttributeDefinitions, AttributeId, AttributeType, CurrencyFormat,
        DatePresentation, DefinitionError, DefinitionRestorationError, EmoticonOption,
        EmoticonOptionId,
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
    fn persisted_definitions_restore_ids_order_and_canonical_values() {
        let text_id = AttributeId::from_persisted("550e8400-e29b-41d4-a716-446655440000").unwrap();
        let flag_id = AttributeId::from_persisted("550e8400-e29b-41d4-a716-446655440001").unwrap();
        let definitions = AttributeDefinitions::from_persisted(vec![
            AttributeDefinition {
                id: text_id,
                name: " Summary ".into(),
                kind: AttributeType::Text {
                    min_length: Some(1),
                    max_length: Some(20),
                },
                visible: false,
                default_value: String::new(),
            },
            AttributeDefinition {
                id: flag_id,
                name: "Complete".into(),
                kind: AttributeType::YesNo,
                visible: true,
                default_value: " true ".into(),
            },
        ])
        .unwrap();

        assert_eq!(
            definitions
                .as_slice()
                .iter()
                .map(|definition| (definition.id, definition.name.as_str()))
                .collect::<Vec<_>>(),
            [(text_id, "Summary"), (flag_id, "Complete")]
        );
        assert!(!definitions.as_slice()[0].visible);
        assert_eq!(
            definitions.as_slice()[0].kind,
            AttributeType::Text {
                min_length: Some(1),
                max_length: Some(20),
            }
        );
        assert_eq!(definitions.as_slice()[0].default_value, "");
        assert_eq!(definitions.as_slice()[1].default_value, "Yes");
    }

    #[test]
    fn persisted_definition_restoration_rejects_invalid_definition_state() {
        let id = AttributeId::from_persisted(PERSISTED_ATTRIBUTE_ID).unwrap();
        let valid = AttributeDefinition {
            id,
            name: "Score".into(),
            kind: AttributeType::Integer {
                min: Some(0),
                max: Some(10),
            },
            visible: true,
            default_value: "3".into(),
        };
        let invalid_settings = AttributeDefinition {
            kind: AttributeType::Integer {
                min: Some(10),
                max: Some(0),
            },
            ..valid.clone()
        };
        let invalid_default = AttributeDefinition {
            default_value: "11".into(),
            ..valid.clone()
        };

        assert!(matches!(
            AttributeDefinitions::from_persisted(vec![valid.clone(), valid.clone()]),
            Err(DefinitionRestorationError::DuplicateId(found)) if found == id
        ));
        assert!(matches!(
            AttributeDefinitions::from_persisted(vec![AttributeDefinition {
                name: " ".into(),
                ..valid.clone()
            }]),
            Err(DefinitionRestorationError::Definition(
                DefinitionError::EmptyName
            ))
        ));
        assert!(matches!(
            AttributeDefinitions::from_persisted(vec![
                valid.clone(),
                AttributeDefinition {
                    id: AttributeId::from_persisted(
                        "550e8400-e29b-41d4-a716-446655440001"
                    )
                    .unwrap(),
                    name: " Score ".into(),
                    ..valid.clone()
                },
            ]),
            Err(DefinitionRestorationError::Definition(
                DefinitionError::DuplicateName(name)
            )) if name == "Score"
        ));
        assert!(matches!(
            AttributeDefinitions::from_persisted(vec![invalid_settings]),
            Err(DefinitionRestorationError::InvalidDefinition { .. })
        ));
        assert!(matches!(
            AttributeDefinitions::from_persisted(vec![invalid_default]),
            Err(DefinitionRestorationError::InvalidDefinition { .. })
        ));
    }

    #[test]
    fn persisted_definition_restoration_validates_every_supported_kind() {
        let id = AttributeId::from_persisted(PERSISTED_ATTRIBUTE_ID).unwrap();
        let definition = |kind, default_value: &str| AttributeDefinition {
            id,
            name: "Value".into(),
            kind,
            visible: true,
            default_value: default_value.to_owned(),
        };
        let valid = [
            (
                definition(
                    AttributeType::Text {
                        min_length: Some(1),
                        max_length: Some(3),
                    },
                    "",
                ),
                "",
            ),
            (definition(AttributeType::yes_no(), " true "), "Yes"),
            (
                definition(
                    AttributeType::Integer {
                        min: Some(0),
                        max: Some(10),
                    },
                    " 03 ",
                ),
                "3",
            ),
            (
                definition(
                    AttributeType::Number {
                        precision: 2,
                        min: Some(Decimal::ZERO),
                        max: Some(Decimal::from(10)),
                    },
                    "1.235",
                ),
                "1.24",
            ),
            (
                definition(
                    AttributeType::Currency {
                        currency: iso_currency::Currency::USD,
                        format: CurrencyFormat::Symbol,
                        precision: 2,
                    },
                    "1.005",
                ),
                "1.01",
            ),
            (
                definition(
                    AttributeType::Choice {
                        choices: vec![" Open ".into(), "Done".into()],
                    },
                    " open ",
                ),
                "Open",
            ),
            (
                definition(
                    AttributeType::Emoticon {
                        options: vec![EmoticonOption {
                            id: EmoticonOptionId::from_persisted(
                                "00000000-0000-4000-8000-000000000201",
                            )
                            .unwrap(),
                            emoticon: "✅".into(),
                            description: " Ready ".into(),
                        }],
                    },
                    "00000000-0000-4000-8000-000000000201",
                ),
                "00000000-0000-4000-8000-000000000201",
            ),
            (
                definition(
                    AttributeType::Date {
                        presentation: DatePresentation::default(),
                        min: Some("2024-01-01".into()),
                        max: Some("2024-12-31".into()),
                    },
                    "2024-06-15",
                ),
                "2024-06-15",
            ),
        ];
        for (candidate, expected_default) in valid {
            let restored = AttributeDefinitions::from_persisted(vec![candidate]).unwrap();
            assert_eq!(restored.as_slice()[0].default_value, expected_default);
        }

        let invalid = [
            definition(
                AttributeType::Text {
                    min_length: Some(1),
                    max_length: Some(3),
                },
                "x",
            ),
            definition(
                AttributeType::Text {
                    min_length: Some(2),
                    max_length: Some(1),
                },
                "",
            ),
            definition(AttributeType::yes_no(), "maybe"),
            definition(
                AttributeType::Integer {
                    min: Some(2),
                    max: Some(1),
                },
                "",
            ),
            definition(
                AttributeType::Number {
                    precision: 10,
                    min: None,
                    max: None,
                },
                "",
            ),
            definition(
                AttributeType::Currency {
                    currency: iso_currency::Currency::USD,
                    format: CurrencyFormat::Code,
                    precision: 1,
                },
                "",
            ),
            definition(AttributeType::Choice { choices: vec![] }, ""),
            definition(
                AttributeType::Emoticon {
                    options: vec![EmoticonOption {
                        id: EmoticonOptionId::new(),
                        emoticon: "✅".into(),
                        description: "Ready".into(),
                    }],
                },
                "not-a-uuid",
            ),
            definition(AttributeType::Emoticon { options: vec![] }, ""),
            definition(
                AttributeType::Date {
                    presentation: DatePresentation::Custom("MM/dd/yyyy".into()),
                    min: None,
                    max: None,
                },
                "",
            ),
        ];
        for candidate in invalid {
            assert!(AttributeDefinitions::from_persisted(vec![candidate]).is_err());
        }
    }

    #[test]
    fn replacing_definitions_preserves_other_types_existing_validation_behavior() {
        let mut numeric = AttributeDefinition::text("Count".into());
        numeric.kind = AttributeType::Integer {
            min: Some(5),
            max: Some(1),
        };
        numeric.default_value = "not a number".into();
        let mut definitions = AttributeDefinitions::default();
        definitions.replace_all(vec![numeric.clone()]).unwrap();
        assert_eq!(definitions.as_slice(), &[numeric.clone()]);
        assert!(AttributeDefinitions::from_persisted(vec![numeric]).is_err());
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
    fn emoticon_settings_validate_defaults_preserve_ids_and_import_by_description() {
        let option_id =
            EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000201").unwrap();
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Status").unwrap();
        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id: option_id,
                    emoticon: "✅".into(),
                    description: " Ready ".into(),
                }],
                Some(option_id),
            )
            .unwrap();
        assert_eq!(
            definitions.as_slice()[0].default_value,
            option_id.to_string()
        );
        assert_eq!(
            definitions.as_slice()[0]
                .normalize_value(&option_id.to_string())
                .unwrap(),
            option_id.to_string()
        );
        assert_eq!(
            definitions.as_slice()[0]
                .normalize_import_value(" rEaDy ")
                .unwrap(),
            option_id.to_string()
        );
        assert_eq!(
            definitions.as_slice()[0]
                .normalize_import_value(" ")
                .unwrap(),
            ""
        );

        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id: option_id,
                    emoticon: "🟢".into(),
                    description: "Good".into(),
                }],
                Some(option_id),
            )
            .unwrap();
        assert_eq!(
            definitions.as_slice()[0]
                .normalize_value(&option_id.to_string())
                .unwrap(),
            option_id.to_string()
        );
        let before = definitions.clone();
        assert!(
            definitions
                .set_emoticon_settings(0, vec![], Some(option_id))
                .is_err()
        );
        assert_eq!(definitions, before);
        assert!(
            definitions
                .set_emoticon_settings(
                    0,
                    vec![EmoticonOption {
                        id: option_id,
                        emoticon: "🟢".into(),
                        description: "Good".into(),
                    }],
                    Some(EmoticonOptionId::new()),
                )
                .is_err()
        );
        assert_eq!(definitions, before);
    }

    #[test]
    fn emoticon_settings_remain_normalized_after_collection_operations() {
        let option_id =
            EmoticonOptionId::from_persisted("00000000-0000-4000-8000-000000000202").unwrap();
        let mut definitions = AttributeDefinitions::default();
        let status_id = definitions.insert_text(0, "Status").unwrap();
        let owner_id = definitions.insert_text(1, "Owner").unwrap();
        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id: option_id,
                    emoticon: "✅".into(),
                    description: " Ready ".into(),
                }],
                Some(option_id),
            )
            .unwrap();

        // Collection mutations must preserve the normalized emoticon settings and default.
        definitions
            .rename_all(&["Current Status".into(), "Owner".into()])
            .unwrap();
        definitions.move_definition(0, 1).unwrap();
        let reconciled_ids = definitions
            .reconcile_workbook(&["Current Status".into(), "Owner".into(), "New".into()])
            .unwrap();

        assert_eq!(reconciled_ids[0], status_id);
        assert_eq!(reconciled_ids[1], owner_id);
        let status = &definitions.as_slice()[1];
        assert_eq!(status.name, "Current Status");
        assert_eq!(
            status.kind,
            AttributeType::Emoticon {
                options: vec![EmoticonOption {
                    id: option_id,
                    emoticon: "✅".into(),
                    description: "Ready".into(),
                }],
            }
        );
        assert_eq!(status.default_value, option_id.to_string());
        assert_eq!(
            status.normalize_value(&status.default_value).unwrap(),
            option_id.to_string()
        );
        let before = definitions.clone();
        definitions
            .validate_and_normalize_emoticon_settings()
            .unwrap();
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
        assert!(matches!(
            definitions.replace_all(vec![AttributeDefinition {
                id: AttributeId::new(),
                name: "Status".into(),
                kind: AttributeType::Emoticon { options: vec![] },
                visible: true,
                default_value: String::new(),
            }]),
            Err(DefinitionError::InvalidSettings { .. })
        ));
        assert_eq!(definitions, before);
    }
}
