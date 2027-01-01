//! Builds a choice input with an option to clear its value.

mod view;
mod widget;

pub(crate) use view::ChoiceView;
pub(crate) use widget::{focusable, focusable_invalid};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Opened,
    Selected(String),
}
