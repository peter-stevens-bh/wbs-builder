//! Composes dialog fields, panels, and help overlays.

use super::{DialogHelp, HelpEvent, action, help_trigger_id, observe_blur};
use crate::ui::components::dismissible_popover::DismissiblePopover;
use crate::ui::components::help_tooltip;
use crate::ui::style::{DialogStyleExt, Style, attribute_input_style, panel_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{Space, column, container, row, scrollable, stack, text, text_input};
use iced::{Element, Fill, Length, Theme};

pub(crate) fn text_field<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    label: &'static str,
    placeholder: &'static str,
    value: &str,
    id: &'static str,
    on_input: fn(String) -> Message,
    on_blur: Message,
    error: Option<&str>,
) -> Element<'static, Message, Theme, Renderer> {
    let invalid = error.is_some();
    let input = text_input(placeholder, value)
        .id(id)
        .on_input(on_input)
        .padding_dialog_input()
        .style(move |theme, status| {
            let mut style = attribute_input_style(theme, status);
            if invalid {
                style.border.color = Style::ERROR;
            }
            style
        })
        .width(Fill);
    let mut field = column![observe_blur(input, on_blur)].spacing_field();
    if let Some(error) = error {
        field = field.push(text(error.to_owned()).dialog_error());
    }
    row![text(label).dialog_label(), field,]
        .spacing_field()
        .align_y(iced::Alignment::Center)
        .into()
}

pub(crate) fn panel<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    scope: &'static str,
    width: f32,
    max_height: f32,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    actions: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    let reading = scrollable(content).width(Fill).height(Length::Shrink);
    reading_panel(scope, width, max_height, reading, actions)
}

pub(crate) fn panel_with_help<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    scope: &'static str,
    width: f32,
    max_height: f32,
    title: &'static str,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    actions: impl Into<Element<'a, Message, Theme, Renderer>>,
    help: Option<DialogHelp<'a, Message>>,
) -> Element<'a, Message, Theme, Renderer> {
    let Some(help) = help else {
        return panel(scope, width, max_height, content, actions);
    };

    let observer = DismissiblePopover::new(help.open, true);
    let header = help_tooltip::header(title, &help, help_trigger_id(scope));
    let reading = scrollable(content).width(Fill).height(Length::Shrink);
    let reserved = f32::from(Style::DIALOG_PADDING) * 2.0
        + Style::DIALOG_SECTION_SPACING
        + Style::DIALOG_ACTION_RESERVED_HEIGHT
        + 38.0;
    let base: Element<'a, Message, Theme, Renderer> = container(
        column![
            header,
            container(reading).max_height((max_height - reserved).max(0.0)),
            actions.into()
        ]
        .spacing_section(),
    )
    .id(scope)
    .padding_dialog()
    .width(width)
    .max_height(max_height)
    .height(Length::Shrink)
    .style(panel_style)
    .into();

    let popover = if help.open {
        help_tooltip::popover(&help.content, &observer)
    } else {
        Space::new().into()
    };
    observer.observe(stack![base, popover].into(), move || {
        (help.on_event)(HelpEvent::Dismiss)
    })
}

pub(crate) fn reading_panel<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    scope: &'static str,
    width: f32,
    max_height: f32,
    reading: impl Into<Element<'a, Message, Theme, Renderer>>,
    actions: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    container(
        column![
            container(reading.into()).max_height(
                (max_height
                    - f32::from(Style::DIALOG_PADDING) * 2.0
                    - Style::DIALOG_SECTION_SPACING
                    - Style::DIALOG_ACTION_RESERVED_HEIGHT)
                    .max(0.0)
            ),
            actions.into()
        ]
        .spacing_section(),
    )
    .id(scope)
    .padding_dialog()
    .width(width)
    .max_height(max_height)
    .height(Length::Shrink)
    .style(panel_style)
    .into()
}

pub(crate) fn save_cancel<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    save: Message,
    cancel: Message,
) -> Element<'static, Message, Theme, Renderer> {
    row![
        Space::new().width(Fill),
        action("Save", save, true),
        action("Cancel", cancel, false),
    ]
    .spacing_action()
    .into()
}
