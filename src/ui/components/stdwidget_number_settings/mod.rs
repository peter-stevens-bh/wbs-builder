//! Adapts the number settings draft to a localized child settings dialog.

mod state;
mod update;
mod view;

pub(crate) use state::{Event, Field, Outcome, State};
pub(crate) use view::PRECISION_INPUT_ID;

use crate::ui::components::stdwidget_dialog;
use iced::Task;

/// Moves focus among dialog fields without entering the parent dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}
