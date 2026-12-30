use serde::{Deserialize, Deserializer, Serialize};

use crate::persistence::{
    AttributeDefinitionDocument, AttributeKindDocument, AttributeValueDocument, NativeDocument,
    NativeFileError, WorkPackageDocument,
};

use super::read::validate_string_characters;
use super::settings::{XmlAttributeKind, XmlSettings};

const MALFORMED_SCHEMA_VERSION_PREFIX: &str = "malformed schema_version: ";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename = "NativeDocument", deny_unknown_fields)]
pub(super) struct XmlDocument {
    #[serde(deserialize_with = "deserialize_schema_version")]
    schema_version: u32,
    attribute_definitions: XmlAttributeDefinitions,
    work_packages: XmlWorkPackages,
}

impl From<&NativeDocument> for XmlDocument {
    fn from(document: &NativeDocument) -> Self {
        Self {
            schema_version: document.schema_version,
            attribute_definitions: XmlAttributeDefinitions {
                items: document
                    .attribute_definitions
                    .iter()
                    .map(XmlAttributeDefinition::from)
                    .collect(),
            },
            work_packages: XmlWorkPackages {
                items: document
                    .work_packages
                    .iter()
                    .map(XmlWorkPackage::from)
                    .collect(),
            },
        }
    }
}

impl TryFrom<XmlDocument> for NativeDocument {
    type Error = NativeFileError;

    fn try_from(document: XmlDocument) -> Result<Self, Self::Error> {
        Ok(Self {
            schema_version: document.schema_version,
            attribute_definitions: document
                .attribute_definitions
                .items
                .into_iter()
                .map(AttributeDefinitionDocument::try_from)
                .collect::<Result<_, _>>()?,
            work_packages: document
                .work_packages
                .items
                .into_iter()
                .map(WorkPackageDocument::from)
                .collect(),
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlAttributeDefinitions {
    #[serde(default, rename = "attribute_definition")]
    items: Vec<XmlAttributeDefinition>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlAttributeDefinition {
    id: String,
    name: String,
    kind: XmlAttributeKind,
    settings: XmlSettings,
    visible: bool,
    default_value: String,
}

impl From<&AttributeDefinitionDocument> for XmlAttributeDefinition {
    fn from(definition: &AttributeDefinitionDocument) -> Self {
        let (kind, settings) = XmlSettings::from_kind(&definition.kind);
        Self {
            id: definition.id.clone(),
            name: definition.name.clone(),
            kind,
            settings,
            visible: definition.visible,
            default_value: definition.default_value.clone(),
        }
    }
}

impl TryFrom<XmlAttributeDefinition> for AttributeDefinitionDocument {
    type Error = NativeFileError;

    fn try_from(definition: XmlAttributeDefinition) -> Result<Self, Self::Error> {
        Ok(Self {
            id: definition.id,
            name: definition.name,
            kind: definition.settings.into_kind(definition.kind)?,
            visible: definition.visible,
            default_value: definition.default_value,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlWorkPackages {
    #[serde(default, rename = "work_package")]
    items: Vec<XmlWorkPackage>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlWorkPackage {
    id: String,
    hierarchy_code: String,
    attributes: XmlAttributes,
}

impl From<&WorkPackageDocument> for XmlWorkPackage {
    fn from(package: &WorkPackageDocument) -> Self {
        Self {
            id: package.id.clone(),
            hierarchy_code: package.hierarchy_code.clone(),
            attributes: XmlAttributes {
                items: package
                    .attributes
                    .iter()
                    .map(XmlAttributeValue::from)
                    .collect(),
            },
        }
    }
}

impl From<XmlWorkPackage> for WorkPackageDocument {
    fn from(package: XmlWorkPackage) -> Self {
        Self {
            id: package.id,
            hierarchy_code: package.hierarchy_code,
            attributes: package
                .attributes
                .items
                .into_iter()
                .map(AttributeValueDocument::from)
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlAttributes {
    #[serde(default, rename = "attribute")]
    items: Vec<XmlAttributeValue>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlAttributeValue {
    definition_id: String,
    value: String,
}

impl From<&AttributeValueDocument> for XmlAttributeValue {
    fn from(attribute: &AttributeValueDocument) -> Self {
        Self {
            definition_id: attribute.definition_id.clone(),
            value: attribute.value.clone(),
        }
    }
}

impl From<XmlAttributeValue> for AttributeValueDocument {
    fn from(attribute: XmlAttributeValue) -> Self {
        Self {
            definition_id: attribute.definition_id,
            value: attribute.value,
        }
    }
}

pub(super) fn validate_characters(document: &NativeDocument) -> Result<(), NativeFileError> {
    for definition in &document.attribute_definitions {
        validate_string_characters(&definition.id, "attribute definition id")?;
        validate_string_characters(&definition.name, "attribute definition name")?;
        validate_string_characters(&definition.default_value, "attribute definition default")?;
        validate_kind_characters(&definition.kind)?;
    }

    for package in &document.work_packages {
        validate_string_characters(&package.id, "work package id")?;
        validate_string_characters(&package.hierarchy_code, "work package hierarchy code")?;
        for attribute in &package.attributes {
            validate_string_characters(&attribute.definition_id, "attribute definition id")?;
            validate_string_characters(&attribute.value, "attribute value")?;
        }
    }
    Ok(())
}

fn validate_kind_characters(kind: &AttributeKindDocument) -> Result<(), NativeFileError> {
    match kind {
        AttributeKindDocument::Text { .. }
        | AttributeKindDocument::YesNo {}
        | AttributeKindDocument::Integer { .. }
        | AttributeKindDocument::Hyperlink {} => {}
        AttributeKindDocument::Number { min, max, .. } => {
            validate_optional_characters(min, "number minimum")?;
            validate_optional_characters(max, "number maximum")?;
        }
        AttributeKindDocument::Currency { currency, .. } => {
            validate_string_characters(currency, "currency")?;
        }
        AttributeKindDocument::Choice { choices } => {
            for choice in choices {
                validate_string_characters(choice, "choice")?;
            }
        }
        AttributeKindDocument::Emoticon { options } => {
            for option in options {
                validate_string_characters(&option.id, "emoticon option ID")?;
                validate_string_characters(&option.emoticon, "emoticon option")?;
                validate_string_characters(&option.description, "emoticon description")?;
            }
        }
        AttributeKindDocument::Date {
            presentation,
            min,
            max,
        } => {
            if let crate::persistence::DatePresentationDocument::Custom(pattern) = presentation {
                validate_string_characters(pattern, "custom date presentation")?;
            }
            validate_optional_characters(min, "date minimum")?;
            validate_optional_characters(max, "date maximum")?;
        }
    }
    Ok(())
}

fn validate_optional_characters(
    value: &Option<String>,
    field: &str,
) -> Result<(), NativeFileError> {
    if let Some(value) = value {
        validate_string_characters(value, field)?;
    }
    Ok(())
}

fn deserialize_schema_version<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    u32::deserialize(deserializer).map_err(|error| {
        <D::Error as serde::de::Error>::custom(format!("{MALFORMED_SCHEMA_VERSION_PREFIX}{error}"))
    })
}
