//! Formats stored Gregorian dates using locale-aware presentation settings.

use crate::model::{AttributeDefinitionType, DatePresentation, DateType};
use chrono::{Datelike, NaiveDate};
use icu_calendar::{Date, Gregorian};
use icu_datetime::{
    FixedCalendarDateTimeFormatter,
    fieldsets::{M, YMD},
};
use icu_locale::Locale;

pub(crate) fn display(presentation: &DatePresentation, value: &str) -> Result<String, String> {
    if value.is_empty() {
        return Ok(String::new());
    }
    thread_local! {
        static LOCALE: Result<DateLocale, String> = DateLocale::system();
    }
    LOCALE.with(|locale| {
        locale
            .as_ref()
            .map_err(Clone::clone)?
            .format(presentation, value)
    })
}

struct DateLocale {
    short: FixedCalendarDateTimeFormatter<Gregorian, YMD>,
    medium: FixedCalendarDateTimeFormatter<Gregorian, YMD>,
    long: FixedCalendarDateTimeFormatter<Gregorian, YMD>,
    month: FixedCalendarDateTimeFormatter<Gregorian, M>,
}

impl DateLocale {
    fn system() -> Result<Self, String> {
        let name = sys_locale::get_locale()
            .ok_or_else(|| "The system date locale is unavailable.".to_owned())?;
        Self::new(&name)
    }

    fn new(name: &str) -> Result<Self, String> {
        let locale: Locale = name
            .parse()
            .map_err(|error| format!("Invalid locale '{name}': {error}"))?;
        let error = |error| format!("Cannot load date locale '{name}': {error}");
        Ok(Self {
            short: FixedCalendarDateTimeFormatter::try_new(locale.clone().into(), YMD::short())
                .map_err(error)?,
            medium: FixedCalendarDateTimeFormatter::try_new(locale.clone().into(), YMD::medium())
                .map_err(error)?,
            long: FixedCalendarDateTimeFormatter::try_new(locale.clone().into(), YMD::long())
                .map_err(error)?,
            month: FixedCalendarDateTimeFormatter::try_new(locale.into(), M::medium())
                .map_err(error)?,
        })
    }

    fn format(&self, presentation: &DatePresentation, value: &str) -> Result<String, String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        DateType::default().normalize_value(value)?;
        let parsed = NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map_err(|error| format!("Invalid Date value: {error}"))?;
        let date = Date::try_new_gregorian(parsed.year(), parsed.month() as u8, parsed.day() as u8)
            .map_err(|error| format!("Invalid Gregorian date: {error}"))?;
        Ok(match presentation {
            DatePresentation::Short => self.short.format(&date).to_string(),
            DatePresentation::Medium => self.medium.format(&date).to_string(),
            DatePresentation::Long => self.long.format(&date).to_string(),
            DatePresentation::Custom(pattern) => {
                presentation.validate()?;
                let mut result = String::new();
                for part in pattern.split_inclusive(['-', '/']) {
                    let (token, separator) = if part.ends_with(['-', '/']) {
                        part.split_at(part.len() - 1)
                    } else {
                        (part, "")
                    };
                    match token {
                        "d" => result.push_str(&parsed.day().to_string()),
                        "dd" => result.push_str(&format!("{:02}", parsed.day())),
                        "mm" => result.push_str(&format!("{:02}", parsed.month())),
                        "mmm" => result.push_str(&self.month.format(&date).to_string()),
                        "yy" => result.push_str(&format!("{:02}", parsed.year() % 100)),
                        "yyyy" => result.push_str(&format!("{:04}", parsed.year())),
                        _ => return Err(format!("Invalid Date format token '{token}'.")),
                    }
                    result.push_str(separator);
                }
                result
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_locale_and_custom_patterns_without_changing_the_date() {
        let en = DateLocale::new("en-US").unwrap();
        let de = DateLocale::new("de-DE").unwrap();
        let value = "2024-02-09";
        assert_eq!(
            en.format(&DatePresentation::Short, value).unwrap(),
            "2/9/24"
        );
        assert_eq!(
            de.format(&DatePresentation::Short, value).unwrap(),
            "09.02.24"
        );
        assert_eq!(
            en.format(&DatePresentation::Medium, value).unwrap(),
            "Feb 9, 2024"
        );
        assert_eq!(
            en.format(&DatePresentation::Long, value).unwrap(),
            "February 9, 2024"
        );
        assert_ne!(
            en.format(&DatePresentation::Long, value).unwrap(),
            de.format(&DatePresentation::Long, value).unwrap()
        );
        assert_eq!(
            en.format(&DatePresentation::Custom("d/mm/yyyy".into()), value)
                .unwrap(),
            "9/02/2024"
        );
        assert_eq!(
            en.format(&DatePresentation::Custom("mmm/yy".into()), value)
                .unwrap(),
            "Feb/24"
        );
        assert_eq!(
            en.format(&DatePresentation::Custom("dd-mm".into()), value)
                .unwrap(),
            "09-02"
        );
        assert_eq!(
            en.format(&DatePresentation::Custom("yyyy".into()), "0001-01-01")
                .unwrap(),
            "0001"
        );
        assert_ne!(
            en.format(&DatePresentation::Custom("mmm/yy".into()), "2024-03-09")
                .unwrap(),
            de.format(&DatePresentation::Custom("mmm/yy".into()), "2024-03-09")
                .unwrap()
        );
        assert_eq!(value, "2024-02-09");
        assert!(
            en.format(&DatePresentation::Custom("dd//mm".into()), value)
                .is_err()
        );
        assert!(en.format(&DatePresentation::Medium, "1900-02-29").is_err());
    }

    #[test]
    fn always_uses_gregorian_even_with_another_calendar_preference() {
        let normal = DateLocale::new("th-TH").unwrap();
        let buddhist = DateLocale::new("th-TH-u-ca-buddhist").unwrap();
        assert_eq!(
            normal
                .format(&DatePresentation::Long, "2024-02-09")
                .unwrap(),
            buddhist
                .format(&DatePresentation::Long, "2024-02-09")
                .unwrap()
        );
        assert!(
            buddhist
                .format(&DatePresentation::Long, "2024-02-09")
                .unwrap()
                .contains("2024")
        );
    }
}
