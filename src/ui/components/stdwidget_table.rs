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

use crate::ui::style::{Style, TextStyleExt};
use iced::advanced::Renderer as _;
use iced::advanced::Widget;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};
use iced::widget::{container, table, text};
use iced::{Border, Element, Event, Fill, Length, Point, Rectangle, Size, Theme, Vector};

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

/// Creates the standard styled header for a column of the given pixel width.
pub(crate) fn column_header<'a, Message: 'a>(name: &str, width: f32) -> Element<'a, Message> {
    container(
        container(text(name.to_owned()).size(14).color_accent())
            .padding([0, 16])
            .width(Fill),
    )
    .width(width)
    .padding([8, 0])
    .style(|_| container::Style::default().background(Style::PANEL))
    .clip(true)
    .into()
}

/// Builds a table using the supplied columns, rows, and resize options.
pub(crate) fn stdwidget_table<'a, Row, Message>(
    columns: Vec<TableColumn<'a, Row, Message>>,
    rows: Vec<Row>,
    options: TableOptions<'a, Message>,
) -> Element<'a, Message>
where
    Row: Clone + 'a,
    Message: Clone + 'a,
{
    let widths = columns
        .iter()
        .map(|column| column.width)
        .collect::<Vec<_>>();
    let table_width =
        widths.iter().sum::<f32>() + widths.len().saturating_sub(1) as f32 * SEPARATOR_WIDTH;
    let mut iced_columns = Vec::with_capacity(columns.len());
    for column in columns {
        let view = column.view;
        #[allow(clippy::redundant_closure)]
        let iced_column = table::column(column.header, move |row| view(row)).width(column.width);
        iced_columns.push(iced_column);
    }
    let content = table::table(iced_columns, rows)
        .width(table_width)
        .padding(0)
        .separator(SEPARATOR_WIDTH);
    Element::new(ResizableTable {
        content: content.into(),
        column_widths: widths,
        enabled: options.enabled,
        on_start_resize: options.on_start_resize,
        resize_state: ResizeState::default(),
    })
}

/// Wraps a cell input with selection behavior and optional focusability.
pub(crate) fn selectable_input<'a, Message: Clone + 'a>(
    content: Element<'a, Message>,
    focusable: bool,
    on_press: Message,
) -> Element<'a, Message> {
    Element::new(SelectableInput {
        content,
        focusable,
        on_press,
    })
}

struct SelectableInput<'a, Message> {
    content: Element<'a, Message>,
    focusable: bool,
    on_press: Message,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for SelectableInput<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.focusable {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) && cursor
            .position()
            .is_some_and(|point| viewport.contains(point) && layout.bounds().contains(point))
        {
            shell.publish(self.on_press.clone());
        }
        let translated = translated_mouse_move(event, cursor);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            translated.as_ref().unwrap_or(event),
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }
}

fn translated_mouse_move(event: &Event, cursor: mouse::Cursor) -> Option<Event> {
    // Scrollable translates the cursor but not CursorMoved's position.
    match (event, cursor.position()) {
        (Event::Mouse(mouse::Event::CursorMoved { .. }), Some(position)) => {
            Some(Event::Mouse(mouse::Event::CursorMoved { position }))
        }
        _ => None,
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

#[derive(Default)]
struct ResizeState {
    active_index: Option<usize>,
}

struct ResizableTable<'a, Message> {
    content: Element<'a, Message>,
    column_widths: Vec<f32>,
    enabled: bool,
    on_start_resize: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    resize_state: ResizeState,
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, iced::Renderer>
    for ResizableTable<'a, Message>
{
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Mouse(mouse::Event::CursorLeft)
        ) {
            self.resize_state.active_index = None;
        }
        if self.enabled
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            )
            && let Some(index) = cursor.position().and_then(|position| {
                separator_at(position, layout.bounds(), *viewport, &self.column_widths)
            })
        {
            self.resize_state.active_index = Some(index);
            if let Some(on_start_resize) = &self.on_start_resize {
                shell.publish(on_start_resize(index));
            }
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.enabled
            && cursor.position().is_some_and(|position| {
                separator_at(position, layout.bounds(), *viewport, &self.column_widths).is_some()
            })
        {
            return mouse::Interaction::ResizingHorizontally;
        }
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: table_border(theme),
                ..renderer::Quad::default()
            },
            iced::Color::TRANSPARENT,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_motion_uses_scrolled_content_coordinates() {
        let event = Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(410.0, 192.0),
        });
        let cursor = mouse::Cursor::Available(Point::new(630.0, 192.0));
        assert!(matches!(
            translated_mouse_move(&event, cursor),
            Some(Event::Mouse(mouse::Event::CursorMoved { position }))
                if position == Point::new(630.0, 192.0)
        ));
        assert!(translated_mouse_move(&event, mouse::Cursor::Unavailable).is_none());
    }

    #[test]
    fn separator_hit_testing_includes_nearby_pixels_and_respects_the_viewport() {
        let bounds = Rectangle {
            x: 100.0,
            y: 10.0,
            width: 242.0,
            height: 100.0,
        };
        let viewport = Rectangle {
            x: 178.0,
            y: 20.0,
            width: 122.0,
            height: 70.0,
        };
        let widths = [80.0, 80.0, 80.0];

        assert_eq!(
            separator_at(Point::new(178.0, 50.0), bounds, viewport, &widths),
            Some(0)
        );
        assert_eq!(
            separator_at(Point::new(185.0, 50.0), bounds, viewport, &widths),
            None
        );
        assert_eq!(
            separator_at(Point::new(257.0, 50.0), bounds, viewport, &widths),
            Some(1)
        );
        assert_eq!(
            separator_at(Point::new(266.0, 50.0), bounds, viewport, &widths),
            None
        );
        assert_eq!(
            separator_at(Point::new(180.0, 15.0), bounds, viewport, &widths),
            None
        );
    }

    #[test]
    fn outer_border_matches_separator_color_and_is_thicker() {
        let theme = Theme::Dark;
        let border = table_border(&theme);
        assert_eq!(
            border.color,
            theme.extended_palette().background.strong.color
        );
        assert!(border.width > SEPARATOR_WIDTH);
    }

    #[test]
    fn generic_table_accepts_empty_columns_and_rows() {
        let options = TableOptions::<()>::new(true, |_| ());
        let table = stdwidget_table(
            Vec::<TableColumn<'static, String, ()>>::new(),
            Vec::<String>::new(),
            options,
        );
        assert_eq!(table.as_widget().size().height, Length::Shrink);
    }
}
