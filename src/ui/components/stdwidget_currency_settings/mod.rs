//! Adapts currency settings to a localized child dialog.

mod state;
mod update;
mod view;

pub(crate) use state::{CurrencyChoice, CurrencyFormatChoice, Draft, Event, Field, Outcome, State};
pub(crate) use view::CURRENCY_INPUT_ID;
#[allow(unused_imports, reason = "Preserve the component's selector interface")]
pub(super) use view::{currency_selector, format_selector};

use crate::ui::components::stdwidget_dialog;
use iced::Task;

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}
