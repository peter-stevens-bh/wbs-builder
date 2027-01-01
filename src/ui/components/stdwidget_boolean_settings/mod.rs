//! Adapts the Boolean settings draft to a child settings dialog.

mod state;
mod update;
mod view;

pub(crate) use state::{Event, Outcome, State};
pub(crate) use view::DEFAULT_INPUT_ID;

use crate::ui::components::stdwidget_dialog;
use iced::Task;

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}
