//! Owns editable row state and table-cell rendering for one attribute definition.

use super::{Event, definition_input_id};
use crate::model::{AttributeDefinition, AttributeType};
use crate::ui::components::stdwidget_choice;
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_table::{TableColumn, column_header, selectable_input};
use crate::ui::style::{DialogStyleExt, Style, TextStyleExt, attribute_input_style, control_style};
use iced::widget::{Space, button, checkbox, column, container, mouse_area, row, text, text_input};
use iced::{Element, Fill};

#[derive(Debug, Clone)]
/// Editable row state for one complete attribute definition.
///
/// Name validation is row-local UI state; the definition itself remains the
/// source of truth for the ID, name, visibility, kind, settings, and default.
pub(super) struct DraftRow {
    pub(super) definition: AttributeDefinition,
    pub(super) name_touched: bool,
    pub(super) name_error: Option<String>,
}

impl DraftRow {
    pub(super) fn empty_text() -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()))
    }

    pub(super) fn from_definition(definition: AttributeDefinition) -> Self {
        Self {
            definition,
            name_touched: false,
            name_error: None,
        }
    }

    pub(super) fn kind(&self) -> AttributeType {
        self.definition.kind.kind_only()
    }

    pub(super) fn validate_name(&mut self, duplicate: bool) {
        let name = self.definition.name.trim();
        self.name_error = if !self.name_touched {
            None
        } else if name.is_empty() {
            Some("Attribute name cannot be empty.".to_owned())
        } else if duplicate {
            Some(format!("Attribute name '{name}' appears more than once."))
        } else {
            None
        };
    }

    pub(super) fn mark_name_touched(&mut self) {
        self.name_touched = true;
    }
}

#[derive(Clone)]
/// A table presentation row.
///
/// Definition rows contain a snapshot for static rendering. Menu rows add the
/// inline Insert/Remove actions associated with an open row context menu.
pub(super) enum DisplayRow {
    Definition {
        index: usize,
        item: Box<DraftRow>,
        selected: bool,
    },
    Menu,
}

/// Builds the stable table column definitions and their cell adapters.
pub(super) fn column_headers() -> Vec<TableColumn<'static, DisplayRow, Event>> {
    vec![
        TableColumn::new(column_header("", 35.0), 35.0, drag_cell),
        TableColumn::new(column_header("Name", 225.0), 225.0, name_cell),
        TableColumn::new(column_header("Show", 70.0), 70.0, visible_cell),
        TableColumn::new(column_header("Type", 100.0), 100.0, type_cell),
        TableColumn::new(column_header("Settings", 100.0), 100.0, type_settings_cell),
    ]
}

/// Expands editor rows into table rows, inserting an inline menu row when open.
pub(super) fn display_rows(
    rows: &[DraftRow],
    selected: Option<usize>,
    menu: Option<usize>,
) -> Vec<DisplayRow> {
    let mut displayed = Vec::new();
    for (index, item) in rows.iter().enumerate() {
        displayed.push(DisplayRow::Definition {
            index,
            item: Box::new(item.clone()),
            selected: selected == Some(index),
        });
        if menu == Some(index) {
            displayed.push(DisplayRow::Menu);
        }
    }
    displayed
}

fn definition_button<Renderer: iced::advanced::text::Renderer + 'static>(
    label: &'static str,
    size: u32,
    padding: impl Into<iced::Padding>,
    event: Option<Event>,
) -> Element<'static, Event, iced::Theme, Renderer> {
    let content = button(text(label).size(size))
        .padding(padding)
        .style(|_, status| control_style(status, false, false))
        .on_press_maybe(event.clone())
        .into();
    match event {
        Some(event) => stdwidget_dialog::focusable_control(content, event),
        None => content,
    }
}

fn name_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => row![
            definition_button("Insert", 14, [6, 12], Some(Event::Insert)),
            definition_button("Remove", 14, [6, 12], Some(Event::Remove)),
        ]
        .spacing(6)
        .into(),
        DisplayRow::Definition { index, item, .. } => {
            let invalid = item.name_error.is_some();
            let name = text_input("Attribute name", &item.definition.name)
                .id(definition_input_id(index))
                .on_input(move |value| Event::Name(index, value))
                .padding([8, 12])
                .size(14)
                .style(move |theme, status| {
                    let mut style = attribute_input_style(theme, status);
                    if invalid {
                        style.border.color = Style::ERROR;
                    }
                    style
                })
                .width(Fill);
            let name = stdwidget_dialog::observe_blur(name, Event::NameBlur(item.definition.id));
            let name = selectable_input(name, true, Event::Select(index));
            let mut field = column![name].spacing_field();
            if let Some(error) = &item.name_error {
                field = field.push(text(error.clone()).dialog_error());
            }
            mouse_area(field)
                .on_right_press(Event::OpenMenu(index))
                .on_release(Event::Drop(index))
                .into()
        }
    }
}

fn type_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition { index, item, .. } => mouse_area(type_selector(index, item.kind()))
            .on_right_press(Event::OpenMenu(index))
            .on_release(Event::Drop(index))
            .into(),
    }
}

/// Builds the attribute type selector used by a definition row.
pub(super) fn type_selector<Renderer: iced::advanced::text::Renderer + 'static>(
    index: usize,
    kind: AttributeType,
) -> Element<'static, Event, iced::Theme, Renderer> {
    stdwidget_choice::focusable(
        AttributeType::all().to_vec(),
        Some(kind),
        move |kind| Event::Kind(index, kind),
        None,
    )
}

fn type_settings_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Definition { item, .. }
            if matches!(item.definition.kind, AttributeType::Hyperlink) =>
        {
            text("None").size(14).into()
        }
        DisplayRow::Definition { index, .. } => stdwidget_dialog::focusable_control(
            button(text("Edit...").size(14))
                .padding([8, 12])
                .width(Fill)
                .style(|_, status| control_style(status, false, false))
                .on_press(Event::OpenTypeSettings(index))
                .into(),
            Event::OpenTypeSettings(index),
        ),
        _ => Space::new().into(),
    }
}

fn visible_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition { index, item, .. } => {
            mouse_area(visibility_control(index, item.definition.visible))
                .on_release(Event::Drop(index))
                .into()
        }
    }
}

/// Builds the row visibility control.
///
/// This is exposed only to the parent editor's focused-control integration
/// tests.
pub(super) fn visibility_control<Renderer: iced::advanced::text::Renderer + 'static>(
    index: usize,
    visible: bool,
) -> Element<'static, Event, iced::Theme, Renderer> {
    stdwidget_dialog::focusable_control(
        container(checkbox(visible).on_toggle(move |value| Event::Visible(index, value)))
            .padding([8, 12])
            .into(),
        Event::Visible(index, !visible),
    )
}

fn drag_cell(row: DisplayRow) -> Element<'static, Event> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition {
            index, selected, ..
        } => mouse_area(
            container(text("::").size(16).color_ink())
                .padding([8, 10])
                .width(Fill)
                .style(move |_| {
                    if selected {
                        container::Style::default().background(Style::ACCENT_HOVER)
                    } else {
                        container::Style::default()
                    }
                }),
        )
        .on_press(Event::DragStart(index))
        .on_release(Event::Drop(index))
        .interaction(iced::mouse::Interaction::Grab)
        .into(),
    }
}
