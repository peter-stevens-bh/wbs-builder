//! Builds choice views and resolves their displayed selections.

use super::Event;
use super::widget::focusable_with_invalid;
use iced::widget::pick_list;
use iced::{Element, Fill};
use std::fmt;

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
        self.build(false)
    }

    pub(crate) fn view_with_open(self) -> Element<'static, Event> {
        self.build_with_open()
    }

    pub(crate) fn view_focusable_with_invalid(self, invalid: bool) -> Element<'static, Event> {
        self.build_focusable(false, invalid)
    }

    pub(crate) fn view_valid_options_focusable(self, invalid: bool) -> Element<'static, Event> {
        self.build_focusable(true, invalid)
    }

    fn build_focusable(self, require_option: bool, invalid: bool) -> Element<'static, Event> {
        let empty = OptionValue::empty(self.choices);
        let options: Vec<_> = std::iter::once(empty.clone())
            .chain(self.choices.iter().cloned().map(OptionValue::Value))
            .collect();
        let selected = selected_option(self.choices, self.value, empty, require_option);
        focusable_with_invalid(
            options,
            selected,
            |option| {
                Event::Selected(match option {
                    OptionValue::Empty(_) => String::new(),
                    OptionValue::Value(value) => value,
                })
            },
            None,
            invalid,
        )
    }

    fn build(self, require_option: bool) -> Element<'static, Event> {
        self.build_internal(require_option, false)
    }

    fn build_with_open(self) -> Element<'static, Event> {
        self.build_internal(false, true)
    }

    fn build_internal(self, require_option: bool, notify_open: bool) -> Element<'static, Event> {
        let empty = OptionValue::empty(self.choices);
        let options: Vec<_> = std::iter::once(empty.clone())
            .chain(self.choices.iter().cloned().map(OptionValue::Value))
            .collect();
        let selected = selected_option(self.choices, self.value, empty, require_option);
        let mut control = pick_list(options, selected, |option| {
            Event::Selected(match option {
                OptionValue::Empty(_) => String::new(),
                OptionValue::Value(value) => value,
            })
        })
        .placeholder("Choose a value")
        .width(Fill)
        .padding([8, 8]);
        if notify_open {
            control = control.on_open(Event::Opened);
        }
        control.into()
    }
}

fn selected_option(
    choices: &[String],
    value: &str,
    empty: OptionValue,
    require_option: bool,
) -> Option<OptionValue> {
    if value.is_empty() {
        Some(empty)
    } else if !require_option || choices.iter().any(|choice| choice == value) {
        Some(OptionValue::Value(value.to_owned()))
    } else {
        None
    }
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

    #[test]
    fn default_selection_shows_only_a_listed_or_empty_value() {
        let choices = vec!["Open".into(), "0".into()];
        let empty = OptionValue::empty(&choices);
        assert_eq!(
            selected_option(&choices, "0", empty.clone(), true),
            Some(OptionValue::Value("0".into()))
        );
        assert_eq!(selected_option(&choices, "1", empty.clone(), true), None);
        assert_eq!(
            selected_option(&choices, "", empty.clone(), true),
            Some(empty)
        );
    }
}
