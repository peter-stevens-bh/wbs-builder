use super::{
    Event, boolean_settings, choice_settings, date_settings, integer_settings, number_settings,
    stdwidget_dialog,
};
use iced::keyboard::{self, Key, key::Named};

enum KeyAction {
    Cancel,
    Save,
    MoveFocus(bool),
}

#[derive(Debug, Clone)]
pub(super) enum SettingsDialog {
    Closed,
    Integer(usize, integer_settings::State),
    Boolean(usize, boolean_settings::State),
    Choice(usize, choice_settings::State),
    Number(usize, number_settings::State),
    Date(usize, date_settings::State),
}

impl SettingsDialog {
    pub(super) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        let action = match key.as_ref() {
            Key::Named(Named::Escape) => KeyAction::Cancel,
            Key::Named(Named::Enter) if modifiers.control() => KeyAction::Save,
            _ => KeyAction::MoveFocus(stdwidget_dialog::navigation_direction(key, modifiers)?),
        };
        Some(match self {
            Self::Closed => return None,
            Self::Integer(..) => Event::IntegerSettings(match action {
                KeyAction::Cancel => integer_settings::Event::Cancel,
                KeyAction::Save => integer_settings::Event::Save,
                KeyAction::MoveFocus(reverse) => integer_settings::Event::MoveFocus(reverse),
            }),
            Self::Boolean(..) => Event::BooleanSettings(match action {
                KeyAction::Cancel => boolean_settings::Event::Cancel,
                KeyAction::Save => boolean_settings::Event::Save,
                KeyAction::MoveFocus(reverse) => boolean_settings::Event::MoveFocus(reverse),
            }),
            Self::Choice(..) => Event::ChoiceSettings(match action {
                KeyAction::Cancel => choice_settings::Event::Cancel,
                KeyAction::Save => choice_settings::Event::Save,
                KeyAction::MoveFocus(reverse) => choice_settings::Event::MoveFocus(reverse),
            }),
            Self::Number(..) => Event::NumberSettings(match action {
                KeyAction::Cancel => number_settings::Event::Cancel,
                KeyAction::Save => number_settings::Event::Save,
                KeyAction::MoveFocus(reverse) => number_settings::Event::MoveFocus(reverse),
            }),
            Self::Date(..) => Event::DateSettings(match action {
                KeyAction::Cancel => date_settings::Event::Cancel,
                KeyAction::Save => date_settings::Event::Save,
                KeyAction::MoveFocus(reverse) => date_settings::Event::MoveFocus(reverse),
            }),
        })
    }

    pub(super) fn close(&mut self) {
        *self = Self::Closed;
    }

    pub(super) fn index(&self) -> Option<usize> {
        match self {
            Self::Closed => None,
            Self::Integer(index, _)
            | Self::Boolean(index, _)
            | Self::Choice(index, _)
            | Self::Number(index, _)
            | Self::Date(index, _) => Some(*index),
        }
    }
}
