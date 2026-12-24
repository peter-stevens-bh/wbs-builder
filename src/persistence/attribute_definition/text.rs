use crate::model::AttributeType;

use super::{NativeFileError, invalid_definition};
use crate::persistence::document::AttributeKindDocument;

pub(super) fn snapshot(
    min_length: Option<usize>,
    max_length: Option<usize>,
) -> AttributeKindDocument {
    AttributeKindDocument::Text {
        min_length: min_length.map(|value| {
            u32::try_from(value).expect("validated text limits fit the persistence schema")
        }),
        max_length: max_length.map(|value| {
            u32::try_from(value).expect("validated text limits fit the persistence schema")
        }),
    }
}

pub(super) fn restore(
    name: &str,
    min_length: Option<u32>,
    max_length: Option<u32>,
) -> Result<AttributeType, NativeFileError> {
    Ok(AttributeType::Text {
        min_length: min_length
            .map(usize::try_from)
            .transpose()
            .map_err(|_| invalid_definition(name, "text minimum length is out of range"))?,
        max_length: max_length
            .map(usize::try_from)
            .transpose()
            .map_err(|_| invalid_definition(name, "text maximum length is out of range"))?,
    })
}
