use iced::{
    widget::{
        button, center, column, container,
        mouse_area, opaque, row, scrollable,
        stack, text,
    },
    Alignment, Color, Element, Fill, Length,
};

use super::HelpSpec;

/// Shared modal renderer.
///
/// It is independent of application-specific messages.
pub struct HelpDialog;

impl HelpDialog {
    pub fn view<'a, Message>(
        background: Element<'a, Message>,
        spec: &'a HelpSpec,
        on_close: Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let header = row![
            text(&spec.title).size(24),
            iced::widget::horizontal_space(),
            button("X").on_press(on_close.clone()),
        ]
        .align_y(Alignment::Center);

        let body = scrollable(
            text(&spec.content).size(16)
        )
        .height(Length::Fill);

        let footer = row![
            iced::widget::horizontal_space(),
            button("Close").on_press(on_close),
        ];

        let content = column![
            header,
            body,
            footer,
        ]
        .spacing(16)
        .padding(20);

        let dialog = container(content)
            .width(Length::Fixed(spec.width))
            .height(Length::Fixed(spec.height))
            .style(container::rounded_box);

        let overlay = mouse_area(
            opaque(
                center(dialog)
                    .width(Fill)
                    .height(Fill)
            )
        );

        stack![
            background,
            container(overlay)
                .width(Fill)
                .height(Fill)
                .style(|_| container::Style {
                    background: Some(
                        Color::from_rgba(
                            0.0, 0.0, 0.0, 0.55
                        )
                        .into()
                    ),
                    ..Default::default()
                }),
        ]
        .into()
    }
}