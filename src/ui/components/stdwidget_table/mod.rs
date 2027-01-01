//! Reusable table with shared header styling, borders, and resize hit-testing.
//!
//! Build columns from a header, width, and cell renderer, then pass them with
//! cloneable rows to [`stdwidget_table`]:
//!
//! ```ignore
//! use crate::ui::components::stdwidget_table::{
//!     column_header, stdwidget_table, TableColumn, TableOptions,
//! };
//!
//! let columns = vec![TableColumn::new(
//!     column_header("Name", width),
//!     width,
//!     |name: String| iced::widget::text(name).into(),
//! )];
//! let table = stdwidget_table(
//!     columns,
//!     names, // Vec<String>
//!     TableOptions::new(true, Message::StartColumnResize),
//! );
//! ```
//!
//! A separator press emits the zero-based column index. The caller must handle
//! subsequent pointer movement and release (including focus loss), enforce any
//! minimum width, store the widths, and rebuild the table with updated widths.
//! The caller also owns scrolling, cell editing, and row selection. Pass `false`
//! to [`TableOptions::new`] to disable resize hit-testing, for example while
//! editing a cell. See `ui::components::stdwidget_wbs_table` for the WBS adapter.

mod resize;
mod selectable;
mod view;

pub(crate) use selectable::selectable_input;
pub(crate) use view::{column_header, stdwidget_table};

use iced::{Border, Element, Point, Rectangle, Theme};

pub(crate) const SEPARATOR_WIDTH: f32 = 1.0;
pub(crate) const TABLE_BORDER_WIDTH: f32 = 2.0;
pub(crate) const RESIZE_HIT_MARGIN: f32 = 4.0;

/// A header, its pixel width, and a renderer invoked for each row.
pub(crate) struct TableColumn<'a, Row, Message> {
    header: Element<'a, Message>,
    width: f32,
    view: Box<dyn Fn(Row) -> Element<'a, Message> + 'a>,
}

impl<'a, Row, Message> TableColumn<'a, Row, Message> {
    /// Creates a column; use the same width for a [`column_header`] header.
    pub(crate) fn new(
        header: Element<'a, Message>,
        width: f32,
        view: impl Fn(Row) -> Element<'a, Message> + 'a,
    ) -> Self {
        Self {
            header,
            width,
            view: Box::new(view),
        }
    }
}

/// Controls separator interaction and the message emitted when resizing starts.
pub(crate) struct TableOptions<'a, Message> {
    pub(crate) enabled: bool,
    pub(crate) on_start_resize: Option<Box<dyn Fn(usize) -> Message + 'a>>,
}

impl<'a, Message> TableOptions<'a, Message> {
    /// Enables or disables resize hit-testing and maps a column index to a message.
    pub(crate) fn new(enabled: bool, on_start_resize: impl Fn(usize) -> Message + 'a) -> Self {
        Self {
            enabled,
            on_start_resize: Some(Box::new(on_start_resize)),
        }
    }
}

/// Returns the table border for the current theme.
pub(crate) fn table_border(theme: &Theme) -> Border {
    Border {
        color: theme.extended_palette().background.strong.color,
        width: TABLE_BORDER_WIDTH,
        ..Border::default()
    }
}

/// Finds a visible column separator near a pointer position.
pub(crate) fn separator_at(
    position: Point,
    bounds: Rectangle,
    viewport: Rectangle,
    widths: &[f32],
) -> Option<usize> {
    if !bounds.contains(position) || !viewport.contains(position) {
        return None;
    }
    let mut x = bounds.x;
    for (index, width) in widths.iter().enumerate() {
        x += width;
        let (line_start, line_width) = if index + 1 == widths.len() {
            (x - TABLE_BORDER_WIDTH, TABLE_BORDER_WIDTH)
        } else {
            (x, SEPARATOR_WIDTH)
        };
        if position.x >= line_start - RESIZE_HIT_MARGIN
            && position.x < line_start + line_width + RESIZE_HIT_MARGIN
        {
            return Some(index);
        }
        x += SEPARATOR_WIDTH;
    }
    None
}
