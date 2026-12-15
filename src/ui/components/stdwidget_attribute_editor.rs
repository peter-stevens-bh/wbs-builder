use crate::app::Message;
use crate::model::{AttributeDefinitions, AttributeId, AttributeType};
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, selectable_input, stdwidget_table,
};
use crate::view::{INK, attribute_input_style, control_style, panel_style};
use iced::widget::{
    Space, button, checkbox, column, container, mouse_area, pick_list, row, scrollable, text,
    text_input,
};
use iced::{Element, Fill, color};

#[derive(Debug, Clone)]
struct DraftRow {
    id: Option<AttributeId>,
    name: String,
    visible: bool,
    min_length: String,
    max_length: String,
    integer_min: String,
    integer_max: String,
    default_value: String,
    kind: DraftKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DraftKind {
    Text,
    YesNo,
    Integer,
}

impl std::fmt::Display for DraftKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Text => "Text",
            Self::YesNo => "Yes/No",
            Self::Integer => "Integer",
        })
    }
}
#[derive(Debug, Clone)]
pub(crate) struct State {
    original: AttributeDefinitions,
    rows: Vec<DraftRow>,
    selected: Option<usize>,
    menu: Option<usize>,
    confirming_removal: Option<usize>,
    drag: Option<usize>,
    pub(crate) error: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Select(usize),
    OpenMenu(usize),
    Move(bool),
    Insert,
    Remove,
    ConfirmRemove,
    CancelRemove,
    Name(usize, String),
    Visible(usize, bool),
    MinLength(usize, String),
    MaxLength(usize, String),
    DefaultValue(usize, String),
    Kind(usize, DraftKind),
    Reorder(bool),
    DragStart(usize),
    Drop(usize),
    CancelDrag,
    Save,
    Cancel,
}

pub(crate) enum Outcome {
    None,
    FocusName(usize),
    Save(AttributeDefinitions, Vec<AttributeId>),
    Cancel,
}

impl State {
    pub(crate) fn new(definitions: &AttributeDefinitions) -> Self {
        Self {
            original: definitions.clone(),
            rows: definitions
                .as_slice()
                .iter()
                .map(|definition| {
                    let (kind, min_length, max_length) = match definition.kind {
                        AttributeType::Text {
                            min_length,
                            max_length,
                        } => (
                            DraftKind::Text,
                            min_length.map(|value| value.to_string()),
                            max_length.map(|value| value.to_string()),
                        ),
                        AttributeType::YesNo => (DraftKind::YesNo, None, None),
                        AttributeType::Integer { min, max } => (
                            DraftKind::Integer,
                            min.map(|value| value.to_string()),
                            max.map(|value| value.to_string()),
                        ),
                    };
                    DraftRow {
                        id: Some(definition.id),
                        name: definition.name.clone(),
                        visible: definition.visible,
                        min_length: if kind == DraftKind::Text {
                            min_length.clone().unwrap_or_default()
                        } else {
                            String::new()
                        },
                        max_length: if kind == DraftKind::Text {
                            max_length.clone().unwrap_or_default()
                        } else {
                            String::new()
                        },
                        integer_min: if kind == DraftKind::Integer {
                            min_length.unwrap_or_default()
                        } else {
                            String::new()
                        },
                        integer_max: if kind == DraftKind::Integer {
                            max_length.unwrap_or_default()
                        } else {
                            String::new()
                        },
                        default_value: definition.default_value.clone(),
                        kind,
                    }
                })
                .collect(),
            selected: None,
            menu: None,
            confirming_removal: None,
            drag: None,
            error: None,
        }
    }

