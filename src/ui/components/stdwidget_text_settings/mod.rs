//! Edits Text-specific settings for one complete attribute definition.
//!
//! The component clones the supplied definition and keeps all edits in a local
//! draft. Save returns a complete updated definition; Cancel returns no value.

mod state;
mod update;
mod view;

pub(crate) use state::{Event, Field, Outcome, State};
pub(crate) use view::MINIMUM_INPUT_ID;

use crate::ui::components::stdwidget_dialog;
use iced::Task;

/// Moves focus among Text settings fields.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}
