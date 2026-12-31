//! Adapts the number settings draft to a localized child settings dialog.

use crate::model::{AttributeDefinition, AttributeType, NumberSettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::{
    DialogAction, DialogHandler, DialogHelp, DialogOutcome, HelpContent, HelpEvent,
};
use crate::ui::number_locale::NumberLocale;
use crate::ui::style::{DialogStyleExt, Style};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::column;
use iced::{Element, Task};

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
    Help(HelpEvent),
    Dialog(DialogAction),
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
    definition: AttributeDefinition,
    draft: NumberSettingsDraft,
    locale: Result<NumberLocale, String>,
    error: Option<String>,
    touched: [bool; 4],
    field_errors: [Option<String>; 4],
    help_open: bool,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let settings = self.validated()?;
        let locale = self.locale.as_ref().map_err(Clone::clone)?;
        let min = if settings.min.is_empty() {
            None
        } else {
            Some(
                rust_decimal::Decimal::from_str_exact(&locale.parse(&settings.min)?)
                    .map_err(|error| error.to_string())?,
            )
        };
        let max = if settings.max.is_empty() {
            None
        } else {
            Some(
                rust_decimal::Decimal::from_str_exact(&locale.parse(&settings.max)?)
                    .map_err(|error| error.to_string())?,
            )
        };
        let precision = settings
            .precision
            .parse::<u32>()
            .map_err(|_| "precision must be a whole number between 0 and 9.".to_owned())?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Number {
            precision,
            min,
            max,
        };
        definition.default_value = locale.parse(&settings.default_value)?;
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    const SCOPE: &str = "number-settings-dialog";

    /// Creates a dialog around localized, independently editable settings.
    pub(crate) fn new(
        definition: AttributeDefinition,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        let AttributeType::Number {
            precision,
            min,
            max,
        } = &definition.kind
        else {
            panic!("Number editor requires a Number definition");
        };
        let format = |value: &rust_decimal::Decimal| {
            locale
                .as_ref()
                .ok()
                .and_then(|locale| locale.format(&value.to_string()).ok())
                .unwrap_or_else(|| value.to_string())
        };
        let draft = NumberSettingsDraft {
            precision: precision.to_string(),
            min: min.as_ref().map(format).unwrap_or_default(),
            max: max.as_ref().map(format).unwrap_or_default(),
            default_value: locale
                .as_ref()
                .ok()
                .and_then(|locale| locale.format(&definition.default_value).ok())
                .unwrap_or_else(|| definition.default_value.clone()),
        };
        Self::from_definition(definition, draft, locale)
    }

    fn from_definition(
        definition: AttributeDefinition,
        draft: NumberSettingsDraft,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        Self {
            definition,
            draft,
            locale,
            error: None,
            touched: [false; 4],
            field_errors: Default::default(),
            help_open: false,
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(
        draft: NumberSettingsDraft,
        locale: Result<NumberLocale, String>,
    ) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft, locale)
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

    fn help_content() -> Option<HelpContent> {
        Some(HelpContent::new(
            "Help: Number Settings",
            [
                "Precision is 0–9 decimal places. Bounds are inclusive and optional.",
                "Use regional number separators. Leave the default empty for no default.",
                "Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        ))
    }

    /// Routes keyboard actions for the active number settings dialog.
    pub(crate) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        match key.as_ref() {
            Key::Named(Named::F1) if Self::help_content().is_some() => {
                Some(Event::Help(HelpEvent::Open))
            }
            Key::Named(Named::Escape) if self.help_open => Some(Event::Help(HelpEvent::Dismiss)),
            Key::Named(Named::Escape) => Some(Event::Dialog(DialogAction::Cancel)),
            Key::Named(Named::Enter) if modifiers.control() => {
                Some(Event::Dialog(DialogAction::Save))
            }
            _ => stdwidget_dialog::navigation_direction(key, modifiers)
                .map(|reverse| Event::Dialog(DialogAction::MoveFocus(reverse))),
        }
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
            Event::Help(event) => {
                match event {
                    HelpEvent::Toggle => self.help_open = !self.help_open,
                    HelpEvent::Open => self.help_open = true,
                    HelpEvent::Dismiss => self.help_open = false,
                }
                return Outcome::None;
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    /// Builds the number settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let content = column![]
            .push(stdwidget_dialog::text_field(
                "Precision",
                "",
                &self.draft.precision,
                PRECISION_INPUT_ID,
                Event::Precision,
                Event::Blur(Field::Precision),
                self.field_errors[Field::Precision.index()].as_deref(),
            ))
            .push(stdwidget_dialog::text_field(
                "Minimum",
                "",
                &self.draft.min,
                MINIMUM_INPUT_ID,
                Event::Minimum,
                Event::Blur(Field::Minimum),
                self.field_errors[Field::Minimum.index()].as_deref(),
            ))
            .push(stdwidget_dialog::text_field(
                "Maximum",
                "",
                &self.draft.max,
                MAXIMUM_INPUT_ID,
                Event::Maximum,
                Event::Blur(Field::Maximum),
                self.field_errors[Field::Maximum.index()].as_deref(),
            ))
            .push(stdwidget_dialog::text_field(
                "Default",
                "",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Event::Blur(Field::Default),
                self.field_errors[Field::Default.index()].as_deref(),
            ))
            .spacing_field()
            .dialog_error_message(self.error.as_deref());
        stdwidget_dialog::panel_with_help(
            Self::SCOPE,
            Style::DIALOG_SETTINGS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            "Number settings",
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
            Self::help_content()
                .map(|content| DialogHelp::new(content, self.help_open, Event::Help)),
        )
    }
}

/// Moves focus among dialog fields without entering the parent dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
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
    fn help_content_is_supplied_and_initially_closed() {
        let state = State::new_draft(draft(), NumberLocale::new("de-DE"));
        let content = State::help_content().expect("Number settings provide help");
        assert_eq!(content.accessible_name, "Help: Number Settings");
        assert_eq!(
            content.lines,
            [
                "Precision is 0–9 decimal places. Bounds are inclusive and optional.",
                "Use regional number separators. Leave the default empty for no default.",
                "Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
        );
        assert!(!state.help_open);
    }

    #[test]
    fn help_events_preserve_invalid_draft_validation_and_locale_errors() {
        for locale in [
            NumberLocale::new("de-DE"),
            Err("Locale unavailable.".into()),
        ] {
            let mut state = State::new_draft(draft(), locale);
            state.update(Event::Minimum("1.5".into()));
            state.update(Event::Blur(Field::Minimum));
            assert!(matches!(
                state.update(Event::Dialog(DialogAction::Save)),
                Outcome::None
            ));
            let before = format!("{state:?}");
            for (event, open) in [
                (HelpEvent::Toggle, true),
                (HelpEvent::Toggle, false),
                (HelpEvent::Open, true),
                (HelpEvent::Open, true),
                (HelpEvent::Dismiss, false),
            ] {
                assert!(matches!(state.update(Event::Help(event)), Outcome::None));
                assert_eq!(state.help_open, open);
                let mut closed = state.clone();
                closed.help_open = false;
                assert_eq!(format!("{closed:?}"), before);
            }
        }
    }

    #[test]
    fn invalid_localized_input_keeps_the_draft_and_reports_the_error() {
        let mut state = State::new_draft(draft(), NumberLocale::new("de-DE"));
        state.update(Event::Minimum("1.5".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.error.as_deref().unwrap().starts_with("Minimum:"));
        assert_eq!(state.draft.min, "1.5");
        state.update(Event::Minimum("1,5".into()));
        state.update(Event::Default("1,505".into()));
        let Outcome::Save(definition) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid regional input should save: {:?}", state.error);
        };
        assert!(matches!(
            definition.kind,
            AttributeType::Number { min: Some(ref min), .. }
                if min == &"1.5".parse::<rust_decimal::Decimal>().unwrap()
        ));
        assert_eq!(definition.default_value, "1.51");
    }

    #[test]
    fn unavailable_locale_is_reported_without_discarding_input() {
        let mut state = State::new_draft(draft(), Err("Locale unavailable.".into()));
        state.update(Event::Default("1,5".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert_eq!(state.error.as_deref(), Some("Locale unavailable."));
        assert_eq!(state.draft.default_value, "1,5");
    }

    #[test]
    fn blur_reports_localized_errors_and_corrections_clear_them() {
        let mut state = State::new_draft(draft(), NumberLocale::new("de-DE"));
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
        let mut state = State::new_draft(draft(), NumberLocale::new("en-US"));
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
        let mut state = State::new_draft(draft(), NumberLocale::new("en-US"));
        state.update(Event::Precision("10".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.field_errors[Field::Precision.index()].is_some());

        let mut state = State::new_draft(draft(), Err("Locale unavailable.".into()));
        state.update(Event::Blur(Field::Default));
        assert_eq!(state.error.as_deref(), Some("Locale unavailable."));
    }
}
