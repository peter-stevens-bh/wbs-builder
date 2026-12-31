//! Builds the Date settings dialog and its help content.

use super::{Event, Field, State};
use crate::model::{DateFormat, DatePresentation};
use crate::ui::components::help_tooltip::{DialogHelp, HelpContent};
use crate::ui::components::stdwidget_choice;
use crate::ui::components::stdwidget_dialog::{self, DialogAction};
use crate::ui::style::{DialogStyleExt, Style};
use iced::Element;
use iced::widget::{Column, column, row, text};

const EXAMPLE_PATTERN: &str = "d/mm/yyyy";
const EXAMPLE_DATE: &str = "2004-02-09";
pub(crate) const FORMAT_INPUT_ID: &str = "date-settings-format";
pub(crate) const PATTERN_INPUT_ID: &str = "date-settings-pattern";
pub(crate) const MINIMUM_INPUT_ID: &str = "date-settings-min";
const MAXIMUM_INPUT_ID: &str = "date-settings-max";
const DEFAULT_INPUT_ID: &str = "date-settings-default";

impl State {
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let content = self
            .date_bounds_fields(self.format_fields())
            .dialog_error_message(self.error.as_deref());
        stdwidget_dialog::panel_with_help(
            Self::SCOPE,
            Style::DIALOG_STANDARD_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            "Date settings",
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
            self.help_content()
                .map(|content| DialogHelp::new(content, self.help.is_open(), Event::Help)),
        )
    }

    fn format_fields(&self) -> Column<'static, Event> {
        let format_invalid = self.field_error(Field::Format).is_some();
        let mut content = column![
            row![text("Format").dialog_label(), {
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
            },]
            .spacing_field()
            .align_y(iced::Alignment::Center),
        ]
        .spacing_field();
        if let Some(error) = self.field_error(Field::Format) {
            content = content.push(text(error.to_owned()).dialog_error());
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
        }
        content
    }

    fn date_bounds_fields(&self, content: Column<'static, Event>) -> Column<'static, Event> {
        content
            .push(
                text("Bounds are inclusive. Enter dates in local order or ISO; leave fields empty for none.")
                    .dialog_detail(),
            )
            .push(stdwidget_dialog::text_field(
                "Minimum",
                "Optional date",
                &self.draft.min,
                MINIMUM_INPUT_ID,
                Event::Minimum,
                Event::Blur(Field::Minimum),
                self.field_error(Field::Minimum),
            ))
            .push(stdwidget_dialog::text_field(
                "Maximum",
                "Optional date",
                &self.draft.max,
                MAXIMUM_INPUT_ID,
                Event::Maximum,
                Event::Blur(Field::Maximum),
                self.field_error(Field::Maximum),
            ))
            .push(stdwidget_dialog::text_field(
                "Default",
                "Optional date",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Event::Blur(Field::Default),
                self.field_error(Field::Default),
            ))
    }

    pub(super) fn help_content(&self) -> Option<HelpContent> {
        let mut lines = vec![
            "Dates use the Gregorian calendar. Short, medium and long follow your locale."
                .to_owned(),
            "Ctrl+Enter applies; Escape cancels.".to_owned(),
            "Save stages these settings; save Attributes to apply them.".to_owned(),
        ];
        if self.draft.format == DateFormat::Custom {
            lines.push(match self.example() {
                Ok((pattern, example)) => format!("Example ({pattern}, {EXAMPLE_DATE}): {example}"),
                Err(error) => format!("Example unavailable: {error}"),
            });
            lines.push(
                "Use d, dd, mm, mmm, yy or yyyy, separated by - or /. Each component may appear once."
                    .to_owned(),
            );
        }
        Some(HelpContent::new("Help: Date Settings", lines))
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DateSettingsDraft;
    use crate::ui::components::help_tooltip::HelpEvent;
    use crate::ui::components::stdwidget_date_settings::Outcome;
    use iced::keyboard::{Modifiers, key::Named};

    #[test]
    fn example_updates_with_the_pattern_and_reports_invalid_input() {
        let mut state = State::new_draft(DateSettingsDraft {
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
    fn help_content_tracks_custom_pattern_and_preserves_invalid_state() {
        let mut state = State::new_draft(DateSettingsDraft {
            format: DateFormat::Custom,
            custom_pattern: "yyyy-mm-dd".into(),
            min: "not a date".into(),
            ..DateSettingsDraft::default()
        });
        let content = state.help_content().expect("Date Settings provides help");
        assert_eq!(content.accessible_name, "Help: Date Settings");
        assert_eq!(
            content.lines,
            [
                "Dates use the Gregorian calendar. Short, medium and long follow your locale.",
                "Ctrl+Enter applies; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
                "Example (yyyy-mm-dd, 2004-02-09): 2004-02-09",
                "Use d, dd, mm, mmm, yy or yyyy, separated by - or /. Each component may appear once.",
            ]
        );
        state.update(Event::Pattern("dd//mm".into()));
        let invalid_content = state.help_content().unwrap();
        assert!(invalid_content.lines[3].starts_with("Example unavailable:"));

        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        let draft = state.draft.clone();
        let error = state.error.clone();
        let field_errors = state.field_errors.clone();
        assert!(!state.help.is_open());
        assert!(matches!(
            state.key_event(&iced::keyboard::Key::Named(Named::F1), Modifiers::empty()),
            Some(Event::Help(HelpEvent::Open))
        ));
        state.update(Event::Help(HelpEvent::Open));
        assert_eq!(state.draft, draft);
        assert_eq!(state.error, error);
        assert_eq!(state.field_errors, field_errors);
        assert!(matches!(
            state.key_event(
                &iced::keyboard::Key::Named(Named::Escape),
                Modifiers::empty()
            ),
            Some(Event::Help(HelpEvent::Dismiss))
        ));
        state.update(Event::Help(HelpEvent::Dismiss));
        assert_eq!(state.draft, draft);
        assert_eq!(state.error, error);
        assert_eq!(state.field_errors, field_errors);
    }

    #[test]
    fn non_custom_date_help_omits_pattern_example() {
        let state = State::new_draft(DateSettingsDraft::default());
        let content = state.help_content().expect("Date Settings provides help");
        assert_eq!(content.lines.len(), 3);
        assert!(
            content
                .lines
                .iter()
                .all(|line| !line.starts_with("Example"))
        );
    }
}
