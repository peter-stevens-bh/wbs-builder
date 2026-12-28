//! Implements single-choice emoticon options, defaults, and value validation.

use super::AttributeDefinitionType;
use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

/// The built-in emoticon palette available to an Emoticon attribute.
pub const EMOTICON_PALETTE: [&str; 12] = [
    "🛑", "⏸", "✅", "😟", "😐", "🙂", "⬆️", "➡️", "⬇️", "🔴", "🟠", "🟢",
];

/// Stable identity for an Emoticon option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EmoticonOptionId(Uuid);

impl EmoticonOptionId {
    /// Creates a new UUID-backed option identity.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Restores an option identity from its persisted UUID.
    pub fn from_persisted(value: &str) -> Result<Self, uuid::Error> {
        value.parse()
    }
}

impl Default for EmoticonOptionId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EmoticonOptionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for EmoticonOptionId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(value).map(Self)
    }
}

/// An emoticon and its user-editable short description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmoticonOption {
    pub id: EmoticonOptionId,
    pub emoticon: String,
    pub description: String,
}

/// Validated options and optional default for a single-choice Emoticon attribute.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmoticonSettings {
    pub options: Vec<EmoticonOption>,
    pub default_option_id: Option<EmoticonOptionId>,
}

impl EmoticonSettings {
    pub(super) fn into_definition_parts(self) -> (Vec<EmoticonOption>, String) {
        (
            self.options,
            self.default_option_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
        )
    }
}

/// Validates the raw settings used by collection replacement and restoration.
pub(super) fn normalize_definition_settings(
    options: Vec<EmoticonOption>,
    default_value: &str,
) -> Result<(Vec<EmoticonOption>, String), String> {
    let default_option_id = parse_default_option_id(default_value)
        .map_err(|error| format!("invalid default option ID: {error}"))?;
    let mut emoticon = EmoticonType::default();
    emoticon.load_settings(EmoticonSettings {
        options,
        default_option_id,
    })?;
    Ok(emoticon.settings.into_definition_parts())
}

fn parse_default_option_id(value: &str) -> Result<Option<EmoticonOptionId>, uuid::Error> {
    if value.is_empty() {
        Ok(None)
    } else {
        EmoticonOptionId::from_persisted(value).map(Some)
    }
}

pub(super) fn normalize_value(options: &[EmoticonOption], value: &str) -> Result<String, String> {
    let mut emoticon = EmoticonType::default();
    emoticon.load_settings(EmoticonSettings {
        options: options.to_vec(),
        default_option_id: None,
    })?;
    emoticon.normalize_value(value)
}

pub(super) fn normalize_import_value(
    options: &[EmoticonOption],
    default_value: &str,
    value: &str,
) -> Result<String, String> {
    let default_option_id =
        parse_default_option_id(default_value).map_err(|error| error.to_string())?;
    let mut emoticon = EmoticonType::default();
    emoticon.load_settings(EmoticonSettings {
        options: options.to_vec(),
        default_option_id,
    })?;
    emoticon.normalize_import_value(value)
}

/// Emoticon attribute behavior independent of the user interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmoticonType {
    settings: EmoticonSettings,
}

impl EmoticonType {
    /// Returns the current validated settings.
    pub fn settings(&self) -> EmoticonSettings {
        self.settings.clone()
    }

    /// Validates and replaces settings without changing them on failure.
    pub fn load_settings(&mut self, settings: EmoticonSettings) -> Result<(), String> {
        if settings.options.is_empty() {
            return Err("at least one emoticon option is required.".to_owned());
        }

        let mapper = icu_casemap::CaseMapper::new();
        let mut seen_ids = HashSet::new();
        let mut seen_emoticons = HashSet::new();
        let mut seen_descriptions = HashSet::new();
        let mut options = Vec::with_capacity(settings.options.len());

        for option in settings.options {
            if !EMOTICON_PALETTE.contains(&option.emoticon.as_str()) {
                return Err(format!(
                    "emoticon '{}' is not in the supplied palette.",
                    option.emoticon
                ));
            }
            if !seen_ids.insert(option.id) {
                return Err(format!("duplicate emoticon option ID '{}'.", option.id));
            }
            if !seen_emoticons.insert(option.emoticon.clone()) {
                return Err(format!("duplicate emoticon '{}'.", option.emoticon));
            }

            let description = option.description.trim();
            let character_count = description.chars().count();
            if !(1..=15).contains(&character_count) {
                return Err(
                    "emoticon descriptions must contain between 1 and 15 characters.".to_owned(),
                );
            }
            if !seen_descriptions.insert(mapper.fold_string(description).into_owned()) {
                return Err(format!("duplicate emoticon description '{description}'."));
            }
            options.push(EmoticonOption {
                id: option.id,
                emoticon: option.emoticon,
                description: description.to_owned(),
            });
        }

        if let Some(default_option_id) = settings.default_option_id
            && !seen_ids.contains(&default_option_id)
        {
            return Err("default emoticon option does not exist.".to_owned());
        }

        self.settings = EmoticonSettings {
            options,
            default_option_id: settings.default_option_id,
        };
        Ok(())
    }

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        let value = value.trim();
        if value.is_empty() {
            return Ok(String::new());
        }

