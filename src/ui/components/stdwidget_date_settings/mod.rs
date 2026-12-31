//! Adapts the Date presentation draft to a child settings dialog.

mod parsed_date_fields;
mod state;
mod update;
mod view;

pub(crate) use state::{Event, Field, Outcome, State};
pub(crate) use view::FORMAT_INPUT_ID;
#[allow(unused_imports, reason = "Preserve the component's input ID interface")]
pub(crate) use view::{MINIMUM_INPUT_ID, PATTERN_INPUT_ID};

use crate::ui::components::stdwidget_dialog;
use iced::Task;

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}
