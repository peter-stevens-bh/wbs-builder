//! Builds a choice input with an option to clear its value.

use iced::widget::pick_list;
use iced::{Element, Fill};
use std::fmt;

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Selected(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum OptionValue {
    Empty,
    Value(String),
}

impl fmt::Display for OptionValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("(empty)"),
            Self::Value(value) => write!(formatter, "Value: {value}"),
        }
    }
}

pub(crate) struct ChoiceView<'a> {
    choices: &'a [String],
    value: &'a str,
}

impl<'a> ChoiceView<'a> {
    /// Creates a choice view for the available options and selected value.
    pub(crate) fn new(choices: &'a [String], value: &'a str) -> Self {
        Self { choices, value }
    }

    /// Builds the choice input, including its empty-value option.
    pub(crate) fn view(self) -> Element<'static, Event> {
        let options: Vec<_> = std::iter::once(OptionValue::Empty)
            .chain(self.choices.iter().cloned().map(OptionValue::Value))
            .collect();
        let selected = if self.value.is_empty() {
            OptionValue::Empty
        } else {
            OptionValue::Value(self.value.to_owned())
        };
        pick_list(options, Some(selected), |option| {
            Event::Selected(match option {
                OptionValue::Empty => String::new(),
                OptionValue::Value(value) => value,
            })
        })
        .width(Fill)
        .padding([8, 8])
        .into()
    }
}
