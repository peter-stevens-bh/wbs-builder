//! Persistence mapping for the setting-free Hyperlink attribute kind.

use crate::model::AttributeType;

use super::super::document::AttributeKindDocument;

pub(super) fn snapshot() -> AttributeKindDocument {
    AttributeKindDocument::Hyperlink {}
}

pub(super) fn restore() -> Result<AttributeType, super::super::document::NativeFileError> {
    Ok(AttributeType::Hyperlink)
}