    pub(crate) fn confirming_removal(&self) -> bool {
        self.confirming_removal.is_some()
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        if let Some(index) = self.confirming_removal {
            return match event {
                Event::ConfirmRemove => {
                    self.rows.remove(index);
                    self.confirming_removal = None;
                    self.error = None;
                    self.selected = if self.rows.is_empty() {
                        None
                    } else {
                        Some(index.min(self.rows.len() - 1))
                    };
                    self.selected.map_or(Outcome::None, Outcome::FocusName)
                }
                Event::CancelRemove | Event::Cancel => {
                    self.confirming_removal = None;
                    Outcome::FocusName(index)
                }
                _ => Outcome::None,
            };
        }
        match event {
            Event::Select(index) if index < self.rows.len() => {
                self.selected = Some(index);
                self.menu = None;
            }
            Event::OpenMenu(index) if index < self.rows.len() => {
                self.selected = Some(index);
                self.menu = Some(index);
            }
            Event::Move(reverse) if !self.rows.is_empty() => {
                let index = match self.selected {
                    Some(index) if reverse => index.checked_sub(1).unwrap_or(self.rows.len() - 1),
                    Some(index) => (index + 1) % self.rows.len(),
                    None if reverse => self.rows.len() - 1,
                    None => 0,
                };
                self.selected = Some(index);
                self.menu = None;
                return Outcome::FocusName(index);
            }
            Event::Insert => {
                let index = self.selected.map_or(self.rows.len(), |index| index + 1);
                self.rows.insert(
                    index,
                    DraftRow {
                        id: None,
                        name: String::new(),
                        visible: true,
                        min_length: String::new(),
                        max_length: String::new(),
                        integer_min: String::new(),
                        integer_max: String::new(),
                        default_value: String::new(),
                        kind: DraftKind::Text,
                    },
                );
                self.selected = Some(index);
                self.menu = None;
                self.error = None;
                return Outcome::FocusName(index);
            }
            Event::Remove => {
                if let Some(index) = self.selected {
                    self.confirming_removal = Some(index);
                    self.menu = None;
                }
            }
            Event::Name(index, name) if index < self.rows.len() => {
                self.rows[index].name = name;
                self.selected = Some(index);
                self.error = None;
            }
            Event::Visible(index, visible) if index < self.rows.len() => {
                self.rows[index].visible = visible;
                self.selected = Some(index);
                self.menu = None;
                self.error = None;
            }
            Event::MinLength(index, value) if index < self.rows.len() => {
                if self.rows[index].kind == DraftKind::Integer {
                    self.rows[index].integer_min = value;
                } else {
                    self.rows[index].min_length = value;
                }
                self.selected = Some(index);
                self.error = None;
            }
            Event::MaxLength(index, value) if index < self.rows.len() => {
                if self.rows[index].kind == DraftKind::Integer {
                    self.rows[index].integer_max = value;
                } else {
                    self.rows[index].max_length = value;
                }
                self.selected = Some(index);
                self.error = None;
            }
            Event::DefaultValue(index, value) if index < self.rows.len() => {
                self.rows[index].default_value = value;
                self.selected = Some(index);
                self.error = None;
            }
            Event::Kind(index, kind) if index < self.rows.len() => {
                let row = &mut self.rows[index];
                if kind == DraftKind::YesNo && row.kind != kind && row.default_value.is_empty() {
                    row.default_value = "No".to_owned();
                }
                row.kind = kind;
                self.selected = Some(index);
                self.error = None;
            }
            Event::Reorder(up) => {
                if let Some(from) = self.selected {
                    let to = if up {
                        from.checked_sub(1)
                    } else {
                        (from + 1 < self.rows.len()).then_some(from + 1)
                    };
                    if let Some(to) = to {
                        self.rows.swap(from, to);
                        self.selected = Some(to);
                        self.menu = None;
                        return Outcome::FocusName(to);
                    }
                }
            }
            Event::DragStart(index) if index < self.rows.len() => {
                self.drag = Some(index);
                self.selected = Some(index);
                self.menu = None;
            }
            Event::Drop(to) if to < self.rows.len() => {
                if let Some(from) = self.drag.take() {
                    let item = self.rows.remove(from);
                    self.rows.insert(to, item);
                    self.selected = Some(to);
                }
            }
            Event::CancelDrag => self.drag = None,
            Event::Save => {
                let mut definitions = self.original.clone();
                let mut removed = Vec::new();
                for index in (0..definitions.as_slice().len()).rev() {
                    let id = definitions.as_slice()[index].id;
                    if !self.rows.iter().any(|row| row.id == Some(id)) {
                        removed.push(id);
                        if let Err(error) = definitions.remove(index) {
                            self.error = Some(error.to_string());
                            return Outcome::None;
                        }
                    }
                }
                let names: Vec<_> = definitions
                    .as_slice()
                    .iter()
                    .map(|definition| {
                        self.rows
                            .iter()
                            .find(|row| row.id == Some(definition.id))
                            .expect("remaining definition exists in draft")
                            .name
                            .clone()
                    })
                    .collect();
                if let Err(error) = definitions.rename_all(&names) {
                    self.error = Some(error.to_string());
                    return Outcome::None;
                }
                for (to, row) in self.rows.iter().filter(|row| row.id.is_some()).enumerate() {
                    let from = definitions
                        .as_slice()
                        .iter()
                        .position(|definition| Some(definition.id) == row.id)
                        .expect("remaining definition exists in draft");
                    if let Err(error) = definitions.move_definition(from, to) {
                        self.error = Some(error.to_string());
                        return Outcome::None;
                    }
                }
                for (index, row) in self.rows.iter().enumerate() {
                    if row.id.is_none()
                        && let Err(error) = definitions.insert_text(index, &row.name)
                    {
                        self.error = Some(error.to_string());
                        return Outcome::None;
                    }
                    if let Err(error) = definitions.set_visible(index, row.visible) {
                        self.error = Some(error.to_string());
                        return Outcome::None;
                    }
                    let result = match row.kind {
                        DraftKind::Text => {
                            let parse_length = |value: &str| {
                                if value.trim().is_empty() {
                                    Ok(None)
                                } else {
                                    value.trim().parse::<usize>().map(Some)
                                }
                            };
                            let (Ok(min), Ok(max)) =
                                (parse_length(&row.min_length), parse_length(&row.max_length))
                            else {
                                self.error = Some(format!(
                                    "'{}': lengths must be non-negative whole numbers.",
                                    row.name
                                ));
                                return Outcome::None;
                            };
                            definitions.set_text_settings(
                                index,
                                min,
                                max,
                                row.default_value.clone(),
                            )
                        }
                        DraftKind::YesNo => {
                            definitions.set_yes_no_settings(index, row.default_value.clone())
                        }
                        DraftKind::Integer => {
                            let parse_bound = |value: &str| {
                                if value.trim().is_empty() {
                                    Ok(None)
                                } else {
                                    value.trim().parse::<i64>().map(Some)
                                }
                            };
                            let (Ok(min), Ok(max)) =
                                (parse_bound(&row.integer_min), parse_bound(&row.integer_max))
                            else {
                                self.error = Some(format!(
                                    "'{}': bounds must be signed 64-bit whole numbers.",
                                    row.name
                                ));
                                return Outcome::None;
                            };
                            definitions.set_integer_settings(
                                index,
                                min,
                                max,
                                row.default_value.clone(),
                            )
                        }
                    };
                    if let Err(error) = result {
                        self.error = Some(error);
                        return Outcome::None;
                    }
                }
                return Outcome::Save(definitions, removed);
            }
            Event::Cancel => return Outcome::Cancel,
            _ => {}
        }
        Outcome::None
    }
}

