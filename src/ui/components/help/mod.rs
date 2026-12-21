mod spec;
mod provider;
mod dialog;

pub use spec::HelpSpec;
pub use provider::HelpProvider;
pub use dialog::HelpDialog;

/// Example
/// Example implementation of a dialog that provides help information.
/// use iced::{
///     widget::{
///         button, column, container,
///         row, text, text_input,
///     },
///     Alignment, Element, Length,
/// };
///
///use crate::{
///    help::{HelpProvider, HelpSpec},
///    Message,
///};

///#[derive(Default)]
///pub struct CustomerDialog {
///    pub name: String,
///}

///impl HelpProvider for CustomerDialog {
///    fn help_spec(&self) -> HelpSpec {
///        HelpSpec::new(
///            "Customer Help",
///            "Enter the customer name.\n\n\
///             The customer name is mandatory.\n\n\
///             Press Save to accept the changes.\n\
///             Press Cancel to discard them.",
///            500.0,
///            350.0,
///        )
///    }
///}

///impl CustomerDialog {
    pub fn view(&self) -> Element<'_, Message> {
        let header = row![
            text("Customer").size(24),
            iced::widget::horizontal_space(),
            button("?")
                .on_press(Message::HelpRequested),
        ]
        .align_y(Alignment::Center);

        let name = text_input(
            "Customer name",
            &self.name,
        )
        .on_input(Message::CustomerNameChanged);

        let actions = row![
            button("Save")
                .on_press(Message::SaveDialog),

            button("Cancel")
                .on_press(Message::CloseDialog),
        ]
        .spacing(10);

        container(
            column![
                header,
                text("Enter customer details"),
                name,
                actions,
            ]
            .spacing(20)
            .padding(20)
        )
        .width(Length::Fixed(450.0))
        .style(container::rounded_box)
        .into()
    }
///}