        let option_id = EmoticonOptionId::from_str(value)
            .map_err(|_| "value is not a configured emoticon option.".to_owned())?;
        self.settings
            .options
            .iter()
            .find(|option| option.id == option_id)
            .map(|option| option.id.to_string())
            .ok_or_else(|| "value is not a configured emoticon option.".to_owned())
    }

    /// Matches a workbook cell to an option by its case-insensitive description.
    pub(super) fn normalize_import_value(&self, value: &str) -> Result<String, String> {
        let description = value.trim();
        if description.is_empty() {
            return Ok(String::new());
        }
        let mapper = icu_casemap::CaseMapper::new();
        let folded = mapper.fold_string(description);
        self.settings
            .options
            .iter()
            .find(|option| mapper.fold_string(&option.description) == folded)
            .map(|option| option.id.to_string())
            .ok_or_else(|| format!("'{description}' does not match an emoticon description."))
    }
}

impl AttributeDefinitionType for EmoticonType {
    type Settings = EmoticonSettings;
    type Editor = EmoticonSettings;

    fn type_name(&self) -> &'static str {
        "emoticon"
    }

    fn settings(&self) -> Self::Settings {
        self.settings()
    }

    fn load_settings(&mut self, settings: Self::Settings) -> Result<(), String> {
        EmoticonType::load_settings(self, settings)
    }

    fn edit_settings(&self) -> Self::Editor {
        self.settings()
    }

    fn normalize_value(&self, value: &str) -> Result<String, String> {
        EmoticonType::normalize_value(self, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(icon: &str, description: &str) -> EmoticonOption {
        EmoticonOption {
            id: EmoticonOptionId::new(),
            emoticon: icon.into(),
            description: description.into(),
        }
    }

    #[test]
    fn definition_settings_conversion_validates_and_canonicalizes() {
        let ready = option("✅", " Ready ");
        let id = ready.id;
        let (options, default_value) =
            normalize_definition_settings(vec![ready.clone()], &id.to_string().to_uppercase())
                .unwrap();
        assert_eq!(options[0].description, "Ready");
        assert_eq!(default_value, id.to_string());
        assert_eq!(
            normalize_import_value(&options, &default_value, " ready ").unwrap(),
            id.to_string()
        );
        assert!(normalize_definition_settings(vec![ready.clone()], "not-an-id").is_err());
        assert!(
            normalize_definition_settings(vec![ready], &EmoticonOptionId::new().to_string())
                .is_err()
        );
    }

    #[test]
    fn supplied_palette_is_exact_and_has_twelve_icons() {
        assert_eq!(
            EMOTICON_PALETTE,
            [
                "🛑", "⏸", "✅", "😟", "😐", "🙂", "⬆️", "➡️", "⬇️", "🔴", "🟠", "🟢"
            ]
        );
    }

    #[test]
    fn settings_trim_descriptions_and_normalize_default_and_selected_ids() {
        let ready = option("✅", " Ready ");
        let ready_id = ready.id;
        let mut emoticon = EmoticonType::default();
        emoticon
            .load_settings(EmoticonSettings {
                options: vec![ready],
                default_option_id: Some(ready_id),
            })
            .unwrap();

        assert_eq!(emoticon.settings().options[0].description, "Ready");
        assert_eq!(emoticon.settings().default_option_id, Some(ready_id));
        assert_eq!(
            emoticon.normalize_value(&ready_id.to_string()).unwrap(),
            ready_id.to_string()
        );
        assert_eq!(emoticon.normalize_value("").unwrap(), "");
        assert!(
            emoticon
                .normalize_value(&EmoticonOptionId::new().to_string())
                .is_err()
        );
    }

    #[test]
    fn descriptions_are_limited_by_unicode_scalar_values() {
        for (description, expected_valid) in [
            (String::new(), false),
            ("x".to_owned(), true),
            ("😀".repeat(15), true),
            ("😀".repeat(16), false),
        ] {
            let mut emoticon = EmoticonType::default();
            let result = emoticon.load_settings(EmoticonSettings {
                options: vec![option("✅", &description)],
                default_option_id: None,
            });
            assert_eq!(result.is_ok(), expected_valid, "{description:?}");
        }
    }

    #[test]
    fn duplicate_ids_icons_and_case_insensitive_descriptions_are_rejected() {
        let first = option("🛑", "Blocked");
        let same_id = EmoticonOption {
            id: first.id,
            emoticon: "✅".into(),
            description: "Ready".into(),
        };
        let duplicate_icon = option("🛑", "Stopped");
        let duplicate_description = option("✅", "bLoCkEd");

        for options in [
            vec![],
            vec![first.clone(), same_id],
            vec![first.clone(), duplicate_icon],
            vec![first, duplicate_description],
            vec![option("🚀", "Unsupported")],
        ] {
            let mut emoticon = EmoticonType::default();
            assert!(
                emoticon
                    .load_settings(EmoticonSettings {
                        options,
                        default_option_id: None,
                    })
                    .is_err()
            );
        }
    }

    #[test]
    fn invalid_default_is_rejected_and_icon_or_description_changes_keep_option_identity() {
        let initial = option("✅", "Ready");
        let id = initial.id;
        let mut emoticon = EmoticonType::default();
        assert!(
            emoticon
                .load_settings(EmoticonSettings {
                    options: vec![initial.clone()],
                    default_option_id: Some(EmoticonOptionId::new()),
                })
                .is_err()
        );

        let mut changed = initial;
        changed.emoticon = "🟢".into();
        changed.description = "Good".into();
        emoticon
            .load_settings(EmoticonSettings {
                options: vec![changed],
                default_option_id: Some(id),
            })
            .unwrap();
        assert_eq!(
            emoticon.normalize_value(&id.to_string()).unwrap(),
            id.to_string()
        );
        assert_eq!(emoticon.settings().options[0].id, id);
    }
}
