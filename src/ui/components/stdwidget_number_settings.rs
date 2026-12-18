//! Adapts the number settings draft to a localized child settings dialog.

use crate::model::NumberSettingsDraft;
use crate::ui::components::stdwidget_dialog;
use crate::ui::number_locale::NumberLocale;
use crate::ui::style::{
    DIALOG_FIELD_SPACING, DIALOG_INPUT_PADDING, DIALOG_LABEL_WIDTH, DIALOG_SETTINGS_HEIGHT,
    DIALOG_SETTINGS_WIDTH, ERROR, INK, attribute_input_style,
};
use iced::widget::{column, row, text, text_input};
use iced::{Element, Fill, Task, color};

pub(crate) const PRECISION_INPUT_ID: &str = "number-settings-precision";
const MINIMUM_INPUT_ID: &str = "number-settings-min";
const MAXIMUM_INPUT_ID: &str = "number-settings-max";
const DEFAULT_INPUT_ID: &str = "number-settings-default";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Precision(String),
    Minimum(String),
    Maximum(String),
    Default(String),
    Blur(Field),
    MoveFocus(bool),
    Save,
    Cancel,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Field {
    Precision,
    Minimum,
    Maximum,
    Default,
}

impl Field {
    fn index(self) -> usize {
        match self {
            Self::Precision => 0,
            Self::Minimum => 1,
            Self::Maximum => 2,
            Self::Default => 3,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: NumberSettingsDraft,
    locale: Result<NumberLocale, String>,
    error: Option<String>,
    touched: [bool; 4],
    field_errors: [Option<String>; 4],
}

pub(crate) enum Outcome {
    None,
    MoveFocus(bool),
    Save(NumberSettingsDraft),
    Cancel,
}

impl State {
    /// Creates a dialog around localized, independently editable settings.
    pub(crate) fn new(draft: NumberSettingsDraft, locale: Result<NumberLocale, String>) -> Self {
        Self {
            draft,
            locale,
            error: None,
            touched: [false; 4],
            field_errors: Default::default(),
        }
    }

    #[cfg(test)]
    pub(super) fn field_error(&self, field: Field) -> Option<&str> {
        self.field_errors[field.index()].as_deref()
    }

    fn refresh_field_errors(&mut self) {
        let Ok(locale) = &self.locale else {
            self.field_errors = Default::default();
            return;
        };
        let mut errors: [Option<String>; 4] = Default::default();
        let candidate =
            |precision: &str, min: &str, max: &str, default_value: &str| NumberSettingsDraft {
                precision: precision.to_owned(),
                min: min.to_owned(),
                max: max.to_owned(),
                default_value: default_value.to_owned(),
            };
        if let Err(error) = candidate(&self.draft.precision, "", "", "").validated() {
            errors[Field::Precision.index()] = Some(error);
        }
        let parse = |value: &str| locale.parse(value);
        let minimum = parse(&self.draft.min);
        let maximum = parse(&self.draft.max);
        let default = parse(&self.draft.default_value);
        for (field, result) in [
            (Field::Minimum, &minimum),
            (Field::Maximum, &maximum),
            (Field::Default, &default),
        ] {
            if let Err(error) = result {
                errors[field.index()] = Some(error.clone());
            }
        }
        for (field, value) in [(Field::Minimum, &minimum), (Field::Maximum, &maximum)] {
            if let Ok(value) = value
                && let Err(error) = candidate("2", value, "", "").validated()
            {
                errors[field.index()] = Some(error);
            }
        }
        let precision = if errors[Field::Precision.index()].is_none() {
            self.draft.precision.as_str()
        } else {
            "2"
        };
        if let Ok(default) = &default
            && let Err(error) = candidate(precision, "", "", default).validated()
        {
            errors[Field::Default.index()] = Some(error);
        }
        if let (Ok(min), Ok(max)) = (&minimum, &maximum)
            && errors[Field::Minimum.index()].is_none()
            && errors[Field::Maximum.index()].is_none()
        {
            if let Err(error) = candidate(precision, min, max, "").validated() {
                errors[Field::Minimum.index()] = Some(error.clone());
                errors[Field::Maximum.index()] = Some(error);
            } else if let Ok(default) = &default
                && errors[Field::Default.index()].is_none()
                && let Err(error) = candidate(precision, min, max, default).validated()
            {
                errors[Field::Default.index()] = Some(error);
            }
        }
        for (index, error) in errors.into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    fn validated(&self) -> Result<NumberSettingsDraft, String> {
        let locale = self.locale.as_ref().map_err(Clone::clone)?;
        let parse = |label: &str, value: &str| {
            locale
                .parse(value)
                .map_err(|error| format!("{label}: {error}"))
        };
        let canonical = NumberSettingsDraft {
            precision: self.draft.precision.clone(),
            min: parse("Minimum", &self.draft.min)?,
            max: parse("Maximum", &self.draft.max)?,
            default_value: parse("Default", &self.draft.default_value)?,
        };
        let settings = canonical.validated()?;
        Ok(NumberSettingsDraft {
            precision: settings.precision.to_string(),
            min: locale.format(
                &settings
                    .min
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
            )?,
            max: locale.format(
                &settings
                    .max
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
            )?,
            default_value: locale.format(&settings.default_value)?,
        })
    }

    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Precision(value) => self.draft.precision = value,
            Event::Minimum(value) => self.draft.min = value,
            Event::Maximum(value) => self.draft.max = value,
            Event::Default(value) => self.draft.default_value = value,
            Event::Blur(field) => {
                self.touched[field.index()] = true;
                self.refresh_field_errors();
                if let Err(error) = &self.locale {
                    self.error = Some(error.clone());
                }
                return Outcome::None;
            }
            Event::MoveFocus(reverse) => return Outcome::MoveFocus(reverse),
            Event::Save => {
                self.touched.fill(true);
                self.refresh_field_errors();
                match self.validated() {
                    Ok(settings) => return Outcome::Save(settings),
                    Err(error) => {
                        self.error = Some(error);
                        return Outcome::None;
                    }
                }
            }
            Event::Cancel => return Outcome::Cancel,
        }
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    /// Builds the number settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        fn field(
            label: &'static str,
            value: &str,
            id: &'static str,
            event: fn(String) -> Event,
            which: Field,
            error: Option<&str>,
        ) -> Element<'static, Event> {
            let invalid = error.is_some();
            let input = text_input("", value)
                .id(id)
                .on_input(event)
                .padding(DIALOG_INPUT_PADDING)
                .style(move |theme, status| {
                    let mut style = attribute_input_style(theme, status);
                    if invalid {
                        style.border.color = ERROR;
                    }
                    style
                })
                .width(Fill);
            let mut input_and_error =
                column![stdwidget_dialog::observe_blur(input, Event::Blur(which))]
                    .spacing(DIALOG_FIELD_SPACING);
            if let Some(error) = error {
                input_and_error =
                    input_and_error.push(text(error.to_owned()).size(14).color(ERROR));
            }
            row![
                text(label).width(DIALOG_LABEL_WIDTH).size(14).color(INK),
                input_and_error,
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center)
            .into()
        }

