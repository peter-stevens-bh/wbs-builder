//! Renders WBS table rows and attribute cells.

use super::drag_grip::{DRAG_GRIP_WIDTH, hierarchy_grip};
use super::model::{DragRowState, TableEditor, TableRow, hierarchy_indentation};
use super::{DragPresentation, Event, TableModel};
use crate::model::{AttributeId, AttributeType, HierarchyCode, WorkPackageData, WorkPackageId};
use crate::ui::ATTRIBUTE_EDITOR_INPUT_ID;
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, selectable_input, stdwidget_table,
};
use crate::ui::components::{stdwidget_choice, stdwidget_emoticon_picker, stdwidget_hyperlink};
use crate::ui::style::{Style, TextStyleExt, attribute_input_style};
use iced::widget::{Space, checkbox, column, container, mouse_area, row, text, text_input};
use iced::{Element, Fill, Theme};

pub(crate) struct WbsTableView<'a> {
    model: TableModel<'a>,
}

impl<'a> WbsTableView<'a> {
    /// Creates a WBS table view from its derived model.
    pub(crate) fn new(model: TableModel<'a>) -> Self {
        Self { model }
    }

    /// Builds the WBS table and emits table events.
    pub(crate) fn view(self) -> Element<'static, Event> {
        table(self.model)
    }
}

pub(super) fn table(model: TableModel<'_>) -> Element<'static, Event> {
    let hierarchy_selection = model.selected.cloned();
    let drag = model.drag;
    let hierarchy = &model.columns[0];
    let mut columns = vec![TableColumn::new(
        column_header(&hierarchy.name, hierarchy.width),
        hierarchy.width,
        move |row: TableRow| {
            hierarchy_code_cell(
                &row.package,
                row.depth,
                hierarchy_selection.as_ref(),
                row.movable,
                row.drag,
                drag,
            )
        },
    )];
    for column in model.columns.iter().skip(1) {
        let name = column.name.clone();
        let id = column.attribute_id.expect("attribute columns have an ID");
        let kind = column
            .kind
            .as_ref()
            .expect("attribute columns have a type")
            .clone();
        let editor = model.editor.clone();
        let selected = model.selected.cloned();
        columns.push(TableColumn::new(
            column_header(&name, column.width),
            column.width,
            move |row: TableRow| {
                attribute_cell(
                    &row.package,
                    &name,
                    id,
                    &kind,
                    editor.as_ref(),
                    selected.as_ref(),
                    row.drag,
                )
            },
        ));
    }
    let width_indices: Vec<_> = model
        .columns
        .iter()
        .map(|column| column.width_index)
        .collect();
    stdwidget_table(
        columns,
        model.rows,
        TableOptions::new(
            drag.is_none()
                && model
                    .editor
                    .is_none_or(|editor| matches!(editor, TableEditor::Inline { .. })),
            move |index| Event::StartColumnResize(width_indices[index]),
        ),
    )
}

fn hierarchy_code_cell(
    package: &WorkPackageData,
    depth: usize,
    selected: Option<&HierarchyCode>,
    movable: bool,
    drag: DragRowState,
    active_drag: Option<DragPresentation>,
) -> Element<'static, Event> {
    let selected = selected == Some(&package.hierarchy_code);
    let mut content = row![]
        .align_y(iced::Center)
        .spacing(8)
        .push(Space::new().width(hierarchy_indentation(depth)));
    content = content.push(hierarchy_connector(depth));
    if movable {
        content = content.push(hierarchy_grip(package.id(), active_drag.is_some()));
    } else {
        content = content.push(Space::new().width(DRAG_GRIP_WIDTH));
    }
    content = content.push(
        text(package.hierarchy_code.to_string())
            .size(14)
            .color_accent(),
    );
    if let Some(feedback) = drag.feedback() {
        content = content.push(text(feedback).size(12).color_muted());
    }
    let cell = container(content)
        .width(Fill)
        .clip(true)
        .padding([8, 12])
        .style(move |_| row_style(selected, drag));
    let package_id = package.id();
    let mut target = mouse_area(cell)
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: None,
            focus_after: true,
        })
        .on_right_press(Event::OpenRowMenu(package_id));
    if let Some(active) = active_drag {
        let id = package.id();
        target = target
            .on_enter(Event::MoveTargetEntered {
                session: active.session,
                target: id,
            })
            .on_exit(Event::MoveTargetExited {
                session: active.session,
                target: id,
            })
            .on_release(Event::CommitMove {
                session: active.session,
            });
    }
    target.into()
}

