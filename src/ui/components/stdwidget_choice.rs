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
    Empty(String),
    Value(String),
}

impl OptionValue {
    fn empty(choices: &[String]) -> Self {
        let mut label = "(empty)".to_owned();
        let mut suffix = 2;
        while choices.contains(&label) {
            label = format!("(empty {suffix})");
            suffix += 1;
        }
        Self::Empty(label)
    }
}

impl fmt::Display for OptionValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty(label) | Self::Value(label) => formatter.write_str(label),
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
        let empty = OptionValue::empty(self.choices);
        let options: Vec<_> = std::iter::once(empty.clone())
            .chain(self.choices.iter().cloned().map(OptionValue::Value))
            .collect();
        let selected = if self.value.is_empty() {
            empty
        } else {
            OptionValue::Value(self.value.to_owned())
        };
        pick_list(options, Some(selected), |option| {
            Event::Selected(match option {
                OptionValue::Empty(_) => String::new(),
                OptionValue::Value(value) => value,
            })
        })
        .width(Fill)
        .padding([8, 8])
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_labels_show_only_the_value_and_keep_clear_distinct() {
        assert_eq!(OptionValue::Value("Open".into()).to_string(), "Open");
        assert_eq!(OptionValue::empty(&[]).to_string(), "(empty)");
        let choices = vec!["(empty)".into(), "(empty 2)".into()];
        assert_eq!(OptionValue::empty(&choices).to_string(), "(empty 3)");
    }
}