        let mut content = column![
            text("Number settings").size(22).color(INK),
            text("Precision is 0–9 decimal places. Bounds are inclusive and optional.")
                .size(13)
                .color(INK),
            text("Use regional number separators. Leave the default empty for no default.")
                .size(13)
                .color(INK),
            text("Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.")
                .size(13)
                .color(INK),
            text("Save stages these settings; save Attributes to apply them.")
                .size(13)
                .color(INK),
            field(
                "Precision",
                &self.draft.precision,
                PRECISION_INPUT_ID,
                Event::Precision,
                Field::Precision,
                self.field_errors[Field::Precision.index()].as_deref()
            ),
            field(
                "Minimum",
                &self.draft.min,
                MINIMUM_INPUT_ID,
                Event::Minimum,
                Field::Minimum,
                self.field_errors[Field::Minimum.index()].as_deref()
            ),
            field(
                "Maximum",
                &self.draft.max,
                MAXIMUM_INPUT_ID,
                Event::Maximum,
                Field::Maximum,
                self.field_errors[Field::Maximum.index()].as_deref()
            ),
            field(
                "Default",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Field::Default,
                self.field_errors[Field::Default.index()].as_deref()
            ),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }
        stdwidget_dialog::panel(
            stdwidget_dialog::NUMBER_SCOPE,
            DIALOG_SETTINGS_WIDTH,
            DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(Event::Save, Event::Cancel),
        )
    }
}