pub(crate) fn panel(state: &State) -> Element<'static, Message> {
    if let Some(index) = state.confirming_removal {
        let name = &state.rows[index].name;
        return container(
            column![
                text("Remove attribute?").size(22).color(INK),
                text(format!(
                    "Remove '{name}' and its work-package values? Changes take effect only when you save."
                ))
                .size(15)
                .color(INK),
                text("Enter confirms; Escape cancels.").size(13).color(INK),
                row![
                    button(text("Cancel").size(15))
                        .padding([10, 16])
                        .style(|_, status| control_style(status, false, false))
                        .on_press(Message::Definition(Event::CancelRemove)),
                    button(text("Remove").size(15))
                        .padding([10, 16])
                        .style(|_, status| control_style(status, false, true))
                        .on_press(Message::Definition(Event::ConfirmRemove)),
                ]
                .spacing(8),
            ]
            .spacing(16),
        )
        .padding(24)
        .width(480)
        .style(panel_style)
        .into();
    }
    let mut rows = Vec::new();
    for (index, item) in state.rows.iter().enumerate() {
        rows.push(DisplayRow::Definition {
            index,
            item: item.clone(),
            selected: state.selected == Some(index),
        });
        if state.menu == Some(index) {
            rows.push(DisplayRow::Menu);
        }
    }
    let columns = vec![
        TableColumn::new(column_header("", 35.0), 35.0, drag_cell),
        TableColumn::new(column_header("Name", 225.0), 225.0, name_cell),
        TableColumn::new(column_header("Type", 100.0), 100.0, type_cell),
        TableColumn::new(column_header("Show", 70.0), 70.0, visible_cell),
        TableColumn::new(column_header("Min", 110.0), 110.0, min_length_cell),
        TableColumn::new(column_header("Max", 110.0), 110.0, max_length_cell),
        TableColumn::new(column_header("Default", 200.0), 200.0, default_cell),
    ];
    let table = stdwidget_table(
        columns,
        rows,
        TableOptions {
            enabled: false,
            on_start_resize: None,
        },
    );
    let mut content = column![
        text("Attributes").size(22).color(INK),
        text(
            "Ctrl+Up/Down selects; Ctrl+Shift+Up/Down reorders; F2 inserts; F4 removes; F9 saves."
        )
        .size(13)
        .color(INK),
        scrollable(table)
            .direction(scrollable::Direction::Both {
                vertical: scrollable::Scrollbar::default(),
                horizontal: scrollable::Scrollbar::default(),
            })
            .height(300)
            .width(Fill),
        row![
            button(text("Insert").size(15))
                .padding([10, 16])
                .style(|_, status| control_style(status, false, false))
                .on_press(Message::Definition(Event::Insert)),
            button(text("Remove").size(15))
                .padding([10, 16])
                .style(|_, status| control_style(status, false, false))
                .on_press_maybe(state.selected.map(|_| Message::Definition(Event::Remove))),
            button(text("Up").size(15))
                .padding([10, 8])
                .style(|_, status| control_style(status, false, false))
                .on_press_maybe(
                    state
                        .selected
                        .filter(|index| *index > 0)
                        .map(|_| Message::Definition(Event::Reorder(true)))
                ),
            button(text("Down").size(15))
                .padding([10, 8])
                .style(|_, status| control_style(status, false, false))
                .on_press_maybe(
                    state
                        .selected
                        .filter(|index| *index + 1 < state.rows.len())
                        .map(|_| Message::Definition(Event::Reorder(false)))
                ),
            Space::new().width(Fill),
            button(text("Cancel").size(15))
                .padding([10, 16])
                .style(|_, status| control_style(status, false, false))
                .on_press(Message::Definition(Event::Cancel)),
            button(text("Save").size(15))
                .padding([10, 16])
                .style(|_, status| control_style(status, false, true))
                .on_press(Message::Definition(Event::Save)),
        ]
        .spacing(8),
    ]
    .spacing(16);
    if let Some(error) = &state.error {
        content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
    }
    container(content)
        .padding(24)
        .width(560)
        .style(panel_style)
        .into()
}

