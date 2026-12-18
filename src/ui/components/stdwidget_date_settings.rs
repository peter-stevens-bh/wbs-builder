//! Adapts the Date presentation draft to a child settings dialog.

use crate::model::{DateFormat, DatePresentation, DateSettings, DateSettingsDraft};
use crate::ui::style::{INK, attribute_input_style, control_style, panel_style};
use iced::widget::{Space, button, column, container, pick_list, row, text, text_input};
use iced::{Element, Fill, color};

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

    fn example(&self) -> Result<String, String> {
        let presentation = DatePresentation::Custom(self.draft.custom_pattern.clone());
        presentation.validate()?;
        crate::ui::date_locale::display(&presentation, "2004-02-09")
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
                    text_input("d/mm/yyyy", &self.draft.custom_pattern)
                        .id("date-settings-pattern")
                        .on_input(Event::Pattern)
                        .on_submit(Event::Save)
                        .padding(8)
                        .style(attribute_input_style)
                        .width(Fill),
                ].spacing(12).align_y(iced::Alignment::Center),
            ).push(
                text(match self.example() {
                    Ok(example) => format!("Example (2004-02-09): {example}"),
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
            custom_pattern: "d/mm/yyyy".into(),
        });
        assert_eq!(state.example().unwrap(), "9/02/2004");
        state.update(Event::Pattern("yyyy-mm-dd".into()));
        assert_eq!(state.example().unwrap(), "2004-02-09");
        state.update(Event::Pattern("dd//mm".into()));
        assert!(state.example().is_err());
    }
}
