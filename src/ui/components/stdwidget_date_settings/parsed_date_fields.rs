use crate::model::DateSettingsDraft;

pub(super) struct ParsedDateFields {
    pub(super) minimum: Result<String, String>,
    pub(super) maximum: Result<String, String>,
    pub(super) default: Result<String, String>,
}

impl ParsedDateFields {
    pub(super) fn from_draft(draft: &DateSettingsDraft) -> Self {
        fn parse(value: &str) -> Result<String, String> {
            if value.trim().is_empty() {
                Ok(String::new())
            } else {
                crate::ui::date_input::parse(value)
            }
        }

        Self {
            minimum: parse(&draft.min),
            maximum: parse(&draft.max),
            default: parse(&draft.default_value),
        }
    }

    pub(super) fn validate_bounds(
        &self,
        draft: &DateSettingsDraft,
    ) -> (Option<String>, Option<String>) {
        fn parse_error(
            parsed: &Result<String, String>,
            value: &str,
            label: &str,
        ) -> Option<String> {
            if parsed.is_err() && !value.trim().is_empty() {
                crate::ui::date_input::parse(value)
                    .err()
                    .map(|error| format!("{label}: {error}"))
            } else {
                None
            }
        }

        // Keep the error-reporting parse order: local dates may use the current year.
        let minimum_error = parse_error(&self.minimum, &draft.min, "Minimum");
        let maximum_error = parse_error(&self.maximum, &draft.max, "Maximum");
        if matches!((&self.minimum, &self.maximum), (Ok(min), Ok(max))
            if !min.is_empty() && !max.is_empty() && min > max)
        {
            let error = "Minimum date exceeds maximum date.".to_owned();
            (Some(error.clone()), Some(error))
        } else {
            (minimum_error, maximum_error)
        }
    }
}
