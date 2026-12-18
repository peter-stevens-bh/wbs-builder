//! Parses locale-specific Date input into canonical ISO date strings.

use chrono::{Datelike, NaiveDate};
use icu_calendar::{Date, Gregorian};
use icu_casemap::CaseMapper;
use icu_datetime::{
    FixedCalendarDateTimeFormatter,
    fieldsets::{M, YMD},
    parts,
};
use icu_locale::Locale;
use std::fmt;
use writeable::{Part, PartsWrite, Writeable};

use crate::ui::number_locale::NumberLocale;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Year,
    Month,
    Day,
}

#[derive(Default)]
struct PartWriter {
    text: String,
    parts: Vec<(usize, usize, Part)>,
}

impl fmt::Write for PartWriter {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        self.text.push_str(value);
        Ok(())
    }
}

impl PartsWrite for PartWriter {
    type SubPartsWrite = Self;

    fn with_part(
        &mut self,
        part: Part,
        mut write: impl FnMut(&mut Self) -> fmt::Result,
    ) -> fmt::Result {
        let start = self.text.len();
        write(self)?;
        let end = self.text.len();
        if start < end {
            self.parts.push((start, end, part));
        }
        Ok(())
    }
}

fn date_parts(value: &impl Writeable) -> Result<PartWriter, String> {
    let mut result = PartWriter::default();
    value
        .write_to_parts(&mut result)
        .map_err(|error| error.to_string())?;
    result.parts.sort_by_key(|(start, _, _)| *start);
    Ok(result)
}

fn without_direction_marks(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !matches!(ch, '\u{200e}' | '\u{200f}' | '\u{061c}'))
        .collect()
}

struct DateInputLocale {
    order: Vec<Field>,
    months: Vec<(String, u8)>,
    numbers: NumberLocale,
    two_digit_max: Option<i32>,
}

impl DateInputLocale {
    fn new(name: &str, two_digit_max: Option<i32>) -> Result<Self, String> {
        let locale: Locale = name
            .parse()
            .map_err(|error| format!("Invalid date locale '{name}': {error}"))?;
        let create_error = |error| format!("Cannot load date input locale '{name}': {error}");
        let short = FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(
            locale.clone().into(),
            YMD::short(),
        )
        .map_err(create_error)?;
        let medium = FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(
            locale.clone().into(),
            YMD::medium(),
        )
        .map_err(create_error)?;
        let long = FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(
            locale.clone().into(),
            YMD::long(),
        )
        .map_err(create_error)?;
        let month_short = FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(
            locale.clone().into(),
            M::medium(),
        )
        .map_err(create_error)?;
        let month_long =
            FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(locale.into(), M::long())
                .map_err(create_error)?;
        let sample = Date::try_new_gregorian(2001, 11, 22).map_err(|error| error.to_string())?;
        let parts = date_parts(&short.format(&sample))?;
        let order: Vec<_> = parts
            .parts
            .iter()
            .filter_map(|(_, _, part)| {
                if *part == parts::YEAR {
                    Some(Field::Year)
                } else if *part == parts::MONTH {
                    Some(Field::Month)
                } else if *part == parts::DAY {
                    Some(Field::Day)
                } else {
                    None
                }
            })
            .collect();
        if order.len() != 3
            || ![Field::Year, Field::Month, Field::Day]
                .iter()
                .all(|field| order.contains(field))
        {
            return Err(format!(
                "Cannot determine date field order for locale '{name}'."
            ));
        }
        let mapper = CaseMapper::new();
        let mut months = Vec::new();
        for month in 1..=12 {
            let date =
                Date::try_new_gregorian(2001, month, 22).map_err(|error| error.to_string())?;
            let mut names = vec![
                month_short.format(&date).to_string(),
                month_long.format(&date).to_string(),
            ];
            for formatted in [
                date_parts(&medium.format(&date))?,
                date_parts(&long.format(&date))?,
            ] {
                for (start, end, part) in &formatted.parts {
                    if *part == parts::MONTH {
                        names.push(formatted.text[*start..*end].to_owned());
                    }
                }
            }
            for name in names {
                let folded = mapper
                    .fold_string(&without_direction_marks(name.trim()))
                    .into_owned();
                for candidate in [folded.as_str(), folded.trim_end_matches('.')] {
                    if !candidate.is_empty() && candidate.chars().any(|ch| ch.is_alphabetic()) {
                        months.push((candidate.to_owned(), month));
                    }
                }
            }
        }
        months.sort_by_key(|item| std::cmp::Reverse(item.0.len()));
        months.dedup();
        Ok(Self {
            order,
            months,
            numbers: NumberLocale::new(name)?,
            two_digit_max,
        })
    }