#[derive(Clone)]
enum DisplayRow {
    Definition {
        index: usize,
        item: DraftRow,
        selected: bool,
    },
    Menu,
}

fn name_cell(row: DisplayRow) -> Element<'static, Message> {
    match row {
        DisplayRow::Menu => row![
            button(text("Insert").size(14))
                .padding([6, 12])
                .style(|_, status| control_style(status, false, false))
                .on_press(Message::Definition(Event::Insert)),
            button(text("Remove").size(14))
                .padding([6, 12])
                .style(|_, status| control_style(status, false, false))
                .on_press(Message::Definition(Event::Remove)),
        ]
        .spacing(6)
        .into(),
        DisplayRow::Definition { index, item, .. } => {
            let name = text_input("Attribute name", &item.name)
                .id(format!("definition-input-{index}"))
                .on_input(move |value| Message::Definition(Event::Name(index, value)))
                .padding([8, 12])
                .size(14)
                .style(attribute_input_style)
                .width(Fill);
            let name =
                selectable_input(name.into(), true, Message::Definition(Event::Select(index)));
            mouse_area(name)
                .on_right_press(Message::Definition(Event::OpenMenu(index)))
                .on_release(Message::Definition(Event::Drop(index)))
                .into()
        }
    }
}

fn type_cell(row: DisplayRow) -> Element<'static, Message> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition { index, item, .. } => mouse_area(
            pick_list(
                [DraftKind::Text, DraftKind::YesNo, DraftKind::Integer],
                Some(item.kind),
                move |kind| Message::Definition(Event::Kind(index, kind)),
            )
            .width(Fill)
            .padding([8, 4]),
        )
        .on_right_press(Message::Definition(Event::OpenMenu(index)))
        .on_release(Message::Definition(Event::Drop(index)))
        .into(),
    }
}

