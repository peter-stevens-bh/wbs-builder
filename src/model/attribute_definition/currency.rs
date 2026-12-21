//! Validates editable currency settings and canonical values.

use super::CurrencyFormat;
use rust_decimal::{Decimal, RoundingStrategy};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrencySettings {
    pub currency: iso_currency::Currency,
    pub format: CurrencyFormat,
    pub precision: u32,
    pub default_value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrencySettingsDraft {
    pub currency: iso_currency::Currency,
    pub format: CurrencyFormat,
    pub precision: String,
    pub default_value: String,
}

impl CurrencySettingsDraft {
    /// Validates a draft containing a canonical decimal default value.
    pub fn validated(&self) -> Result<CurrencySettings, String> {
        let precision = self
            .precision
            .trim()
            .parse::<u32>()
            .map_err(|_| "precision must be 0 or 2.".to_owned())?;
        validate_precision(precision)?;
        Ok(CurrencySettings {
            currency: self.currency,
            format: self.format,
            precision,
            default_value: normalize_value(precision, &self.default_value)?,
        })
    }
}

pub(super) fn validate_precision(precision: u32) -> Result<(), String> {
    if precision == 0 || precision == 2 {
        Ok(())
    } else {
        Err("precision must be 0 or 2.".to_owned())
    }
}

pub(super) fn normalize_value(precision: u32, value: &str) -> Result<String, String> {
    if value.is_empty() {
        return Ok(String::new());
    }
    validate_precision(precision)?;
    let number = Decimal::from_str_exact(value.trim())
        .map_err(|_| "expected a decimal number within the supported range.".to_owned())?;
    let mut rounded =
        number.round_dp_with_strategy(precision, RoundingStrategy::MidpointAwayFromZero);
    rounded.rescale(precision);
    if rounded.scale() != precision {
        return Err("value exceeds the supported range for the configured precision.".to_owned());
    }
    Ok(rounded.to_string())
}