pub(crate) fn attribute_cell_scope_id(package_id: WorkPackageId, id: AttributeId) -> String {
    format!("attribute-cell-{package_id}-{id}")
}

pub(crate) fn hyperlink_control_id(package_id: WorkPackageId, id: AttributeId) -> String {
    format!("hyperlink-cell-{package_id}-{id}")
}

pub(super) fn hyperlink_control<Renderer: iced::advanced::text::Renderer + 'static>(
    content: Element<'static, Event, Theme, Renderer>,
    package_id: WorkPackageId,
    attribute_id: AttributeId,
) -> Element<'static, Event, Theme, Renderer> {
    let edit = Event::EditAttribute {
        package_id,
        attribute_id,
    };
    crate::ui::components::stdwidget_dialog::focusable_control_with_id(
        mouse_area(content)
            .on_press(edit.clone())
            .on_right_press(Event::OpenRowMenu(package_id))
            .into(),
        edit,
        Some(hyperlink_control_id(package_id, attribute_id).into()),
    )
}

fn attribute_cell(
    package: &WorkPackageData,
    name: &str,
    id: AttributeId,
    kind: &AttributeType,
    editor: Option<&TableEditor>,
    selected: Option<&HierarchyCode>,
    drag: DragRowState,
) -> Element<'static, Event> {
    if let AttributeType::Emoticon { options } = kind {
        let package_id = package.id();
        let selected = selected == Some(&package.hierarchy_code);
        let input = stdwidget_emoticon_picker::grid(options, &package.attributes()[&id]).map(
            move |event| match event {
                stdwidget_emoticon_picker::Event::Opened => Event::SelectRow {
                    package_id,
                    clicked_attribute_id: Some(id),
                    focus_after: false,
                },
                stdwidget_emoticon_picker::Event::Selected(value) => Event::ChooseAttribute {
                    package_id,
                    attribute_id: id,
                    value,
                },
            },
        );
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package_id))
        .into();
    }
    if matches!(kind, AttributeType::Date { .. } | AttributeType::Hyperlink) {
        let selected = selected == Some(&package.hierarchy_code);
        let value = crate::ui::number_locale::display(kind, &package.attributes()[&id])
            .unwrap_or_else(|error| format!("{kind} display error: {error}"));
        if matches!(kind, AttributeType::Hyperlink) {
            let package_id = package.id();
            let description = container(text(value).size(14)).padding([8, 12]).width(Fill);
            let content = row![
                hyperlink_control(description.into(), package_id, id),
                stdwidget_hyperlink::open_button(
                    Event::OpenHyperlink {
                        package_id,
                        attribute_id: id,
                    },
                    package_id,
                    id
                ),
            ]
            .align_y(iced::Alignment::Center);
            return mouse_area(
                container(content)
                    .id(attribute_cell_scope_id(package_id, id))
                    .width(Fill)
                    .style(move |_| row_style(selected, drag)),
            )
            .on_right_press(Event::OpenRowMenu(package_id))
            .into();
        }
        let cell = container(text(value).size(14))
            .id(attribute_cell_scope_id(package.id(), id))
            .padding([8, 12])
            .width(Fill)
            .style(move |_| row_style(selected, drag));
        let area = mouse_area(cell)
            .on_press(Event::SelectRow {
                package_id: package.id(),
                clicked_attribute_id: Some(id),
                focus_after: true,
            })
            .on_right_press(Event::OpenRowMenu(package.id()));
        return area.into();
    }
    if let AttributeType::Choice { choices } = kind {
        let code = package.hierarchy_code.clone();
        let package_id = package.id();
        let selected = selected == Some(&code);
        let input = stdwidget_choice::ChoiceView::new(choices, &package.attributes()[&id])
            .view_with_open()
            .map(move |event| match event {
                stdwidget_choice::Event::Opened => Event::SelectRow {
                    package_id,
                    clicked_attribute_id: Some(id),
                    focus_after: false,
                },
                stdwidget_choice::Event::Selected(value) => Event::ChooseAttribute {
                    package_id,
                    attribute_id: id,
                    value,
                },
            });
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into();
    }
    if *kind == AttributeType::YesNo {
        let code = package.hierarchy_code.clone();
        let package_id = package.id();
        let selected = selected == Some(&code);
        let input = checkbox(package.attributes()[&id] == "Yes").on_toggle(move |value| {
            Event::ToggleAttribute {
                package_id,
                attribute_id: id,
                value,
            }
        });
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into();
    }
    let active = editor.is_some_and(|editor| {
        matches!(
            editor,
            TableEditor::Inline { code, name: edited, .. }
                if code == &package.hierarchy_code && edited == name
        )
    });
    let value = match editor {
        Some(TableEditor::Inline { value, .. }) if active => value.clone(),
        _ => match crate::ui::number_locale::display(kind, &package.attributes()[&id]) {
            Ok(value) => value,
            Err(error) => format!("Number display error: {error}"),
        },
    };
    let package_id = package.id();
    let mut input = text_input("", &value)
        .on_input(move |value| Event::CellInput {
            package_id,
            attribute_id: id,
            value,
        })
        .on_submit(Event::SaveAttribute)
        .padding([7, 12])
        .size(14)
        .style(move |theme, status| table_input_style(theme, status, active))
        .width(Fill);
    if active {
        input = input.id(ATTRIBUTE_EDITOR_INPUT_ID);
    }
    let input = selectable_input(
        input.into(),
        editor.is_none_or(|editor| matches!(editor, TableEditor::Inline { .. })),
        Event::EditAttribute {
            package_id,
            attribute_id: id,
        },
    );
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(input)
        .id(attribute_cell_scope_id(package_id, id))
        .width(Fill)
        .style(move |_| row_style(selected, drag));
    mouse_area(cell)
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into()
}

