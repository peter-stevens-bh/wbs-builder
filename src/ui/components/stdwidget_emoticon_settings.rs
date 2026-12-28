//! Adapts the Emoticon settings draft to a child settings dialog.

use crate::model::{
    AttributeDefinition, AttributeDefinitions, AttributeId, AttributeType, EMOTICON_PALETTE,
    EmoticonOption, EmoticonOptionId, EmoticonSettings, EmoticonType, WorkBreakdownStructure,
};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogHandler, DialogOutcome};
use crate::ui::style::{DialogStyleExt, Style, attribute_input_style, control_style};
use iced::widget::{Space, button, column, row, text, text_input};
use iced::{Element, Fill, Length, Task, keyboard};
use std::collections::{HashMap, HashSet};

pub(crate) const FIRST_PICKER_ID: &str = "emoticon-settings-first-picker";
const SCOPE: &str = "emoticon-settings-dialog";
const NAMES: [&str; 12] = [
    "Stop", "Pause", "Check", "Worried", "Neutral", "Smile", "Up", "Right", "Down", "Red",
    "Orange", "Green",
];

/// A type-selector representative must not replace an existing option draft.
pub(crate) fn retains_existing_settings(
    existing: &AttributeType,
    selected: &AttributeType,
) -> bool {
    matches!(existing, AttributeType::Emoticon { .. })
        && matches!(selected, AttributeType::Emoticon { .. })
}

/// A valid initial definition draft; the option can be edited before staging.
pub(crate) fn initial_kind() -> AttributeType {
    AttributeType::Emoticon {
        options: vec![EmoticonOption {
            id: EmoticonOptionId::new(),
            emoticon: EMOTICON_PALETTE[0].to_owned(),
            description: "Stop".to_owned(),
        }],
    }
}

