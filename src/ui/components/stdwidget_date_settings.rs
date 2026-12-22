//! Adapts the Date presentation draft to a child settings dialog.

use crate::model::{DateFormat, DatePresentation, DateSettings, DateSettingsDraft};
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogHandler, DialogOutcome};
use crate::ui::components::{stdwidget_choice, stdwidget_dialog};
use crate::ui::style::{
    Style, ERROR,
};
use iced::widget::{column, row, text};
use iced::{Element, Task, color};

const EXAMPLE_PATTERN: &str = "d/mm/yyyy";
const EXAMPLE_DATE: &str = "2004-02-09";
pub(crate) const FORMAT_INPUT_ID: &str = "date-settings-format";
pub(crate) const PATTERN_INPUT_ID: &str = "date-settings-pattern";
pub(crate) const MINIMUM_INPUT_ID: &str = "date-settings-min";
const MAXIMUM_INPUT_ID: &str = "date-settings-max";
const DEFAULT_INPUT_ID: &str = "date-settings-default";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Format(DateFormat),
    Pattern(String),
    Minimum(String),
    Maximum(String),
    Default(String),
    Blur(Field),
    Dialog(DialogAction),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Format,
    Pattern,
    Minimum,
    Maximum,
    Default,
}

impl Field {
    fn index(self) -> usize {
        match self {
            Field::Format => 0,
            Field::Pattern => 1,
            Field::Minimum => 2,
            Field::Maximum => 3,
            Field::Default => 4,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: DateSettingsDraft,
    error: Option<String>,
    touched: [bool; 5],
    field_errors: [Option<String>; 5],
}

pub(crate) type Outcome = DialogOutcome<DateSettings>;

impl DialogHandler for State {
    type Saved = DateSettings;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        self.validated()
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    pub(crate) fn new(draft: DateSettingsDraft) -> Self {
        Self {
            draft,
            error: None,
            touched: [false; 5],
            field_errors: [None, None, None, None, None],
        }
    }

    fn canonical_fields(&self) -> ([Option<String>; 5], Option<String>) {
        let mut values = [None, None, None, None, None];
        let mut parse_error = None;
        for (field, label, value) in [
            (Field::Minimum, "Minimum", self.draft.min.as_str()),
            (Field::Maximum, "Maximum", self.draft.max.as_str()),
            (Field::Default, "Default", self.draft.default_value.as_str()),
        ] {
            if value.trim().is_empty() {
                values[field.index()] = Some(String::new());
            } else {
                match crate::ui::date_input::parse(value) {
                    Ok(canonical) => values[field.index()] = Some(canonical),
                    Err(error) => {
                        values[field.index()] = None;
                        if parse_error.is_none() {
                            parse_error = Some(format!("{label}: {error}"));
                        }
                    }
                }
            }
        }
        (values, parse_error)
    }

    fn refresh_field_errors(&mut self) {
        let (values, _) = self.canonical_fields();
        let pattern_error = if self.draft.format == DateFormat::Custom {
            DatePresentation::Custom(self.draft.custom_pattern.clone())
                .validate()
                .err()
        } else {
            None
        };
        let minimum_error = match &values[Field::Minimum.index()] {
            None if !self.draft.min.trim().is_empty() => {
                crate::ui::date_input::parse(&self.draft.min)
                    .err()
                    .map(|error| format!("Minimum: {error}"))
            }
            Some(min) if !min.is_empty() => match &values[Field::Maximum.index()] {
                Some(max) if !max.is_empty() && min > max => {
                    Some("Minimum date exceeds maximum date.".to_owned())
                }
                _ => None,
            },
            _ => None,
        };
        let maximum_error = match &values[Field::Maximum.index()] {
            None if !self.draft.max.trim().is_empty() => {
                crate::ui::date_input::parse(&self.draft.max)
                    .err()
                    .map(|error| format!("Maximum: {error}"))
            }
            Some(max) if !max.is_empty() => match &values[Field::Minimum.index()] {
                Some(min) if !min.is_empty() && min > max => {
                    Some("Minimum date exceeds maximum date.".to_owned())
                }
                _ => None,
            },
            _ => None,
        };
        let default_error = match &values[Field::Default.index()] {
            None if !self.draft.default_value.trim().is_empty() => {
                crate::ui::date_input::parse(&self.draft.default_value)
                    .err()
                    .map(|error| format!("Default: {error}"))
            }
            Some(default) => {
                if default.is_empty() {
                    None
                } else {
                    let mut draft = self.draft.clone();
                    draft.min = values[Field::Minimum.index()].clone().unwrap_or_default();
                    draft.max = values[Field::Maximum.index()].clone().unwrap_or_default();
                    draft.default_value = default.clone();
                    draft.validated().err()
                }
            }
            _ => None,
        };
        let format_error = pattern_error.as_ref().and_then(|_| {
            (self.draft.format == DateFormat::Custom)
                .then(|| "Choose a valid custom pattern.".to_owned())
        });
        let errors = [
            format_error,
            pattern_error,
            minimum_error,
            maximum_error,
            default_error,
        ];
        for (index, error) in errors.into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    pub(crate) fn field_error(&self, field: Field) -> Option<&str> {
        self.field_errors[field.index()].as_deref()
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        if !matches!(event, Event::Dialog(DialogAction::Save)) {
            self.error = None;
        }
        match event {
            Event::Format(format) => {
                self.draft.format = format;
                self.error = None;
                self.touched[Field::Format.index()] = true;
                if format == DateFormat::Custom {
                    self.touched[Field::Pattern.index()] = true;
                }
                self.refresh_field_errors();
            }
            Event::Pattern(pattern) => {
                self.draft.custom_pattern = pattern;
                self.error = None;
                self.touched[Field::Pattern.index()] = true;
                self.refresh_field_errors();
            }
            Event::Minimum(value) => {
                self.draft.min = value;
                self.error = None;
                self.refresh_field_errors();
            }
            Event::Maximum(value) => {
                self.draft.max = value;
                self.error = None;
                self.refresh_field_errors();
            }
            Event::Default(value) => {
                self.draft.default_value = value;
                self.error = None;
                self.refresh_field_errors();
            }
            Event::Blur(field) => {
                self.touched[field.index()] = true;
                self.refresh_field_errors();
                return Outcome::None;
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        Outcome::None
    }

    fn validated(&self) -> Result<DateSettings, String> {
        let mut canonical = self.draft.clone();
        for (label, value) in [
            ("Minimum", &mut canonical.min),
            ("Maximum", &mut canonical.max),
            ("Default", &mut canonical.default_value),
        ] {
            *value =
                crate::ui::date_input::parse(value).map_err(|error| format!("{label}: {error}"))?;
        }
        canonical.validated()
    }

    fn example(&self) -> Result<(&str, String), String> {
        let pattern = if self.draft.custom_pattern.is_empty() {
            EXAMPLE_PATTERN
        } else {
            &self.draft.custom_pattern
        };
        let presentation = DatePresentation::Custom(pattern.to_owned());
        presentation.validate()?;
        let value = crate::ui::date_locale::display(&presentation, EXAMPLE_DATE)?;
        Ok((pattern, value))
    }

    pub(crate) fn view(&self) -> Element<'static, Event> {
        let format_invalid = self.field_error(Field::Format).is_some();
        let mut content = column![
            text("Date settings").size(22).color(Style::INK),
            text("Dates use the Gregorian calendar. Short, medium and long follow your locale.")
                .size(13)
                .color(Style::INK),
            text("Ctrl+Enter applies; Escape cancels.")
                .size(13)
                .color(Style::INK),
            text("Save stages these settings; save Attributes to apply them.")
                .size(13)
                .color(Style::INK),
            row![
                text("Format").width(Style::DIALOG_LABEL_WIDTH).size(14).color(Style::INK),
                {
                    let choice = stdwidget_choice::focusable_invalid(
                        vec![
                            DateFormat::Short,  
                            DateFormat::Medium,
                            DateFormat::Long,
                            DateFormat::Custom,
                        ],
                        Some(self.draft.format),
                        Event::Format,
                        Some(FORMAT_INPUT_ID),
                        format_invalid,
                    );
                    stdwidget_dialog::observe_blur(choice, Event::Blur(Field::Format))
                },
            ]
            .spacing(Style::DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(Style::DIALOG_FIELD_SPACING);
        if let Some(error) = self.field_error(Field::Format) {
            content = content.push(text(error.to_owned()).size(14).color(Style::ERROR));
        }
        if self.draft.format == DateFormat::Custom {
            content = content.push(stdwidget_dialog::text_field(
                "Pattern",
                EXAMPLE_PATTERN,
                &self.draft.custom_pattern,
                PATTERN_INPUT_ID,
                Event::Pattern,
                Event::Blur(Field::Pattern),
                self.field_error(Field::Pattern),
            ));
            content = content.push(
                text(match self.example() {
                    Ok((pattern, example)) => format!("Example ({pattern}, {EXAMPLE_DATE}): {example}"),
                    Err(error) => format!("Example unavailable: {error}"),
                })
                .size(13)
                .color(Style::INK),
            ).push(
                text("Use d, dd, mm, mmm, yy or yyyy, separated by - or /. Each component may appear once.")
                    .size(13).color(Style::INK),
            );
        }
        content = content
            .push(text("Bounds are inclusive. Enter dates in local order or ISO; leave fields empty for none.").size(13).color(Style::INK))
            .push(stdwidget_dialog::text_field("Minimum", "Optional date", &self.draft.min, MINIMUM_INPUT_ID, Event::Minimum, Event::Blur(Field::Minimum), self.field_error(Field::Minimum)))
            .push(stdwidget_dialog::text_field("Maximum", "Optional date", &self.draft.max, MAXIMUM_INPUT_ID, Event::Maximum, Event::Blur(Field::Maximum), self.field_error(Field::Maximum)))
            .push(stdwidget_dialog::text_field("Default", "Optional date", &self.draft.default_value, DEFAULT_INPUT_ID, Event::Default, Event::Blur(Field::Default), self.field_error(Field::Default)));
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(Style::ERROR));
        }
        stdwidget_dialog::panel(
            stdwidget_dialog::DATE_SCOPE,
            Style::DIALOG_STANDARD_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
        )
    }
}

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::DATE_SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_validates_pattern_bounds_and_default_and_corrections_clear_errors() {
        let mut state = State::new(DateSettingsDraft {
            format: DateFormat::Custom,
            custom_pattern: "dd//mm".into(),
            min: "2024-02-29".into(),
            max: "2024-02-28".into(),
            default_value: "2024-03-01".into(),
        });
        state.update(Event::Blur(Field::Pattern));
        state.update(Event::Blur(Field::Minimum));
        state.update(Event::Blur(Field::Maximum));
        state.update(Event::Blur(Field::Default));
        assert!(state.field_error(Field::Pattern).is_some());
        assert!(state.field_error(Field::Minimum).is_some());
        assert!(state.field_error(Field::Maximum).is_some());
        assert!(state.field_error(Field::Default).is_some());
        state.update(Event::Pattern("dd-mm-yyyy".into()));
        state.update(Event::Maximum("2024-03-31".into()));
        state.update(Event::Default("2024-03-01".into()));
        assert!(state.field_error(Field::Pattern).is_none());
        assert!(state.field_error(Field::Minimum).is_none());
        assert!(state.field_error(Field::Maximum).is_none());
        assert!(state.field_error(Field::Default).is_none());
    }

    #[test]
    fn save_marks_untouched_invalid_fields_and_keeps_the_draft() {
        let mut state = State::new(DateSettingsDraft {
            format: DateFormat::Custom,
            custom_pattern: "bad".into(),
            min: "not a date".into(),
            max: String::new(),
            default_value: "2024-02-30".into(),
        });
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.field_error(Field::Pattern).is_some());
        assert!(state.field_error(Field::Minimum).is_some());
        assert!(state.field_error(Field::Default).is_some());
        assert!(state.error.is_some());
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::MoveFocus(false))),
            Outcome::MoveFocus(false)
        ));
        assert!(state.error.is_none());
        assert!(state.field_error(Field::Pattern).is_some());
        assert_eq!(state.draft.custom_pattern, "bad");
        assert_eq!(state.draft.min, "not a date");
        assert_eq!(state.draft.default_value, "2024-02-30");
    }

    #[test]
    fn example_updates_with_the_pattern_and_reports_invalid_input() {
        let mut state = State::new(DateSettingsDraft {
            format: DateFormat::Custom,
            custom_pattern: String::new(),
            ..DateSettingsDraft::default()
        });
        assert_eq!(state.example().unwrap(), ("d/mm/yyyy", "9/02/2004".into()));
        state.update(Event::Pattern("yyyy-mm-dd".into()));
        assert_eq!(
            state.example().unwrap(),
            ("yyyy-mm-dd", "2004-02-09".into())
        );
        state.update(Event::Pattern("dd//mm".into()));
        assert!(state.example().is_err());
    }

    #[test]
    fn bounds_and_default_are_staged_and_validated() {
        let mut state = State::new(DateSettingsDraft::default());
        state.update(Event::Minimum("2024-02-29".into()));
        state.update(Event::Maximum("2024-03-01".into()));
        state.update(Event::Default("2024-03-02".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.error.as_ref().unwrap().contains("Default"));
        assert_eq!(state.draft.default_value, "2024-03-02");
        state.update(Event::Default("2024-03-01".into()));
        let Outcome::Save(settings) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid inclusive dates should save: {:?}", state.error);
        };
        assert_eq!(settings.min.as_deref(), Some("2024-02-29"));
        assert_eq!(settings.max.as_deref(), Some("2024-03-01"));
        assert_eq!(settings.default_value, "2024-03-01");
    }
}
