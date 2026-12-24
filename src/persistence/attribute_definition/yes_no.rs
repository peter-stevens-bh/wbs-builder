use crate::model::AttributeType;

use super::NativeFileError;
use crate::persistence::document::AttributeKindDocument;

pub(super) fn snapshot() -> AttributeKindDocument {
    AttributeKindDocument::YesNo {}
}

pub(super) fn restore() -> Result<AttributeType, NativeFileError> {
    Ok(AttributeType::YesNo)
}