pub(crate) fn usage(
    definitions: &AttributeDefinitions,
    wbs: Option<&WorkBreakdownStructure>,
) -> HashMap<AttributeId, HashSet<EmoticonOptionId>> {
    let mut used = HashMap::new();
    if let Some(wbs) = wbs {
        for definition in definitions.as_slice() {
            if matches!(definition.kind, AttributeType::Emoticon { .. }) {
                for node in wbs.iter() {
                    if let Some(id) = node
                        .content
                        .attributes()
                        .get(&definition.id)
                        .and_then(|value| value.parse().ok())
                    {
                        used.entry(definition.id)
                            .or_insert_with(HashSet::new)
                            .insert(id);
                    }
                }
            }
        }
    }
    used
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Picker {
    Icon(EmoticonOptionId),
    Default,
}

#[derive(Debug, Clone)]
struct Row {
    option: EmoticonOption,
    touched: bool,
    error: Option<String>,
    removal_error: Option<String>,
}

/// Local events for the independently staged Emoticon settings draft.
#[derive(Debug, Clone)]
pub(crate) enum Event {
    Add,
    Remove(EmoticonOptionId),
    Icon(EmoticonOptionId, String),
    Description(EmoticonOptionId, String),
    Default(Option<EmoticonOptionId>),
    Blur(EmoticonOptionId),
    Toggle(Picker),
    PickerMove(bool),
    PickerConfirm,
    PickerCancel,
    PickerTab(bool),
    Dialog(DialogAction),
}

/// Owns a cloned complete definition and incomplete row drafts.
///
/// Apply returns the complete validated definition to the parent for staging;
/// Cancel returns no definition and never mutates the project.
#[derive(Debug, Clone)]
pub(crate) struct State {
    definition: AttributeDefinition,
    rows: Vec<Row>,
    default: Option<EmoticonOptionId>,
    used: HashSet<EmoticonOptionId>,
    error: Option<String>,
    picker: Option<(Picker, usize)>,
}

impl State {
    pub(crate) fn new(definition: AttributeDefinition, used: HashSet<EmoticonOptionId>) -> Self {
        let AttributeType::Emoticon { options } = &definition.kind else {
            panic!("Emoticon settings require an Emoticon definition");
        };
        Self {
            rows: options
                .iter()
                .cloned()
                .map(|option| Row {
                    option,
                    touched: false,
                    error: None,
                    removal_error: None,
                })
                .collect(),
            default: definition.default_value.parse().ok(),
            definition,
            used,
            error: None,
            picker: None,
        }
    }

    fn settings(&self) -> EmoticonSettings {
        EmoticonSettings {
            options: self.rows.iter().map(|row| row.option.clone()).collect(),
            default_option_id: self.default,
        }
    }

    fn set_default(&mut self, id: Option<EmoticonOptionId>) {
        self.default = id;
        for row in &mut self.rows {
            if Some(row.option.id) != id && !self.used.contains(&row.option.id) {
                row.removal_error = None;
            }
        }
    }

    fn refresh_errors(&mut self) {
        let valid: Vec<bool> = self
            .rows
            .iter()
            .map(|row| {
                EmoticonType::default()
                    .load_settings(EmoticonSettings {
                        options: vec![row.option.clone()],
                        default_option_id: None,
                    })
                    .is_ok()
            })
            .collect();
        let mut errors = vec![None; self.rows.len()];
        for (index, row) in self.rows.iter().enumerate() {
            if !row.touched {
                continue;
            }
            let mut domain = EmoticonType::default();
            errors[index] = domain
                .load_settings(EmoticonSettings {
                    options: vec![row.option.clone()],
                    default_option_id: None,
                })
                .err();
            if valid[index] {
                for (other, item) in self.rows.iter().enumerate() {
                    if index != other && valid[other] {
                        let mut domain = EmoticonType::default();
                        if let Err(error) = domain.load_settings(EmoticonSettings {
                            options: vec![item.option.clone(), row.option.clone()],
                            default_option_id: None,
                        }) {
                            errors[index] = Some(error);
                            break;
                        }
                    }
                }
            }
        }
        for (row, error) in self.rows.iter_mut().zip(errors) {
            row.error = error;
        }
    }

    pub(crate) fn update(&mut self, event: Event) -> DialogOutcome<AttributeDefinition> {
        match event {
            Event::Add => self.rows.push(Row {
                option: EmoticonOption {
                    id: EmoticonOptionId::new(),
                    emoticon: String::new(),
                    description: String::new(),
                },
                touched: false,
                error: None,
                removal_error: None,
            }),
            Event::Remove(id) => {
                if self.used.contains(&id) {
                    let error = "This option is used by work packages; clear those values before removing it.".to_owned();
                    if let Some(row) = self.rows.iter_mut().find(|row| row.option.id == id) {
                        row.removal_error = Some(error.clone());
                    }
                    self.error = Some(error);
                    return DialogOutcome::None;
                }
                if self.default == Some(id) {
                    let error =
                        "This option is the default; choose another default before removing it."
                            .to_owned();
                    if let Some(row) = self.rows.iter_mut().find(|row| row.option.id == id) {
                        row.removal_error = Some(error.clone());
                    }
                    self.error = Some(error);
                    return DialogOutcome::None;
                }
                self.rows.retain(|row| row.option.id != id);
                self.picker = None;
            }
            Event::Icon(id, icon) => {
                if let Some(row) = self.rows.iter_mut().find(|row| row.option.id == id) {
                    row.option.emoticon = icon;
                    row.touched = true;
                }
                self.picker = None;
            }
            Event::Description(id, value) => {
                if let Some(row) = self.rows.iter_mut().find(|row| row.option.id == id) {
                    row.option.description = value;
                }
                self.picker = None;
            }
            Event::Default(id) => {
                self.set_default(id);
                self.picker = None;
            }
            Event::Blur(id) => {
                if let Some(row) = self.rows.iter_mut().find(|row| row.option.id == id) {
                    row.touched = true;
                }
            }
            Event::Toggle(picker) => {
                if let Picker::Icon(id) = picker
                    && !self.rows.iter().any(|row| row.option.id == id)
                {
                    return DialogOutcome::None;
                }
                if self.picker.is_some_and(|(active, _)| active == picker) {
                    self.picker = None;
                } else {
                    let index = match picker {
                        Picker::Icon(id) => self
                            .rows
                            .iter()
                            .find(|row| row.option.id == id)
                            .and_then(|row| {
                                EMOTICON_PALETTE
                                    .iter()
                                    .position(|icon| *icon == row.option.emoticon)
                            })
                            .unwrap_or(0),
                        Picker::Default => self
                            .default
                            .and_then(|id| {
                                self.rows
                                    .iter()
                                    .position(|row| row.option.id == id)
                                    .map(|index| index + 1)
                            })
                            .unwrap_or(0),
                    };
                    self.picker = Some((picker, index));
                }
            }
            Event::PickerMove(reverse) => {
                if let Some((picker, index)) = &mut self.picker {
                    let len = match picker {
                        Picker::Icon(_) => EMOTICON_PALETTE.len(),
                        Picker::Default => self.rows.len() + 1,
                    };
                    *index = if reverse {
                        (*index + len - 1) % len
                    } else {
                        (*index + 1) % len
                    };
                }
            }
            Event::PickerConfirm => {
                if let Some((picker, index)) = self.picker.take() {
                    match picker {
                        Picker::Icon(id) => {
                            if let Some(row) = self.rows.iter_mut().find(|row| row.option.id == id)
                            {
                                row.option.emoticon = EMOTICON_PALETTE[index].to_owned();
                                row.touched = true;
                            }
                        }
                        Picker::Default => {
                            let id = index
                                .checked_sub(1)
                                .and_then(|index| self.rows.get(index))
                                .map(|row| row.option.id);
                            self.set_default(id);
                        }
                    }
                }
            }
            Event::PickerCancel => self.picker = None,
            Event::PickerTab(reverse) => {
                self.picker = None;
                return DialogOutcome::MoveFocus(reverse);
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        self.refresh_errors();
        DialogOutcome::None
    }

    pub(crate) fn key_event(
        &self,
        key: &keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Option<Event> {
        use keyboard::{Key, key::Named};
        if self.picker.is_some() && !modifiers.control() && !modifiers.alt() && !modifiers.logo() {
            return match key.as_ref() {
                Key::Named(Named::Escape) => Some(Event::PickerCancel),
                Key::Named(Named::ArrowUp) => Some(Event::PickerMove(true)),
                Key::Named(Named::ArrowDown) => Some(Event::PickerMove(false)),
                Key::Named(Named::Enter) => Some(Event::PickerConfirm),
                Key::Named(Named::Tab) => Some(Event::PickerTab(modifiers.shift())),
                _ => None,
            };
        }
        let action = match key.as_ref() {
            Key::Named(Named::Escape) => DialogAction::Cancel,
            Key::Named(Named::Enter) if modifiers.control() => DialogAction::Save,
            _ => DialogAction::MoveFocus(stdwidget_dialog::navigation_direction(key, modifiers)?),
        };
        Some(Event::Dialog(action))
    }

    fn picker<Renderer: iced::advanced::text::Renderer + 'static>(
        &self,
        picker: Picker,
        label: String,
        id: Option<iced::widget::Id>,
        invalid: bool,
    ) -> Element<'static, Event, iced::Theme, Renderer> {
        let trigger = button(text(format!("{label} \u{25be}")))
            .padding(Style::DIALOG_INPUT_PADDING)
            .width(Fill)
            .style(move |_, status| {
                let mut style = control_style(status, false, false);
                if invalid {
                    style.border.color = Style::ERROR;
                    style.border.width = Style::DIALOG_ERROR_BORDER_WIDTH;
                }
                style
            })
            .on_press(Event::Toggle(picker));
        let trigger =
            stdwidget_dialog::focusable_control_with_id(trigger.into(), Event::Toggle(picker), id);
        let trigger = match picker {
            Picker::Icon(id) => stdwidget_dialog::observe_blur(trigger, Event::Blur(id)),
            Picker::Default => trigger,
        };
        let mut content = column![trigger].spacing_field();
        if let Some((active, highlighted)) = self.picker
            && active == picker
        {
            let labels: Vec<String> =
                match picker {
                    Picker::Icon(_) => EMOTICON_PALETTE
                        .iter()
                        .zip(NAMES)
                        .map(|(icon, name)| format!("{icon} {name}"))
                        .collect(),
                    Picker::Default => std::iter::once("(empty)".to_owned())
                        .chain(self.rows.iter().map(|row| {
                            format!("{} {}", row.option.emoticon, row.option.description)
                        }))
                        .collect(),
                };
            for (index, label) in labels.into_iter().enumerate() {
                let selection = match picker {
                    Picker::Icon(id) => Event::Icon(id, EMOTICON_PALETTE[index].to_owned()),
                    Picker::Default => Event::Default(
                        index
                            .checked_sub(1)
                            .and_then(|index| self.rows.get(index))
                            .map(|row| row.option.id),
                    ),
                };
                content = content.push(
                    button(text(label))
                        .width(Fill)
                        .padding(Style::DIALOG_INPUT_PADDING)
                        .style(move |_, status| control_style(status, false, index == highlighted))
                        .on_press(selection),
                );
            }
        }
        content.into()
    }

    pub(crate) fn view(&self) -> Element<'static, Event> {
        let mut content = column![
            text("Emoticon settings").dialog_title(),
            row![
                text("Emoticon").width(Length::FillPortion(2)),
                text("Description").width(Length::FillPortion(2)),
                text("Action").width(Length::FillPortion(1))
            ]
            .spacing_field()
        ]
        .spacing_section();
        for (index, row_value) in self.rows.iter().enumerate() {
            let id = row_value.option.id;
            let label = EMOTICON_PALETTE
                .iter()
                .position(|icon| *icon == row_value.option.emoticon)
                .map(|index| format!("{} {}", EMOTICON_PALETTE[index], NAMES[index]))
                .unwrap_or_else(|| "Choose".into());
            let picker_id = if index == 0 {
                FIRST_PICKER_ID.to_owned()
            } else {
                format!("emoticon-icon-{id}")
            };
            let picker = self.picker(
                Picker::Icon(id),
                label,
                Some(picker_id.into()),
                row_value.error.is_some(),
            );
            let invalid = row_value.error.is_some();
            let input = text_input("Description", &row_value.option.description)
                .id(format!("emoticon-description-{id}"))
                .on_input(move |value| Event::Description(id, value))
                .padding(Style::DIALOG_INPUT_PADDING)
                .style(move |theme, status| {
                    let mut style = attribute_input_style(theme, status);
                    if invalid {
                        style.border.color = Style::ERROR;
                    }
                    style
                });
            let input = stdwidget_dialog::observe_blur(input, Event::Blur(id));
            let remove = stdwidget_dialog::action("Remove", Event::Remove(id), false);
            let mut field = column![
                row![
                    iced::widget::container(picker).width(Length::FillPortion(2)),
                    iced::widget::container(input).width(Length::FillPortion(2)),
                    iced::widget::container(remove).width(Length::FillPortion(1))
                ]
                .spacing_field()
            ]
            .spacing_field();
            if let Some(error) = &row_value.error {
                field = field.push(text(error.clone()).dialog_error());
            }
            if let Some(error) = &row_value.removal_error {
                field = field.push(text(error.clone()).dialog_error());
            }
            content = content.push(field);
        }
        content = content.push(stdwidget_dialog::action("+ Add option", Event::Add, false));
        let default_label = self
            .default
            .and_then(|id| self.rows.iter().find(|row| row.option.id == id))
            .map(|row| format!("{} {}", row.option.emoticon, row.option.description))
            .unwrap_or_else(|| "(empty)".into());
        content = content
            .push(text("Default for new work packages").dialog_label())
            .push(self.picker(Picker::Default, default_label, None, false))
            .push(text("Changes apply to the attribute draft.").dialog_detail());
        let content = content.dialog_error_message(self.error.as_deref());
        let actions = row![
            Space::new().width(Fill),
            stdwidget_dialog::action("Apply", Event::Dialog(DialogAction::Save), true),
            stdwidget_dialog::action("Cancel", Event::Dialog(DialogAction::Cancel), false)
        ]
        .spacing_action();
        stdwidget_dialog::panel(
            SCOPE,
            Style::DIALOG_DEFINITIONS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            content,
            actions,
        )
    }
}

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(SCOPE, reverse)
}

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<AttributeDefinition, String> {
        for row in &mut self.rows {
            row.touched = true;
        }
        self.refresh_errors();
        let mut domain = EmoticonType::default();
        domain.load_settings(self.settings())?;
        let settings = domain.settings();
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Emoticon {
            options: settings.options,
        };
        definition.default_value = settings
            .default_option_id
            .map(|id| id.to_string())
            .unwrap_or_default();
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AttributeDefinition, EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId};
    use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome};
    use std::collections::HashSet;

    fn definition() -> (AttributeDefinition, EmoticonOptionId) {
        let id = EmoticonOptionId::new();
        let mut definition = AttributeDefinition::text("Status".into());
        definition.kind = AttributeType::Emoticon {
            options: vec![EmoticonOption {
                id,
                emoticon: EMOTICON_PALETTE[0].into(),
                description: "Blocked".into(),
            }],
        };
        (definition, id)
    }

    #[test]
    fn apply_validates_and_preserves_identity_while_cancel_discards() {
        let (definition, id) = definition();
        let mut state = State::new(definition.clone(), HashSet::new());
        state.update(Event::Description(id, "  Ready  ".into()));
        state.update(Event::Icon(id, EMOTICON_PALETTE[2].into()));
        let DialogOutcome::Save(saved) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid draft should stage");
        };
        let AttributeType::Emoticon { options } = saved.kind else {
            panic!("expected emoticon");
        };
        assert_eq!(options[0].id, id);
        assert_eq!(options[0].description, "Ready");
        assert_eq!(options[0].emoticon, EMOTICON_PALETTE[2]);
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Cancel)),
            DialogOutcome::Cancel
        ));
        assert_ne!(saved.default_value, id.to_string());
        assert_eq!(definition.name, "Status");
    }

    #[test]
    fn new_empty_row_requires_correction_and_removal_explains_block() {
        let (mut definition, id) = definition();
        definition.default_value = id.to_string();
        let mut state = State::new(definition, HashSet::from([id]));
        state.update(Event::Remove(id));
        assert!(state.error.as_ref().is_some_and(|e| e.contains("used")));
        assert!(
            state.rows[0]
                .removal_error
                .as_ref()
                .is_some_and(|e| e.contains("used"))
        );
        assert_eq!(state.rows.len(), 1);
        state.update(Event::Add);
        assert_eq!(state.rows.len(), 2);
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            DialogOutcome::None
        ));
        assert!(state.rows[1].error.is_some());
        let new_id = state.rows[1].option.id;
        state.update(Event::Icon(new_id, EMOTICON_PALETTE[2].into()));
        state.update(Event::Description(new_id, "Ready".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            DialogOutcome::Save(_)
        ));
    }

    #[test]
    fn duplicate_descriptions_and_icons_revalidate_when_corrected() {
        let (definition, first) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Add);
        let second = state.rows[1].option.id;
        state.update(Event::Icon(second, EMOTICON_PALETTE[2].into()));
        state.update(Event::Description(second, " BLOCKED ".into()));
        state.update(Event::Blur(first));
        state.update(Event::Blur(second));
        assert!(state.rows.iter().all(|row| {
            row.error
                .as_ref()
                .is_some_and(|error| error.contains("duplicate"))
        }));
        state.update(Event::Description(second, "Ready".into()));
        assert!(state.rows.iter().all(|row| row.error.is_none()));
        state.update(Event::Icon(second, EMOTICON_PALETTE[0].into()));
        assert!(state.rows.iter().all(|row| {
            row.error
                .as_ref()
                .is_some_and(|error| error.contains("duplicate"))
        }));
        state.update(Event::Icon(second, EMOTICON_PALETTE[2].into()));
        assert!(state.rows.iter().all(|row| row.error.is_none()));
    }

    #[test]
    fn default_removal_is_blocked_until_default_is_changed() {
        let (mut definition, id) = definition();
        definition.default_value = id.to_string();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Remove(id));
        assert!(
            state
                .error
                .as_ref()
                .is_some_and(|error| error.contains("default"))
        );
        assert!(
            state.rows[0]
                .removal_error
                .as_ref()
                .is_some_and(|error| error.contains("default"))
        );
        assert_eq!(state.rows.len(), 1);
        state.update(Event::Default(None));
        assert!(state.rows[0].removal_error.is_none());
        state.update(Event::Remove(id));
        assert!(state.rows.is_empty());
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            DialogOutcome::None
        ));
        assert!(
            state
                .error
                .as_ref()
                .is_some_and(|error| error.contains("at least one"))
        );
    }

    #[test]
    fn picker_default_is_returned_as_stable_option_id() {
        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Toggle(Picker::Default));
        state.update(Event::PickerMove(false));
        state.update(Event::PickerConfirm);
        let DialogOutcome::Save(definition) = state.update(Event::Dialog(DialogAction::Save))
        else {
            panic!("valid default should save");
        };
        assert_eq!(definition.default_value, id.to_string());
    }

    #[test]
    fn open_picker_escape_discards_highlight_without_cancelling_dialog() {
        use iced::keyboard::{Key, Modifiers, key::Named};
        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Toggle(Picker::Icon(id)));
        let down = state
            .key_event(&Key::Named(Named::ArrowDown), Modifiers::empty())
            .unwrap();
        state.update(down);
        let escape = state
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .unwrap();
        assert!(matches!(state.update(escape), DialogOutcome::None));
        assert!(state.picker.is_none());
        assert_eq!(state.rows[0].option.emoticon, EMOTICON_PALETTE[0]);
        let escape = state
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .unwrap();
        assert!(matches!(state.update(escape), DialogOutcome::Cancel));
    }

    #[test]
    fn picker_widget_forwards_open_menu_keys_without_capturing_escape() {
        use iced::advanced::{
            Layout, Shell, clipboard, layout, mouse,
            widget::{Tree, operation},
        };
        use iced::keyboard::{
            Key, Modifiers,
            key::{Code, Named, Physical},
        };
        use iced::{Event as IcedEvent, Rectangle, Size, Theme};

        fn key(named: Named, code: Code) -> IcedEvent {
            let key = Key::Named(named);
            IcedEvent::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: Physical::Code(code),
                location: keyboard::Location::Standard,
                modifiers: Modifiers::empty(),
                text: None,
                repeat: false,
            })
        }

        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        let mut widget: Element<'static, Event, Theme, ()> = state.picker(
            Picker::Icon(id),
            "Stop".into(),
            Some(FIRST_PICKER_ID.into()),
            false,
        );
        let mut tree = Tree::new(&widget);
        let limits = layout::Limits::new(Size::ZERO, Size::new(480.0, 900.0));
        let node = widget.as_widget_mut().layout(&mut tree, &(), &limits);
        let mut focus = operation::focusable::focus(iced::widget::Id::new(FIRST_PICKER_ID));
        widget
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        widget.as_widget_mut().update(
            &mut tree,
            &key(Named::Space, Code::Space),
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert!(shell.is_event_captured());
        assert!(
            matches!(messages.as_slice(), [Event::Toggle(Picker::Icon(actual))] if *actual == id)
        );
        state.update(messages.remove(0));
        let mut widget: Element<'static, Event, Theme, ()> = state.picker(
            Picker::Icon(id),
            "Stop".into(),
            Some(FIRST_PICKER_ID.into()),
            false,
        );
        let mut tree = Tree::new(&widget);
        let node = widget.as_widget_mut().layout(&mut tree, &(), &limits);
        let mut focus = operation::focusable::focus(iced::widget::Id::new(FIRST_PICKER_ID));
        widget
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        for event in [
            key(Named::ArrowDown, Code::ArrowDown),
            key(Named::Escape, Code::Escape),
        ] {
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            widget.as_widget_mut().update(
                &mut tree,
                &event,
                Layout::new(&node),
                mouse::Cursor::Unavailable,
                &(),
                &mut clipboard::Null,
                &mut shell,
                &Rectangle::with_size(node.size()),
            );
            assert!(!shell.is_event_captured());
            assert!(messages.is_empty());
        }
    }

    #[test]
    fn wbs_usage_snapshot_blocks_removal_and_no_wbs_has_no_usage() {
        use crate::model::{HierarchyCode, WorkPackageSeed};
        use tree_struct::NodeBuilder;

        let code = HierarchyCode::parse("1").unwrap();
        let seed = WorkPackageSeed::new(code.clone(), vec![String::new()]);
        let mut wbs =
            WorkBreakdownStructure::new(NodeBuilder::new(seed).build(), vec!["Status".into()])
                .unwrap();
        let id = EmoticonOptionId::new();
        let mut definitions = wbs.definitions().clone();
        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id,
                    emoticon: EMOTICON_PALETTE[0].into(),
                    description: "Blocked".into(),
                }],
                None,
            )
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        wbs.set_attribute(&code, "Status", id.to_string()).unwrap();

        assert!(usage(&definitions, None).is_empty());
        let used = usage(&definitions, Some(&wbs));
        let definition = definitions.as_slice()[0].clone();
        let mut state = State::new(definition.clone(), used[&definition.id].clone());
        state.update(Event::Remove(id));
        assert_eq!(state.rows.len(), 1);
        assert!(
            state
                .error
                .as_ref()
                .is_some_and(|error| error.contains("used"))
        );
    }

    #[test]
    fn picker_enter_confirms_and_tab_closes_with_focus_intent() {
        use iced::keyboard::{Key, Modifiers, key::Named};
        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Toggle(Picker::Icon(id)));
        state.update(
            state
                .key_event(&Key::Named(Named::ArrowDown), Modifiers::empty())
                .unwrap(),
        );
        state.update(
            state
                .key_event(&Key::Named(Named::Enter), Modifiers::empty())
                .unwrap(),
        );
        assert_eq!(state.rows[0].option.emoticon, EMOTICON_PALETTE[1]);
        state.update(Event::Toggle(Picker::Default));
        let tab = state
            .key_event(&Key::Named(Named::Tab), Modifiers::SHIFT)
            .unwrap();
        assert!(matches!(state.update(tab), DialogOutcome::MoveFocus(true)));
        assert!(state.picker.is_none());
    }

    #[test]
    fn removing_an_open_row_closes_the_picker_and_ignores_stale_events() {
        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Toggle(Picker::Icon(id)));
        state.update(Event::Remove(id));
        assert!(state.picker.is_none());
        state.update(Event::Toggle(Picker::Icon(id)));
        assert!(state.picker.is_none());
        state.update(Event::Description(id, "stale".into()));
        assert!(state.rows.is_empty());
    }
}
