use crate::app::Message;
use crate::model::{AttributeDefinitions, AttributeId};
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, selectable_input, stdwidget_table,
};
use crate::view::{INK, attribute_input_style, control_style, panel_style};
use iced::widget::{
    Space, button, column, container, mouse_area, row, scrollable, text, text_input,
};
use iced::{Element, Fill, color};

#[derive(Debug, Clone)]
struct DraftRow {
    id: Option<AttributeId>,
    name: String,
}
#[derive(Debug, Clone)]
pub(crate) struct State {
    original: AttributeDefinitions,
    rows: Vec<DraftRow>,
    selected: Option<usize>,
    menu: Option<usize>,
    confirming_removal: Option<usize>,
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
                .map(|definition| DraftRow {
                    id: Some(definition.id),
                    name: definition.name.clone(),
                })
                .collect(),
            selected: None,
            menu: None,
            confirming_removal: None,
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
                let names: Vec<_> = self
                    .rows
                    .iter()
                    .filter(|row| row.id.is_some())
                    .map(|row| row.name.clone())
                    .collect();
                if let Err(error) = definitions.rename_all(&names) {
                    self.error = Some(error.to_string());
                    return Outcome::None;
                }
                for (index, row) in self.rows.iter().enumerate() {
                    if row.id.is_none()
                        && let Err(error) = definitions.insert_text(index, &row.name)
                    {
                        self.error = Some(error.to_string());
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
        TableColumn::new(column_header("Name", 330.0), 330.0, name_cell),
        TableColumn::new(column_header("Type", 100.0), 100.0, type_cell),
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
        text("Ctrl+Up/Down selects; F2 inserts; F4 removes; F9 saves.")
            .size(13)
            .color(INK),
        scrollable(table).height(300).width(Fill),
        row![
            button(text("Insert").size(15))
                .padding([10, 16])
                .style(|_, status| control_style(status, false, false))
                .on_press(Message::Definition(Event::Insert)),
            button(text("Remove").size(15))
                .padding([10, 16])
                .style(|_, status| control_style(status, false, false))
                .on_press_maybe(state.selected.map(|_| Message::Definition(Event::Remove))),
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
        .width(480)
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
                .into()
        }
    }
}

fn type_cell(row: DisplayRow) -> Element<'static, Message> {
    match row {
        DisplayRow::Menu => Space::new().into(),
        DisplayRow::Definition {
            index, selected, ..
        } => {
            let content = container(text("Text").size(14).color(INK))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| {
                    if selected {
                        container::Style::default().background(crate::view::ACCENT_HOVER)
                    } else {
                        container::Style::default()
                    }
                });
            mouse_area(content)
                .on_press(Message::Definition(Event::Select(index)))
                .on_right_press(Message::Definition(Event::OpenMenu(index)))
                .into()
        }
    }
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
}
