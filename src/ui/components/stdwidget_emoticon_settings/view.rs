//! Renders the Emoticon settings dialog and pickers.

use super::{Event, Picker, SCOPE, State};
use crate::model::EMOTICON_PALETTE;
use crate::ui::components::stdwidget_dialog::{self, DialogAction};
use crate::ui::style::{DialogStyleExt, Style, attribute_input_style, control_style};
use iced::widget::{Space, button, column, row, text, text_input};
use iced::{Element, Fill, Length};

pub(crate) const FIRST_PICKER_ID: &str = "emoticon-settings-first-picker";
const NAMES: [&str; 12] = [
    "Stop", "Pause", "Check", "Worried", "Neutral", "Smile", "Up", "Right", "Down", "Red",
    "Orange", "Green",
];

impl State {
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let mut content = column![
            text("Emoticon settings").dialog_title(),
            row![
                text("Emoticon").width(Length::FillPortion(2)),
                text("Description").width(Length::FillPortion(2)),
                text("Action").width(Length::FillPortion(1))
            ]
            .spacing_field()
        ]
        .spacing_section();
        for (index, row_value) in self.rows.iter().enumerate() {
            let id = row_value.option.id;
            let label = EMOTICON_PALETTE
                .iter()
                .position(|icon| *icon == row_value.option.emoticon)
                .map(|index| format!("{} {}", EMOTICON_PALETTE[index], NAMES[index]))
                .unwrap_or_else(|| "Choose".into());
            let picker_id = if index == 0 {
                FIRST_PICKER_ID.to_owned()
            } else {
                format!("emoticon-icon-{id}")
            };
            let picker = self.picker(
                Picker::Icon(id),
                label,
                Some(picker_id.into()),
                row_value.error.is_some(),
            );
            let invalid = row_value.error.is_some();
            let input = text_input("Description", &row_value.option.description)
                .id(format!("emoticon-description-{id}"))
                .on_input(move |value| Event::Description(id, value))
                .padding(Style::DIALOG_INPUT_PADDING)
                .style(move |theme, status| {
                    let mut style = attribute_input_style(theme, status);
                    if invalid {
                        style.border.color = Style::ERROR;
                    }
                    style
                });
            let input = stdwidget_dialog::observe_blur(input, Event::Blur(id));
            let remove = stdwidget_dialog::action("Remove", Event::Remove(id), false);
            let mut field = column![
                row![
                    iced::widget::container(picker).width(Length::FillPortion(2)),
                    iced::widget::container(input).width(Length::FillPortion(2)),
                    iced::widget::container(remove).width(Length::FillPortion(1))
                ]
                .spacing_field()
            ]
            .spacing_field();
            if let Some(error) = &row_value.error {
                field = field.push(text(error.clone()).dialog_error());
            }
            if let Some(error) = &row_value.removal_error {
                field = field.push(text(error.clone()).dialog_error());
            }
            content = content.push(field);
        }
        content = content.push(stdwidget_dialog::action("+ Add option", Event::Add, false));
        let default_label = self
            .default
            .and_then(|id| self.rows.iter().find(|row| row.option.id == id))
            .map(|row| format!("{} {}", row.option.emoticon, row.option.description))
            .unwrap_or_else(|| "(empty)".into());
        content = content
            .push(text("Default for new work packages").dialog_label())
            .push(self.picker(Picker::Default, default_label, None, false))
            .push(text("Changes apply to the attribute draft.").dialog_detail());
        let content = content.dialog_error_message(self.error.as_deref());
        let actions = row![
            Space::new().width(Fill),
            stdwidget_dialog::action("Apply", Event::Dialog(DialogAction::Save), true),
            stdwidget_dialog::action("Cancel", Event::Dialog(DialogAction::Cancel), false)
        ]
        .spacing_action();
        stdwidget_dialog::panel(
            SCOPE,
            Style::DIALOG_DEFINITIONS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            content,
            actions,
        )
    }

    pub(super) fn picker<Renderer: iced::advanced::text::Renderer + 'static>(
        &self,
        picker: Picker,
        label: String,
        id: Option<iced::widget::Id>,
        invalid: bool,
    ) -> Element<'static, Event, iced::Theme, Renderer> {
        let trigger = button(text(format!("{label} \u{25be}")))
            .padding(Style::DIALOG_INPUT_PADDING)
            .width(Fill)
            .style(move |_, status| {
                let mut style = control_style(status, false, false);
                if invalid {
                    style.border.color = Style::ERROR;
                    style.border.width = Style::DIALOG_ERROR_BORDER_WIDTH;
                }
                style
            })
            .on_press(Event::Toggle(picker));
        let trigger =
            stdwidget_dialog::focusable_control_with_id(trigger.into(), Event::Toggle(picker), id);
        let trigger = match picker {
            Picker::Icon(id) => stdwidget_dialog::observe_blur(trigger, Event::Blur(id)),
            Picker::Default => trigger,
        };
        let mut content = column![trigger].spacing_field();
        if let Some((active, highlighted)) = self.picker
            && active == picker
        {
            let labels: Vec<String> =
                match picker {
                    Picker::Icon(_) => EMOTICON_PALETTE
                        .iter()
                        .zip(NAMES)
                        .map(|(icon, name)| format!("{icon} {name}"))
                        .collect(),
                    Picker::Default => std::iter::once("(empty)".to_owned())
                        .chain(self.rows.iter().map(|row| {
                            format!("{} {}", row.option.emoticon, row.option.description)
                        }))
                        .collect(),
                };
            for (index, label) in labels.into_iter().enumerate() {
                let selection = match picker {
                    Picker::Icon(id) => Event::Icon(id, EMOTICON_PALETTE[index].to_owned()),
                    Picker::Default => Event::Default(
                        index
                            .checked_sub(1)
                            .and_then(|index| self.rows.get(index))
                            .map(|row| row.option.id),
                    ),
                };
                content = content.push(
                    button(text(label))
                        .width(Fill)
                        .padding(Style::DIALOG_INPUT_PADDING)
                        .style(move |_, status| control_style(status, false, index == highlighted))
                        .on_press(selection),
                );
            }
        }
        content.into()
    }
}
