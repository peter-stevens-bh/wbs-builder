//! Adapts model attribute definitions to and from native persistence DTOs.

use rust_decimal::Decimal;

use crate::model::{AttributeDefinition, AttributeId, AttributeType};

use super::document::{AttributeDefinitionDocument, AttributeKindDocument, NativeFileError};

mod choice;
mod currency;
mod date;
mod emoticon;
mod hyperlink;
mod integer;
mod number;
mod text;
mod yes_no;

#[cfg(test)]
mod tests;

pub(super) fn document_from_definition(
    definition: &AttributeDefinition,
) -> AttributeDefinitionDocument {
    let AttributeDefinition {
        id,
        name,
        kind,
        visible,
        default_value,
    } = definition;
    AttributeDefinitionDocument {
        id: id.to_string(),
        name: name.clone(),
        kind: kind_document_from_type(kind),
        visible: *visible,
        default_value: default_value.clone(),
    }
}

pub(super) fn definition_from_document(
    document: AttributeDefinitionDocument,
) -> Result<AttributeDefinition, NativeFileError> {
    let AttributeDefinitionDocument {
        id: persisted_id,
        name,
        kind,
        visible,
        default_value,
    } = document;
    let id = parse_definition_id(&persisted_id)?;
    let kind = type_from_kind_document(&name, kind)?;
    Ok(AttributeDefinition {
        id,
        name,
        kind,
        visible,
        default_value,
    })
}

pub(super) fn parse_document_id(
    document: &AttributeDefinitionDocument,
) -> Result<AttributeId, NativeFileError> {
    parse_definition_id(&document.id)
}

fn parse_definition_id(id: &str) -> Result<AttributeId, NativeFileError> {
    AttributeId::from_persisted(id).map_err(|error| {
        NativeFileError::Identity(format!(
            "attribute definition ID '{id}' is invalid: {error}"
        ))
    })
}

fn kind_document_from_type(kind: &AttributeType) -> AttributeKindDocument {
    match kind {
        AttributeType::Text {
            min_length,
            max_length,
        } => text::snapshot(*min_length, *max_length),
        AttributeType::YesNo => yes_no::snapshot(),
        AttributeType::Integer { min, max } => integer::snapshot(*min, *max),
        AttributeType::Number {
            precision,
            min,
            max,
        } => number::snapshot(*precision, min, max),
        AttributeType::Currency {
            currency,
            format,
            precision,
        } => currency::snapshot(currency, format, *precision),
        AttributeType::Choice { choices } => choice::snapshot(choices),
        AttributeType::Emoticon { options } => emoticon::snapshot(options),
        AttributeType::Hyperlink => hyperlink::snapshot(),
        AttributeType::Date {
            presentation,
            min,
            max,
        } => date::snapshot(presentation, min, max),
    }
}

fn type_from_kind_document(
    name: &str,
    document: AttributeKindDocument,
) -> Result<AttributeType, NativeFileError> {
    match document {
        AttributeKindDocument::Text {
            min_length,
            max_length,
        } => text::restore(name, min_length, max_length),
        AttributeKindDocument::YesNo {} => yes_no::restore(),
        AttributeKindDocument::Integer { min, max } => Ok(integer::restore(min, max)),
        AttributeKindDocument::Number {
            precision,
            min,
            max,
        } => number::restore(name, precision, min, max),
        AttributeKindDocument::Currency {
            currency,
            format,
            precision,
        } => currency::restore(name, currency, format, precision),
        AttributeKindDocument::Choice { choices } => Ok(choice::restore(choices)),
        AttributeKindDocument::Emoticon { options } => emoticon::restore(options),
        AttributeKindDocument::Hyperlink {} => hyperlink::restore(),
        AttributeKindDocument::Date {
            presentation,
            min,
            max,
        } => Ok(date::restore(presentation, min, max)),
    }
}

fn parse_optional_decimal(
    definition: &str,
    bound: &str,
    value: Option<&str>,
) -> Result<Option<Decimal>, NativeFileError> {
    value
        .map(Decimal::from_str_exact)
        .transpose()
        .map_err(|error| {
            invalid_definition(
                definition,
                format!("the number {bound} is invalid: {error}"),
            )
        })
}

fn invalid_definition(name: &str, reason: impl std::fmt::Display) -> NativeFileError {
    NativeFileError::Value(format!(
        "attribute definition '{name}' is invalid: {reason}"
    ))
}