fn row_style(selected: bool, drag: DragRowState) -> container::Style {
    let mut style = container::Style::default();
    match drag {
        DragRowState::None if selected => {
            style.background = Some(Style::ACCENT_HOVER.into());
        }
        DragRowState::Source => {
            style.background = Some(Style::ACCENT_HOVER.into());
            style.border = iced::Border {
                color: Style::ACCENT_FOCUS,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::SourceInvalidTarget => {
            style.background = Some(Style::PANEL.into());
            style.border = iced::Border {
                color: Style::ERROR,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::ValidTarget => {
            style.background = Some(Style::ACCENT_HOVER.into());
            style.border = iced::Border {
                color: Style::ACCENT_FOCUS,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::InvalidTarget => {
            style.background = Some(Style::PANEL.into());
            style.border = iced::Border {
                color: Style::ERROR,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::None => {}
    }
    style
}

fn table_input_style(theme: &Theme, status: text_input::Status, active: bool) -> text_input::Style {
    let mut style = attribute_input_style(theme, status);
    if !active {
        style.background = iced::Color::TRANSPARENT.into();
        style.border.width = 0.0;
        style.value = Style::INK;
    }
    style
}

pub(super) fn hierarchy_connector(depth: usize) -> iced::widget::Row<'static, Event> {
    let line = |width, height| {
        container(Space::new().width(width).height(height))
            .style(|_| container::Style::default().background(Style::ACCENT))
    };
    let mut connector = row![].height(17);
    for _ in 0..depth.saturating_sub(1) {
        connector = connector.push(container(line(1, 17)).center_x(16));
    }
    if depth > 0 {
        connector = connector.push(column![line(1, 8), line(12, 1), Space::new().height(8)]);
    }
    connector
}
