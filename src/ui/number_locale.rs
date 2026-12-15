use crate::model::AttributeType;
use icu_decimal::{DecimalFormatter, input::Decimal};
use icu_locale::Locale;

pub(crate) fn display(kind: AttributeType, value: &str) -> Result<String, String> {
    if matches!(kind, AttributeType::Number { .. }) && !value.is_empty() {
        NumberLocale::system()?.format(value)
    } else {
        Ok(value.to_owned())
    }
}

pub(crate) fn parse(kind: AttributeType, value: &str) -> Result<String, String> {
    if matches!(kind, AttributeType::Number { .. }) && !value.is_empty() {
        NumberLocale::system()?.parse(value)
    } else {
        Ok(value.to_owned())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct NumberLocale {
    formatter: DecimalFormatter,
    digits: [String; 10],
    separator: String,
    grouping: Option<String>,
    negative_prefix: String,
    negative_suffix: String,
}

impl NumberLocale {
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

    pub(crate) fn new(name: &str) -> Result<Self, String> {
        let locale: Locale = name
            .parse()
            .map_err(|error| format!("Invalid locale '{name}': {error}"))?;
        let formatter = DecimalFormatter::try_new(locale.into(), Default::default())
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
            formatter,
            digits,
            separator,
            grouping,
            negative_prefix: prefix.to_owned(),
            negative_suffix: suffix.to_owned(),
        })
    }

    pub(crate) fn format(&self, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        let value: Decimal = value
            .parse()
            .map_err(|error| format!("Invalid stored decimal: {error}"))?;
        Ok(self.formatter.format(&value).to_string())
    }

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