    fn parse(&self, value: &str, current_year: i32) -> Result<String, String> {
        let value = value.trim();
        if value.is_empty() {
            return Ok(String::new());
        }
        // ISO is unambiguous in every locale.
        if is_iso_candidate(value) {
            return validate_date(value);
        }
        let clean = without_direction_marks(value);
        let folded = CaseMapper::new().fold_string(&clean).into_owned();
        let boundary = |ch: char| ch.is_whitespace() || matches!(ch, '/' | '-' | '.' | ',');
        let mut found = Vec::new();
        for (alias, month) in &self.months {
            for (start, _) in folded.match_indices(alias) {
                let end = start + alias.len();
                if folded[..start].chars().next_back().is_none_or(boundary)
                    && folded[end..].chars().next().is_none_or(boundary)
                {
                    found.push((start, end, *month));
                }
            }
        }
        let (tokens, named_month) = if let Some(&(start, end, month)) = found.first() {
            if found.iter().any(|(other_start, other_end, other_month)| {
                *other_month != month && *other_start == start && *other_end == end
            }) {
                return Err("The month name is ambiguous in this locale.".into());
            }
            let remainder = format!("{} {}", &folded[..start], &folded[end..]);
            (split_parts(&remainder), Some(month))
        } else {
            let tokens: Vec<_> = folded.split(['/', '-', '.']).map(str::trim).collect();
            if !(2..=3).contains(&tokens.len())
                || tokens
                    .iter()
                    .any(|token| token.is_empty() || token.chars().any(char::is_whitespace))
            {
                return Err("Separate date components with a single '/', '-' or '.'.".into());
            }
            (tokens.into_iter().map(str::to_owned).collect(), None)
        };
        let numbers = tokens
            .iter()
            .map(|token| {
                let canonical = self.numbers.parse(token)?;
                if canonical.is_empty() || !canonical.chars().all(|ch| ch.is_ascii_digit()) {
                    return Err("Date components must be positive whole numbers.".into());
                }
                let number = canonical
                    .parse::<u32>()
                    .map_err(|_| "Date component is too large.".to_owned())?;
                Ok((number, canonical.len()))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut year = None;
        let mut month = named_month.map(u32::from);
        let mut day = None;
        if named_month.is_some() {
            match numbers.as_slice() {
                [(d, _)] => day = Some(*d),
                [first, second] => {
                    let year_first =
                        first.1 == 4 || (second.1 != 4 && self.order[0] == Field::Year);
                    let (y, d) = if year_first {
                        (first, second)
                    } else {
                        (second, first)
                    };
                    year = Some(self.year(*y)?);
                    day = Some(d.0);
                }
                _ => return Err("Enter a day, a month name, and an optional year.".into()),
            }
        } else {
            let fields: Vec<_> = if numbers.len() == 2 {
                self.order
                    .iter()
                    .copied()
                    .filter(|field| *field != Field::Year)
                    .collect()
            } else if numbers.len() == 3 {
                self.order.clone()
            } else {
                return Err("Enter a date in local order, with an optional year.".into());
            };
            for (field, number) in fields.into_iter().zip(numbers) {
                match field {
                    Field::Year => year = Some(self.year(number)?),
                    Field::Month => month = Some(number.0),
                    Field::Day => day = Some(number.0),
                }
            }
        }
        let year = year.unwrap_or(current_year);
        let date =
            NaiveDate::from_ymd_opt(year, month.unwrap_or_default(), day.unwrap_or_default())
                .filter(|date| (1..=9999).contains(&date.year()))
                .ok_or_else(|| "Enter a valid Gregorian date in years 0001–9999.".to_owned())?;
        Ok(format!(
            "{:04}-{:02}-{:02}",
            date.year(),
            date.month(),
            date.day()
        ))
    }

    fn year(&self, (value, length): (u32, usize)) -> Result<i32, String> {
        if length == 4 {
            return i32::try_from(value).map_err(|error| error.to_string());
        }
        if length != 2 {
            return Err("Enter a four-digit year.".into());
        }
        let max = self
            .two_digit_max
            .ok_or("Two-digit year settings are unavailable; enter a four-digit year.")?;
        let value = value as i32;
        let century = max.div_euclid(100) * 100;
        Ok(if value <= max.rem_euclid(100) {
            century + value
        } else {
            century - 100 + value
        })
    }
}

fn split_parts(value: &str) -> Vec<String> {
    value
        .split(|ch: char| ch.is_whitespace() || matches!(ch, '/' | '-' | '.' | ','))
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn validate_date(value: &str) -> Result<String, String> {
    use crate::model::{AttributeDefinitionType, DateType};
    DateType::default().normalize_value(value)
}

fn is_iso_candidate(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value.as_bytes()[..4].iter().all(u8::is_ascii_digit)
}

#[cfg(target_os = "windows")]
fn system_two_digit_max() -> Option<i32> {
    use windows_sys::Win32::Globalization::{
        CAL_GREGORIAN, CAL_ITWODIGITYEARMAX, CAL_RETURN_NUMBER, GetCalendarInfoEx,
    };
    let mut max = 0u32;
    // Null selects the user's locale; CAL_RETURN_NUMBER writes only to max.
    let result = unsafe {
        GetCalendarInfoEx(
            std::ptr::null(),
            CAL_GREGORIAN,
            std::ptr::null(),
            CAL_ITWODIGITYEARMAX | CAL_RETURN_NUMBER,
            std::ptr::null_mut(),
            0,
            &mut max,
        )
    };
    (result != 0 && (99..=9999).contains(&max)).then_some(max as i32)
}

#[cfg(not(target_os = "windows"))]
fn system_two_digit_max() -> Option<i32> {
    None
}

pub(crate) fn parse(value: &str) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    if is_iso_candidate(value) {
        return validate_date(value);
    }
    thread_local! {
        static LOCALE: Result<DateInputLocale, String> = sys_locale::get_locale()
            .ok_or_else(|| "The system date locale is unavailable.".to_owned())
            .and_then(|name| DateInputLocale::new(&name, system_two_digit_max()));
    }
    LOCALE.with(|locale| {
        locale
            .as_ref()
            .map_err(Clone::clone)?
            .parse(value, chrono::Local::now().year())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_local_numeric_month_names_current_year_and_cutoff() {
        let us = DateInputLocale::new("en-US", Some(2029)).unwrap();
        let de = DateInputLocale::new("de-DE", None).unwrap();
        for (input, expected) in [
            ("2/9/2024", "2024-02-09"),
            ("2-9", "2026-02-09"),
            ("9 Feb 2024", "2024-02-09"),
            ("February 9, 2024", "2024-02-09"),
            ("2/9/29", "2029-02-09"),
            ("2/9/30", "1930-02-09"),
            ("2024-02-09", "2024-02-09"),
        ] {
            assert_eq!(us.parse(input, 2026).unwrap(), expected, "{input}");
        }
        for (input, expected) in [
            ("09.02.2024", "2024-02-09"),
            ("9.2", "2026-02-09"),
            ("9 März 2024", "2024-03-09"),
        ] {
            assert_eq!(de.parse(input, 2026).unwrap(), expected, "{input}");
        }
        for input in [
            "9.2.24",
            "29.02.2023",
            "2/30/2024",
            "13/40/2024",
            "nonsense",
            "9..2.2024",
            "/9/2/2024",
            "9 2 2024",
        ] {
            assert!(de.parse(input, 2026).is_err(), "{input}");
        }
    }

    #[test]
    fn handles_year_first_locales_and_localized_digits_and_names() {
        let japanese = DateInputLocale::new("ja-JP", None).unwrap();
        let arabic = DateInputLocale::new("ar-EG", None).unwrap();
        let french = DateInputLocale::new("fr-FR", None).unwrap();
        assert_eq!(japanese.parse("2024/2/9", 2026).unwrap(), "2024-02-09");
        assert_eq!(japanese.parse("2/9", 2026).unwrap(), "2026-02-09");
        assert_eq!(arabic.parse("٩/٢/٢٠٢٤", 2026).unwrap(), "2024-02-09");
        assert_eq!(french.parse("9 FÉVR. 2024", 2026).unwrap(), "2024-02-09");
        assert_eq!(french.parse("9 février", 2026).unwrap(), "2026-02-09");
    }
}
