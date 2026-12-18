//! Adapts the Date presentation draft to a child settings dialog.

use crate::model::{DateFormat, DatePresentation, DateSettings, DateSettingsDraft};
use crate::ui::style::{
    DIALOG_ACTION_PADDING, DIALOG_ACTION_SPACING, DIALOG_FIELD_SPACING, DIALOG_INPUT_PADDING,
    DIALOG_LABEL_WIDTH, DIALOG_PADDING, DIALOG_STANDARD_WIDTH, INK, attribute_input_style,
    control_style, panel_style,
};
use iced::widget::{
    Space, button, column, container, pick_list, row, scrollable, text, text_input,
};
use iced::{Element, Fill, Task, color};

const EXAMPLE_PATTERN: &str = "d/mm/yyyy";
const EXAMPLE_DATE: &str = "2004-02-09";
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
    MoveFocus(bool),
    Save,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: DateSettingsDraft,
    error: Option<String>,
}

pub(crate) enum Outcome {
    None,
    FocusPattern,
    FocusMinimum,
    MoveFocus(bool, bool),
    Save(DateSettings),
    Cancel,
}

impl State {
    pub(crate) fn new(draft: DateSettingsDraft) -> Self {
        Self { draft, error: None }
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        if !matches!(event, Event::Save) {
            self.error = None;
        }
        match event {
            Event::Format(format) => {
                self.draft.format = format;
                self.error = None;
                if format == DateFormat::Custom {
                    return Outcome::FocusPattern;
                }
                return Outcome::FocusMinimum;
            }
            Event::Pattern(pattern) => {
                self.draft.custom_pattern = pattern;
                self.error = None;
            }
            Event::Minimum(value) => self.draft.min = value,
            Event::Maximum(value) => self.draft.max = value,
            Event::Default(value) => self.draft.default_value = value,
            Event::MoveFocus(reverse) => {
                return Outcome::MoveFocus(reverse, self.draft.format == DateFormat::Custom);
            }
            Event::Save => match self.validated() {
                Ok(settings) => return Outcome::Save(settings),
                Err(error) => self.error = Some(error),
            },
            Event::Cancel => return Outcome::Cancel,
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
        fn field(
            label: &'static str,
            id: &'static str,
            value: &str,
            event: fn(String) -> Event,
        ) -> Element<'static, Event> {
            row![
                text(label).width(DIALOG_LABEL_WIDTH).size(14).color(INK),
                text_input("Optional date", value)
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
            text("Date settings").size(22).color(INK),
            text("Dates use the Gregorian calendar. Short, medium and long follow your locale.")
                .size(13)
                .color(INK),
            text("Ctrl+Enter applies; Escape cancels.")
                .size(13)
                .color(INK),
            row![
                text("Format").width(DIALOG_LABEL_WIDTH).size(14).color(INK),
                pick_list(
                    [
                        DateFormat::Short,
                        DateFormat::Medium,
                        DateFormat::Long,
                        DateFormat::Custom
                    ],
                    Some(self.draft.format),
                    Event::Format,
                )
                .width(Fill),
            ]
            .spacing(DIALOG_FIELD_SPACING)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if self.draft.format == DateFormat::Custom {
            content = content.push(
                row![
                    text("Pattern").width(DIALOG_LABEL_WIDTH).size(14).color(INK),
                    text_input(EXAMPLE_PATTERN, &self.draft.custom_pattern)
                        .id(PATTERN_INPUT_ID)
                        .on_input(Event::Pattern)
                        .on_submit(Event::Save)
                        .padding(DIALOG_INPUT_PADDING)
                        .style(attribute_input_style)
                        .width(Fill),
                ].spacing(DIALOG_FIELD_SPACING).align_y(iced::Alignment::Center),
            ).push(
                text(match self.example() {
                    Ok((pattern, example)) => format!("Example ({pattern}, {EXAMPLE_DATE}): {example}"),
                    Err(error) => format!("Example unavailable: {error}"),
                })
                .size(13)
                .color(INK),
            ).push(
                text("Use d, dd, mm, mmm, yy or yyyy, separated by - or /. Each component may appear once.")
                    .size(13).color(INK),
            );
        }
        content = content
            .push(text("Bounds are inclusive. Enter dates in local order or ISO; leave fields empty for none.").size(13).color(INK))
            .push(field("Minimum", MINIMUM_INPUT_ID, &self.draft.min, Event::Minimum))
            .push(field("Maximum", MAXIMUM_INPUT_ID, &self.draft.max, Event::Maximum))
            .push(field("Default", DEFAULT_INPUT_ID, &self.draft.default_value, Event::Default));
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
        container(scrollable(content).height(iced::Length::Shrink))
            .padding(DIALOG_PADDING)
            .width(DIALOG_STANDARD_WIDTH)
            .style(panel_style)
            .into()
    }
}

pub(crate) fn move_focus(reverse: bool, custom: bool) -> Task<Event> {
    fn find(ids: &'static [&'static str], index: usize, reverse: bool) -> Task<Event> {
        use iced::widget::operation::{focus, is_focused};
        if index == ids.len() {
            return focus(if reverse { ids[ids.len() - 1] } else { ids[0] });
        }
        is_focused(ids[index]).then(move |focused| {
            if focused {
                let next = if reverse {
                    (index + ids.len() - 1) % ids.len()
                } else {
                    (index + 1) % ids.len()
                };
                focus(ids[next])
            } else {
                find(ids, index + 1, reverse)
            }
        })
    }
    let ids: &'static [&'static str] = if custom {
        &[
            PATTERN_INPUT_ID,
            MINIMUM_INPUT_ID,
            MAXIMUM_INPUT_ID,
            DEFAULT_INPUT_ID,
        ]
    } else {
        &[MINIMUM_INPUT_ID, MAXIMUM_INPUT_ID, DEFAULT_INPUT_ID]
    };
    find(ids, 0, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(matches!(state.update(Event::Save), Outcome::None));
        assert!(state.error.as_ref().unwrap().contains("Default"));
        assert_eq!(state.draft.default_value, "2024-03-02");
        state.update(Event::Default("2024-03-01".into()));
        let Outcome::Save(settings) = state.update(Event::Save) else {
            panic!("valid inclusive dates should save: {:?}", state.error);
        };
        assert_eq!(settings.min.as_deref(), Some("2024-02-29"));
        assert_eq!(settings.max.as_deref(), Some("2024-03-01"));
        assert_eq!(settings.default_value, "2024-03-01");
    }
}
