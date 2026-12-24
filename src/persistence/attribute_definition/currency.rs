use crate::model::{AttributeType, CurrencyFormat};

use super::{NativeFileError, invalid_definition};
use crate::persistence::document::{AttributeKindDocument, CurrencyFormatDocument};

pub(super) fn snapshot(
    currency: &iso_currency::Currency,
    format: &CurrencyFormat,
    precision: u32,
) -> AttributeKindDocument {
    AttributeKindDocument::Currency {
        currency: currency.code().to_owned(),
        format: match format {
            CurrencyFormat::Symbol => CurrencyFormatDocument::Symbol,
            CurrencyFormat::Code => CurrencyFormatDocument::Code,
        },
        precision,
    }
}

pub(super) fn restore(
    name: &str,
    currency: String,
    format: CurrencyFormatDocument,
    precision: u32,
) -> Result<AttributeType, NativeFileError> {
    Ok(AttributeType::Currency {
        currency: iso_currency::Currency::from_code(&currency).ok_or_else(|| {
            invalid_definition(name, format!("currency code '{currency}' is invalid"))
        })?,
        format: match format {
            CurrencyFormatDocument::Symbol => CurrencyFormat::Symbol,
            CurrencyFormatDocument::Code => CurrencyFormat::Code,
        },
        precision,
    })
}
