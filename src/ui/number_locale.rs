//! Formats and parses numeric and currency input using regional settings.

use crate::model::{AttributeType, CurrencyFormat};
use icu_decimal::{DecimalFormatter, input::Decimal};
use icu_experimental::dimension::currency::{CurrencyType, formatter::CurrencyFormatter};
use icu_locale::Locale;

/// Formats numeric or currency values for display in the system locale.
pub(crate) fn display(kind: &AttributeType, value: &str) -> Result<String, String> {
    match kind {
        AttributeType::Hyperlink => {
            crate::model::HyperlinkValue::decode(value).map(|link| link.description().to_owned())
        }
        AttributeType::Date { presentation, .. } => {
            crate::ui::date_locale::display(presentation, value)
        }
        AttributeType::Number { .. } if !value.is_empty() => NumberLocale::system()?.format(value),
        AttributeType::Currency {
            currency, format, ..
        } if !value.is_empty() => {
            NumberLocale::system()?.format_currency(*currency, *format, value)
        }
        _ => Ok(value.to_owned()),
    }
}

/// Converts localized numeric or currency input to its canonical representation.
pub(crate) fn parse(kind: &AttributeType, value: &str) -> Result<String, String> {
    match kind {
        AttributeType::Number { .. } if !value.is_empty() => NumberLocale::system()?.parse(value),
        AttributeType::Currency {
            currency, format, ..
        } if !value.is_empty() => NumberLocale::system()?.parse_currency(*currency, *format, value),
        _ => Ok(value.to_owned()),
    }
}

#[derive(Debug, Clone)]
pub(crate) struct NumberLocale {
    locale: Locale,
    formatter: DecimalFormatter,
    digits: [String; 10],
    separator: String,
    grouping: Option<String>,
    negative_prefix: String,
    negative_suffix: String,
}

impl NumberLocale {
    /// Returns the cached system number locale or its initialization error.
    pub(crate) fn system() -> Result<Self, String> {
        thread_local! {
            static LOCALE: Result<NumberLocale, String> = NumberLocale::load_system();
        }
        LOCALE.with(Clone::clone)
    }

    fn load_system() -> Result<Self, String> {
        let locale = sys_locale::get_locale()
            .ok_or_else(|| "The system number locale is unavailable.".to_owned())?;
        Self::new(&locale)
    }

