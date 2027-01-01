//! Builds the reusable table and its standard column headers.

use super::{SEPARATOR_WIDTH, TableColumn, TableOptions, resize};
use crate::ui::style::{Style, TextStyleExt};
use iced::widget::{container, table, text};
use iced::{Element, Fill};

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
    resize::wrap(content.into(), widths, options)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Length;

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
