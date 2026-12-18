//! Adapts the number settings draft to a localized child settings dialog.

use crate::model::NumberSettingsDraft;
use crate::ui::number_locale::NumberLocale;
use crate::ui::style::{
    DIALOG_ACTION_PADDING, DIALOG_ACTION_SPACING, DIALOG_FIELD_SPACING, DIALOG_INPUT_PADDING,
    DIALOG_LABEL_WIDTH, DIALOG_PADDING, DIALOG_SETTINGS_WIDTH, INK, attribute_input_style,
    control_style, panel_style,
};
use iced::widget::{Space, button, column, container, row, text, text_input};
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
    MoveFocus(bool),
    Save,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: NumberSettingsDraft,
    locale: Result<NumberLocale, String>,
    error: Option<String>,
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
            Event::MoveFocus(reverse) => return Outcome::MoveFocus(reverse),
            Event::Save => match self.validated() {
                Ok(settings) => return Outcome::Save(settings),
                Err(error) => {
                    self.error = Some(error);
                    return Outcome::None;
                }
            },
            Event::Cancel => return Outcome::Cancel,
        }
        self.error = None;
        Outcome::None
    }

    /// Builds the number settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        fn field(
            label: &'static str,
            value: &str,
            id: &'static str,
            event: fn(String) -> Event,
        ) -> Element<'static, Event> {
            row![
                text(label).width(DIALOG_LABEL_WIDTH).size(14).color(INK),
                text_input("", value)
                    .id(id)
                    .on_input(event)
                    .on_submit(Event::Save)
                    .padding(DIALOG_INPUT_PADDING)
                    .style(attribute_input_style)
                    .width(Fill),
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
            text("Tab moves between fields; Ctrl+Enter applies; Escape cancels.")
                .size(13)
                .color(INK),
            field(
                "Precision",
                &self.draft.precision,
                PRECISION_INPUT_ID,
                Event::Precision
            ),
            field("Minimum", &self.draft.min, MINIMUM_INPUT_ID, Event::Minimum),
            field("Maximum", &self.draft.max, MAXIMUM_INPUT_ID, Event::Maximum),
            field(
                "Default",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default
            ),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }
        content = content.push(
            row![
                Space::new().width(Fill),
                button(text("Cancel"))
                    .padding(DIALOG_ACTION_PADDING)
                    .style(|_, status| control_style(status, false, false))
                    .on_press(Event::Cancel),
                button(text("Apply"))
                    .padding(DIALOG_ACTION_PADDING)
                    .style(|_, status| control_style(status, false, true))
                    .on_press(Event::Save),
            ]
            .spacing(DIALOG_ACTION_SPACING),
        );
        container(content)
            .padding(DIALOG_PADDING)
            .width(DIALOG_SETTINGS_WIDTH)
            .style(panel_style)
            .into()
    }
}

/// Moves focus among dialog fields without entering the parent dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    use iced::widget::operation::{focus, is_focused};

    is_focused(PRECISION_INPUT_ID).then(move |precision| {
        if precision {
            focus(if reverse {
                DEFAULT_INPUT_ID
            } else {
                MINIMUM_INPUT_ID
            })
        } else {
            is_focused(MINIMUM_INPUT_ID).then(move |minimum| {
                if minimum {
                    focus(if reverse {
                        PRECISION_INPUT_ID
                    } else {
                        MAXIMUM_INPUT_ID
                    })
                } else {
                    is_focused(MAXIMUM_INPUT_ID).then(move |maximum| {
                        focus(if maximum {
                            if reverse {
                                MINIMUM_INPUT_ID
                            } else {
                                DEFAULT_INPUT_ID
                            }
                        } else if reverse {
                            MAXIMUM_INPUT_ID
                        } else {
                            PRECISION_INPUT_ID
                        })
                    })
                }
            })
        }
    })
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
}
