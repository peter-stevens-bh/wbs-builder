use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, stdwidget_table,
};
use crate::view::{INK, control_style, panel_style};
use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Element, Fill};

pub(crate) fn panel<Message: Clone + 'static>(
    names: &[String],
    close: Message,
    close_focused: bool,
) -> Element<'static, Message> {
    let table = attribute_table(names);
    let close = button(text("Close").size(15))
        .padding([10, 24])
        .style(move |_, status| control_style(status, close_focused, true))
        .on_press(close);
    container(
        column![
            text("Attributes").size(22).color(INK),
            scrollable(table).height(300).width(Fill),
            row![Space::new().width(Fill), close],
        ]
        .spacing(16),
    )
    .padding(24)
    .width(480)
    .style(panel_style)
    .into()
}

fn attribute_table<Message: Clone + 'static>(names: &[String]) -> Element<'static, Message> {
    let columns = vec![TableColumn::new(
        column_header("Name", 400.0),
        400.0,
        |name: String| {
            container(text(name).size(14).color(INK))
                .padding([8, 12])
                .into()
        },
    )];
    stdwidget_table(
        columns,
        names.to_vec(),
        TableOptions {
            enabled: false,
            on_start_resize: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_displays_a_row_for_each_attribute_and_handles_empty_definitions() {
        for names in [vec![], vec!["Owner".into(), "Budget".into()]] {
            let table = attribute_table::<()>(&names);
            assert_eq!(
                table.as_widget().children()[0].children.len(),
                names.len() + 1
            );
        }
    }
}