fn visible_cell(row: DisplayRow) -> Element<'static, Message> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition { index, item, .. } => mouse_area(
            container(
                checkbox(item.visible)
                    .on_toggle(move |value| Message::Definition(Event::Visible(index, value))),
            )
            .padding([8, 12]),
        )
        .on_release(Message::Definition(Event::Drop(index)))
        .into(),
    }
}

fn drag_cell(row: DisplayRow) -> Element<'static, Message> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition {
            index, selected, ..
        } => mouse_area(
            container(text("::").size(16).color(INK))
                .padding([8, 10])
                .width(Fill)
                .style(move |_| {
                    if selected {
                        container::Style::default().background(crate::view::ACCENT_HOVER)
                    } else {
                        container::Style::default()
                    }
                }),
        )
        .on_press(Message::Definition(Event::DragStart(index)))
        .on_release(Message::Definition(Event::Drop(index)))
        .interaction(iced::mouse::Interaction::Grab)
        .into(),
    }
}

fn setting_cell(
    row: DisplayRow,
    get: impl FnOnce(&DraftRow) -> &str,
    event: fn(usize, String) -> Event,
) -> Element<'static, Message> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition { index, item, .. } => mouse_area(
            text_input("", get(&item))
                .on_input(move |value| Message::Definition(event(index, value)))
                .padding([8, 12])
                .size(14)
                .style(attribute_input_style)
                .width(Fill),
        )
        .on_release(Message::Definition(Event::Drop(index)))
        .on_right_press(Message::Definition(Event::OpenMenu(index)))
        .into(),
    }
}

fn min_length_cell(row: DisplayRow) -> Element<'static, Message> {
    if matches!(&row, DisplayRow::Definition { item, .. } if item.kind == DraftKind::YesNo) {
        return Space::new().into();
    }
    setting_cell(
        row,
        |item| {
            if item.kind == DraftKind::Integer {
                &item.integer_min
            } else {
                &item.min_length
            }
        },
        Event::MinLength,
    )
}

fn max_length_cell(row: DisplayRow) -> Element<'static, Message> {
    if matches!(&row, DisplayRow::Definition { item, .. } if item.kind == DraftKind::YesNo) {
        return Space::new().into();
    }
    setting_cell(
        row,
        |item| {
            if item.kind == DraftKind::Integer {
                &item.integer_max
            } else {
                &item.max_length
            }
        },
        Event::MaxLength,
    )
}