    /// Initializes decimal formatting and parsing information for the named locale.
    pub(crate) fn new(name: &str) -> Result<Self, String> {
        let locale: Locale = name
            .parse()
            .map_err(|error| format!("Invalid locale '{name}': {error}"))?;
        let formatter = DecimalFormatter::try_new(locale.clone().into(), Default::default())
            .map_err(|error| format!("Cannot load number locale '{name}': {error}"))?;
        let digits =
            std::array::from_fn(|index| formatter.format(&Decimal::from(index as i32)).to_string());
        let example: Decimal = "1.1"
            .parse()
            .map_err(|error| format!("Cannot initialize number locale: {error}"))?;
        let decimal = formatter.format(&example).to_string();
        let separator = decimal
            .strip_prefix(&digits[1])
            .and_then(|value| value.strip_suffix(&digits[1]))
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("Cannot determine the decimal separator for '{name}'."))?
            .to_owned();
        let negative = formatter.format(&Decimal::from(-1)).to_string();
        let (prefix, suffix) = negative
            .split_once(&digits[1])
            .ok_or_else(|| format!("Cannot determine the negative sign for '{name}'."))?;
        let grouped = formatter
            .format(&Decimal::from(1_234_567_890_i64))
            .to_string();
        let symbols = digits
            .iter()
            .fold(grouped, |value, digit| value.replace(digit, ""));
        let grouping = symbols.chars().next().map(|symbol| symbol.to_string());
        if grouping
            .as_ref()
            .is_some_and(|group| !symbols.replace(group, "").is_empty())
        {
            return Err(format!(
                "Cannot determine the grouping separator for '{name}'."
            ));
        }
        Ok(Self {
            locale,
            formatter,
            digits,
            separator,
            grouping,
            negative_prefix: prefix.to_owned(),
            negative_suffix: suffix.to_owned(),
        })
    }

    /// Formats a canonical decimal string using this locale.
    pub(crate) fn format(&self, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }

        let value: Decimal = value
            .parse()
            .map_err(|error| format!("Invalid stored decimal: {error}"))?;
        Ok(self.formatter.format(&value).to_string())
    }

    fn currency_formatter(
        &self,
        currency: iso_currency::Currency,
        format: CurrencyFormat,
    ) -> Result<CurrencyFormatter<DecimalFormatter>, String> {
        let code = CurrencyType::try_from_str(currency.code())
            .map_err(|error| format!("Invalid currency code: {error}"))?;
        let preferences = self.locale.clone().into();
        let formatter = match format {
            CurrencyFormat::Symbol => {
                CurrencyFormatter::try_new_symbol(preferences, code, Default::default())
            }
            CurrencyFormat::Code => {
                CurrencyFormatter::try_new_code(preferences, code, Default::default())
            }
        };
        formatter.map_err(|error| format!("Cannot load currency format: {error}"))
    }

    /// Formats a canonical value using the requested currency and display format.
    pub(crate) fn format_currency(
        &self,
        currency: iso_currency::Currency,
        format: CurrencyFormat,
        value: &str,
    ) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        let negative = value.starts_with('-');
        let (prefix, suffix) = self.currency_affixes(currency, format, negative)?;
        // ICU's currency formatter applies the currency's standard precision;
        // the definition's configured precision is already present in the value.
        let number = self.format(value.strip_prefix('-').unwrap_or(value))?;
        Ok(format!("{prefix}{number}{suffix}"))
    }

    fn currency_affixes(
        &self,
        currency: iso_currency::Currency,
        format: CurrencyFormat,
        negative: bool,
    ) -> Result<(String, String), String> {
        let example: Decimal = if negative {
            "-1234567.89"
        } else {
            "1234567.89"
        }
        .parse()
        .map_err(|error| format!("Cannot initialize currency format: {error}"))?;
        let formatted = self
            .currency_formatter(currency, format)?
            .format_fixed_decimal(&example)
            .to_string();
        let first = formatted
            .char_indices()
            .find(|(_, ch)| self.digits.iter().any(|digit| digit.starts_with(*ch)))
            .map(|(index, _)| index)
            .ok_or_else(|| "Cannot determine currency format.".to_owned())?;
        let last = formatted
            .char_indices()
            .rev()
            .find(|(_, ch)| self.digits.iter().any(|digit| digit.starts_with(*ch)))
            .map(|(index, ch)| index + ch.len_utf8())
            .ok_or_else(|| "Cannot determine currency format.".to_owned())?;
        Ok((formatted[..first].to_owned(), formatted[last..].to_owned()))
    }

    /// Parses localized currency input into a canonical decimal string.
    pub(crate) fn parse_currency(
        &self,
        currency: iso_currency::Currency,
        format: CurrencyFormat,
        value: &str,
    ) -> Result<String, String> {
        if let Ok(number) = self.parse(value) {
            return Ok(number);
        }
        for negative in [false, true] {
            let (prefix, suffix) = self.currency_affixes(currency, format, negative)?;
            if let Some(number) = value
                .trim()
                .strip_prefix(&prefix)
                .and_then(|v| v.strip_suffix(&suffix))
            {
                let signed = if negative {
                    format!("-{number}")
                } else {
                    number.to_owned()
                };
                return self.parse(&signed);
            }
        }
        Err("Enter a localized number with the configured currency.".to_owned())
    }

    /// Parses localized decimal input into a canonical decimal string.
    pub(crate) fn parse(&self, value: &str) -> Result<String, String> {
        let mut value = value.trim();
        if value.is_empty() {
            return Ok(String::new());
        }
        let mut negative = false;
        if !self.negative_prefix.is_empty()
            && value.starts_with(&self.negative_prefix)
            && value.ends_with(&self.negative_suffix)
        {
            value = &value[self.negative_prefix.len()..value.len() - self.negative_suffix.len()];
            negative = true;
        } else if let Some(rest) = value.strip_prefix('-') {
            value = rest;
            negative = true;
        } else if let Some(rest) = value.strip_prefix('+') {
            value = rest;
        }
        let original = value;
        let mut grouped = false;
        let mut canonical = String::new();
        if negative {
            canonical.push('-');
        }
        while !value.is_empty() {
            if let Some(rest) = value.strip_prefix(&self.separator) {
                canonical.push('.');
                value = rest;
            } else if let Some(rest) = self
                .grouping
                .as_ref()
                .and_then(|group| value.strip_prefix(group))
            {
                grouped = true;
                value = rest;
            } else if let Some((index, digit)) = self
                .digits
                .iter()
                .enumerate()
                .find(|(_, digit)| value.starts_with(digit.as_str()))
            {
                canonical.push(char::from(b'0' + index as u8));
                value = &value[digit.len()..];
            } else if let Some(first) = value.chars().next().filter(|ch| ch.is_ascii_digit()) {
                canonical.push(first);
                value = &value[first.len_utf8()..];
            } else {
                return Err("Enter a number using the regional separators.".to_owned());
            }
        }
        rust_decimal::Decimal::from_str_exact(&canonical)
            .map_err(|_| "Enter a valid decimal number.".to_owned())?;
        if grouped {
            let expected = self.format(canonical.trim_start_matches('-'))?;
            let ascii = |value: &str| {
                self.digits
                    .iter()
                    .enumerate()
                    .fold(value.to_owned(), |value, (index, digit)| {
                        value.replace(digit, &index.to_string())
                    })
            };
            if ascii(original) != ascii(&expected) {
                return Err("Grouping separators do not match the regional format.".to_owned());
            }
        }
        Ok(canonical)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hyperlink_display_shows_description_not_encoded_value() {
        let link = crate::model::HyperlinkValue::new("Notes".into(), "https://example.com/".into())
            .unwrap();
        assert_eq!(
            display(&AttributeType::Hyperlink, &link.encode()).unwrap(),
            "Notes"
        );
        assert!(display(&AttributeType::Hyperlink, "invalid").is_err());
    }

    #[test]
    fn currency_round_trips_in_regional_symbol_and_code_formats() {
        for name in ["en-US", "de-DE", "fr-FR", "ar-EG"] {
            let locale = NumberLocale::new(name).unwrap();
            for format in [CurrencyFormat::Symbol, CurrencyFormat::Code] {
                for (currency, value) in [
                    (iso_currency::Currency::USD, "1234.50"),
                    (iso_currency::Currency::USD, "-1234.50"),
                    (iso_currency::Currency::USD, "1234"),
                    (iso_currency::Currency::JPY, "1234.50"),
                ] {
                    let display = locale.format_currency(currency, format, value).unwrap();
                    assert_eq!(
                        locale.parse_currency(currency, format, &display),
                        Ok(value.to_owned()),
                        "{name}: {display:?}"
                    );
                }
                let us = NumberLocale::new("en-US").unwrap();
                assert_eq!(
                    us.format_currency(
                        iso_currency::Currency::USD,
                        CurrencyFormat::Symbol,
                        "1234.50"
                    )
                    .unwrap(),
                    "$1,234.50"
                );
                assert_eq!(
                    us.format_currency(iso_currency::Currency::USD, CurrencyFormat::Symbol, "1234")
                        .unwrap(),
                    "$1,234"
                );
                let de = NumberLocale::new("de-DE").unwrap();
                assert_eq!(
                    de.format_currency(
                        iso_currency::Currency::EUR,
                        CurrencyFormat::Symbol,
                        "-1234.50"
                    )
                    .unwrap(),
                    "-1.234,50\u{a0}€"
                );
            }
        }
    }

    #[test]
    fn formats_and_parses_regional_numbers_without_losing_precision() {
        for (locale, display) in [
            ("en-US", "-1,234.50"),
            ("de-DE", "-1.234,50"),
            ("fr-FR", "-1\u{202f}234,50"),
        ] {
            let locale = NumberLocale::new(locale).unwrap();
            assert_eq!(locale.format("-1234.50").unwrap(), display);
            assert_eq!(locale.parse(display).unwrap(), "-1234.50");
        }
        let locale = NumberLocale::new("de-DE").unwrap();
        assert_eq!(locale.parse("1.234").unwrap(), "1234");
        assert_eq!(locale.parse("1234,5").unwrap(), "1234.5");
        assert!(locale.parse("12.34").is_err());
        assert!(locale.parse("1,2,3").is_err());
        for name in ["hi-IN", "ar-EG"] {
            let locale = NumberLocale::new(name).unwrap();
            let display = locale.format("-1234567.89").unwrap();
            assert_eq!(locale.parse(&display).unwrap(), "-1234567.89");
        }
    }
}
