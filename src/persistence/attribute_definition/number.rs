use crate::model::AttributeType;

use super::{NativeFileError, parse_optional_decimal};
use crate::persistence::document::AttributeKindDocument;

pub(super) fn snapshot(
    precision: u32,
    min: &Option<rust_decimal::Decimal>,
    max: &Option<rust_decimal::Decimal>,
) -> AttributeKindDocument {
    AttributeKindDocument::Number {
        precision,
        min: min.map(|value| value.to_string()),
        max: max.map(|value| value.to_string()),
    }
}

pub(super) fn restore(
    name: &str,
    precision: u32,
    min: Option<String>,
    max: Option<String>,
) -> Result<AttributeType, NativeFileError> {
    Ok(AttributeType::Number {
        precision,
        min: parse_optional_decimal(name, "minimum", min.as_deref())?,
        max: parse_optional_decimal(name, "maximum", max.as_deref())?,
    })
}