/// Moves focus among dialog fields without entering the parent dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::NUMBER_SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> NumberSettingsDraft {
        NumberSettingsDraft {
            precision: "2".into(),
            min: String::new(),
            max: String::new(),
            default_value: String::new(),
        }
    }

    #[test]
    fn invalid_localized_input_keeps_the_draft_and_reports_the_error() {
        let mut state = State::new(draft(), NumberLocale::new("de-DE"));
        state.update(Event::Minimum("1.5".into()));
        assert!(matches!(state.update(Event::Save), Outcome::None));
        assert!(state.error.as_deref().unwrap().starts_with("Minimum:"));
        assert_eq!(state.draft.min, "1.5");
        state.update(Event::Minimum("1,5".into()));
        state.update(Event::Default("1,505".into()));
        let Outcome::Save(settings) = state.update(Event::Save) else {
            panic!("valid regional input should save: {:?}", state.error);
        };
        assert_eq!(settings.min, "1,5");
        assert_eq!(settings.default_value, "1,51");
    }

    #[test]
    fn unavailable_locale_is_reported_without_discarding_input() {
        let mut state = State::new(draft(), Err("Locale unavailable.".into()));
        state.update(Event::Default("1,5".into()));
        assert!(matches!(state.update(Event::Save), Outcome::None));
        assert_eq!(state.error.as_deref(), Some("Locale unavailable."));
        assert_eq!(state.draft.default_value, "1,5");
    }

    #[test]
    fn blur_reports_localized_errors_and_corrections_clear_them() {
        let mut state = State::new(draft(), NumberLocale::new("de-DE"));
        state.update(Event::Minimum("1.5".into()));
        assert!(state.field_errors[Field::Minimum.index()].is_none());
        state.update(Event::Blur(Field::Minimum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        state.update(Event::Minimum("1,5".into()));
        assert!(state.field_errors[Field::Minimum.index()].is_none());

        state.update(Event::Precision("10".into()));
        state.update(Event::Blur(Field::Precision));
        assert!(state.field_errors[Field::Precision.index()].is_some());
        state.update(Event::Precision("2".into()));
        assert!(state.field_errors[Field::Precision.index()].is_none());
    }

    #[test]
    fn touched_range_and_default_errors_follow_dependent_edits() {
        let mut state = State::new(draft(), NumberLocale::new("en-US"));
        state.update(Event::Minimum("5".into()));
        state.update(Event::Maximum("4".into()));
        state.update(Event::Blur(Field::Minimum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        assert!(state.field_errors[Field::Maximum.index()].is_none());
        state.update(Event::Blur(Field::Maximum));
        assert!(state.field_errors[Field::Maximum.index()].is_some());
        state.update(Event::Maximum("8".into()));
        assert!(state.field_errors[Field::Minimum.index()].is_none());
        assert!(state.field_errors[Field::Maximum.index()].is_none());

        state.update(Event::Default("9".into()));
        state.update(Event::Blur(Field::Default));
        assert!(state.field_errors[Field::Default.index()].is_some());
        state.update(Event::Maximum("10".into()));
        assert!(state.field_errors[Field::Default.index()].is_none());
        state.update(Event::Maximum("8".into()));
        assert!(state.field_errors[Field::Default.index()].is_some());
    }

    #[test]
    fn save_marks_untouched_invalid_fields_and_locale_errors_are_visible_on_blur() {
        let mut state = State::new(draft(), NumberLocale::new("en-US"));
        state.update(Event::Precision("10".into()));
        assert!(matches!(state.update(Event::Save), Outcome::None));
        assert!(state.field_errors[Field::Precision.index()].is_some());

        let mut state = State::new(draft(), Err("Locale unavailable.".into()));
        state.update(Event::Blur(Field::Default));
        assert_eq!(state.error.as_deref(), Some("Locale unavailable."));
    }
}
