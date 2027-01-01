//! Builds the Choice settings dialog and its help content.

use super::{Event, Field, State};
use crate::ui::components::help_tooltip::{DialogHelp, HelpContent};
use crate::ui::components::stdwidget_choice;
use crate::ui::components::stdwidget_dialog::{self, DialogAction};
use crate::ui::style::{DialogStyleExt, Style};
use iced::Element;
use iced::widget::{column, row, text};

pub(crate) const CHOICES_INPUT_ID: &str = "choice-settings-choices";

impl State {
    /// Builds the single-choice settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let choices: Vec<String> = self
            .draft
            .choices
            .split(',')
            .map(str::trim)
            .filter(|choice| !choice.is_empty())
            .map(str::to_owned)
            .collect();
        let default_value = self
            .draft
            .validated()
            .map(|settings| settings.default_value)
            .unwrap_or_else(|_| self.draft.default_value.clone());
        let default_missing = !default_value.is_empty() && !choices.contains(&default_value);
        let default_error = if default_missing {
            Some(format!(
                "Previous default '{}' is not a choice; select a value or (empty).",
                self.draft.default_value
            ))
        } else {
            self.field_errors[Field::Default.index()].clone()
        };
        let choice = stdwidget_choice::ChoiceView::new(&choices, &default_value)
            .view_valid_options_focusable(default_error.is_some())
            .map(|event| match event {
                stdwidget_choice::Event::Opened => Event::Opened,
                stdwidget_choice::Event::Selected(value) => Event::Default(value),
            });
        let mut default_field = column![stdwidget_dialog::observe_blur(
            choice,
            Event::Blur(Field::Default)
        )]
        .spacing_field();
        if let Some(error) = default_error {
            default_field = default_field.push(text(error).dialog_error());
        }
        let content = column![]
            .push(stdwidget_dialog::text_field(
                "Choices",
                "",
                &self.draft.choices,
                CHOICES_INPUT_ID,
                Event::Choices,
                Event::Blur(Field::Choices),
                self.field_errors[Field::Choices.index()].as_deref(),
            ))
            .push(
                row![text("Default").dialog_label(), default_field,]
                    .spacing_field()
                    .align_y(iced::Alignment::Center),
            )
            .spacing_field();
        let content = content.dialog_error_message(self.error.as_deref());
        stdwidget_dialog::panel_with_help(
            Self::SCOPE,
            Style::DIALOG_SETTINGS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            "Choice settings",
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
            Self::help_content()
                .map(|content| DialogHelp::new(content, self.help.is_open(), Event::Help)),
        )
    }

    pub(super) fn help_content() -> Option<HelpContent> {
        Some(HelpContent::new(
            "Help: Choice Settings",
            [
                "Enter distinct choices separated by commas.",
                "The default must match a choice, or be empty.",
                "Choose a default from the list; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        ))
    }
}