fn default_cell(row: DisplayRow) -> Element<'static, Message> {
    setting_cell(row, |item| &item.default_value, Event::DefaultValue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_inserts_below_selection_and_rejects_invalid_names() {
        let mut original = AttributeDefinitions::default();
        let first = original.insert_text(0, "First").unwrap();
        let last = original.insert_text(1, "Last").unwrap();
        let mut draft = State::new(&original);
        draft.update(Event::Select(0));
        assert!(matches!(draft.update(Event::Insert), Outcome::FocusName(1)));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(draft.error.is_some());
        draft.update(Event::Name(1, "First".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::Name(1, "Middle".into()));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid draft should save")
        };
        assert_eq!(
            saved
                .as_slice()
                .iter()
                .map(|d| d.name.as_str())
                .collect::<Vec<_>>(),
            ["First", "Middle", "Last"]
        );
        assert_eq!(
            (saved.as_slice()[0].id, saved.as_slice()[2].id),
            (first, last)
        );
        assert_eq!(original.as_slice().len(), 2);
    }

    #[test]
    fn renames_validate_the_final_draft_and_preserve_ids() {
        let mut original = AttributeDefinitions::default();
        let first = original.insert_text(0, "First").unwrap();
        let last = original.insert_text(1, "Last").unwrap();
        let mut draft = State::new(&original);
        draft.update(Event::Name(0, " ".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(draft.error.is_some());
        draft.update(Event::Name(0, "Last".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(draft.error.is_some());
        draft.update(Event::Name(1, " First ".into()));
        draft.update(Event::Select(0));
        draft.update(Event::Insert);
        draft.update(Event::Name(1, "New".into()));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid draft should save")
        };
        assert_eq!(
            saved
                .as_slice()
                .iter()
                .map(|d| d.name.as_str())
                .collect::<Vec<_>>(),
            ["Last", "New", "First"]
        );
        assert_eq!(
            (saved.as_slice()[0].id, saved.as_slice()[2].id),
            (first, last)
        );
        assert_eq!(original.as_slice()[0].name, "First");
    }

    #[test]
    fn removals_require_confirmation_and_only_affect_the_saved_draft() {
        let mut original = AttributeDefinitions::default();
        let first = original.insert_text(0, "First").unwrap();
        let last = original.insert_text(1, "Last").unwrap();
        let mut draft = State::new(&original);
        draft.update(Event::OpenMenu(0));
        draft.update(Event::Remove);
        assert!(draft.confirming_removal());
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        assert!(matches!(
            draft.update(Event::CancelRemove),
            Outcome::FocusName(0)
        ));
        assert!(!draft.confirming_removal());
        draft.update(Event::Remove);
        draft.update(Event::ConfirmRemove);
        draft.update(Event::Insert);
        draft.update(Event::Name(1, "First".into()));
        let Outcome::Save(saved, removed) = draft.update(Event::Save) else {
            panic!("valid draft should save")
        };
        assert_eq!(removed, [first]);
        assert_eq!(saved.as_slice()[0].id, last);
        assert_eq!(saved.as_slice()[1].name, "First");
        assert_ne!(saved.as_slice()[1].id, first);
        assert_eq!(original.as_slice().len(), 2);
    }

    #[test]
    fn reordering_keeps_ids_names_and_visibility_together() {
        let mut original = AttributeDefinitions::default();
        let first = original.insert_text(0, "First").unwrap();
        let last = original.insert_text(1, "Last").unwrap();
        let mut draft = State::new(&original);
        draft.update(Event::DragStart(0));
        draft.update(Event::Drop(1));
        draft.update(Event::Visible(0, false));
        draft.update(Event::Name(0, "Renamed".into()));
        draft.update(Event::Select(0));
        draft.update(Event::Insert);
        draft.update(Event::Name(1, "New".into()));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid reordered draft should save")
        };
        assert_eq!(
            saved
                .as_slice()
                .iter()
                .map(|d| d.name.as_str())
                .collect::<Vec<_>>(),
            ["Renamed", "New", "First"]
        );
        assert_eq!(saved.as_slice()[0].id, last);
        assert!(!saved.as_slice()[0].visible);
        assert_eq!(saved.as_slice()[2].id, first);
    }

    #[test]
    fn text_settings_are_validated_in_the_draft() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Name").unwrap();
        let mut draft = State::new(&definitions);
        draft.update(Event::MinLength(0, "bad".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::MinLength(0, "3".into()));
        draft.update(Event::MaxLength(0, "2".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::MaxLength(0, "5".into()));
        draft.update(Event::DefaultValue(0, "x".into()));
        assert!(matches!(draft.update(Event::Save), Outcome::None));
        draft.update(Event::DefaultValue(0, "Good".into()));
        let Outcome::Save(saved, _) = draft.update(Event::Save) else {
            panic!("valid text settings should save")
        };
        assert_eq!(saved.as_slice()[0].default_value, "Good");
        assert_eq!(
            saved.as_slice()[0].kind,
            AttributeType::Text {
                min_length: Some(3),
                max_length: Some(5),
            }
        );
        assert_eq!(definitions.as_slice()[0].default_value, "");
    }
}
