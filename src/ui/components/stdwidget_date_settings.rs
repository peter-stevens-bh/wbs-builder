//! Adapts the Date presentation draft to a child settings dialog.

use crate::model::{DateFormat, DatePresentation, DateSettings, DateSettingsDraft};
use crate::ui::style::{INK, attribute_input_style, control_style, panel_style};
use iced::widget::{Space, button, column, container, pick_list, row, text, text_input};
use iced::{Element, Fill, color};

const EXAMPLE_PATTERN: &str = "d/mm/yyyy";
const EXAMPLE_DATE: &str = "2004-02-09";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Format(DateFormat),
    Pattern(String),
    FocusPattern,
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
    Save(DateSettings),
    Cancel,
}

impl State {
    pub(crate) fn new(draft: DateSettingsDraft) -> Self {
        Self { draft, error: None }
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Format(format) => {
                self.draft.format = format;
                self.error = None;
                if format == DateFormat::Custom {
                    return Outcome::FocusPattern;
                }
            }
            Event::Pattern(pattern) => {
                self.draft.custom_pattern = pattern;
                self.error = None;
            }
            Event::FocusPattern => {
                if self.draft.format == DateFormat::Custom {
                    return Outcome::FocusPattern;
                }
            }
            Event::Save => match self.draft.validated() {
                Ok(settings) => return Outcome::Save(settings),
                Err(error) => self.error = Some(error),
            },
            Event::Cancel => return Outcome::Cancel,
        }
        Outcome::None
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
        let mut content = column![
            text("Date settings").size(22).color(INK),
            text("Dates use the Gregorian calendar. Short, medium and long follow your locale.")
                .size(13)
                .color(INK),
            text("Ctrl+Enter applies; Escape cancels.")
                .size(13)
                .color(INK),
            row![
                text("Format").width(100).size(14).color(INK),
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
            .spacing(12)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(12);
        if self.draft.format == DateFormat::Custom {
            content = content.push(
                row![
                    text("Pattern").width(100).size(14).color(INK),
                    text_input(EXAMPLE_PATTERN, &self.draft.custom_pattern)
                        .id("date-settings-pattern")
                        .on_input(Event::Pattern)
                        .on_submit(Event::Save)
                        .padding(8)
                        .style(attribute_input_style)
                        .width(Fill),
                ].spacing(12).align_y(iced::Alignment::Center),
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
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }
        content = content.push(
            row![
                Space::new().width(Fill),
                button(text("Cancel"))
                    .padding([10, 16])
                    .style(|_, status| control_style(status, false, false))
                    .on_press(Event::Cancel),
                button(text("Apply"))
                    .padding([10, 16])
                    .style(|_, status| control_style(status, false, true))
                    .on_press(Event::Save),
            ]
            .spacing(8),
        );
        container(content)
            .padding(24)
            .width(480)
            .style(panel_style)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_updates_with_the_pattern_and_reports_invalid_input() {
        let mut state = State::new(DateSettingsDraft {
            format: DateFormat::Custom,
            custom_pattern: String::new(),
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
}
