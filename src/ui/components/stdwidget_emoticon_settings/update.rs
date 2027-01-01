//! Handles Emoticon settings events and validation.

use super::state::Row;
use super::{Event, Picker, State};
use crate::model::{
    AttributeDefinition, AttributeType, EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId,
    EmoticonSettings, EmoticonType,
};
use crate::ui::components::stdwidget_dialog::{self, DialogHandler, DialogOutcome};
use iced::keyboard;

impl State {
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
        stdwidget_dialog::dialog_key_action(key, modifiers).map(Event::Dialog)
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
