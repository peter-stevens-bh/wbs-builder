//! Builds the grid and package editor picker views.

use super::Event;
use super::state::{Item, items};
use crate::model::EmoticonOption;
use crate::ui::components::stdwidget_choice;
use iced::advanced::text::Renderer;
use iced::widget::pick_list;
use iced::{Element, Fill, Theme};

/// Builds the Grid picker, whose closed selected value displays only the icon.
pub(crate) fn grid<Render: Renderer + 'static>(
    options: &[EmoticonOption],
    value: &str,
) -> Element<'static, Event, Theme, Render> {
    let (items, selected) = items(options, value, true);
    pick_list(items, Some(selected), |item: Item| {
        Event::Selected(item.value())
    })
    .on_open(Event::Opened)
    .width(Fill)
    .padding([8, 8])
    .into()
}

/// Builds the keyboard-focusable picker used by the package editor.
pub(crate) fn package<Render: Renderer + 'static>(
    options: &[EmoticonOption],
    value: &str,
    invalid: bool,
) -> Element<'static, Event, Theme, Render> {
    let (items, selected) = items(options, value, false);
    stdwidget_choice::focusable_invalid(
        items,
        Some(selected),
        |item: Item| Event::Selected(item.value()),
        None,
        invalid,
    )
}
