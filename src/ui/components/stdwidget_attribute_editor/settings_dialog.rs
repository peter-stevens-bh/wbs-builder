use super::{
    Event, boolean_settings, choice_settings, currency_settings, date_settings, integer_settings,
    number_settings, stdwidget_dialog,
};
use iced::keyboard::{self, Key, key::Named};
use iced::Task;
use stdwidget_dialog::DialogAction;
use stdwidget_dialog::DialogOutcome;

#[derive(Debug, Clone)]
pub(super) enum SettingsDialog {
    Closed,
    Integer(usize, integer_settings::State),
    Boolean(usize, boolean_settings::State),
    Choice(usize, choice_settings::State),
    Number(usize, number_settings::State),
    Currency(usize, currency_settings::State),
    Date(usize, date_settings::State),
}

impl SettingsDialog {
    pub(super) fn view(&self) -> Option<iced::Element<'static, Event>> {
        match self {
            Self::Integer(_, editor) => Some(editor.view().map(Event::IntegerSettings)),
            Self::Boolean(_, editor) => Some(editor.view().map(Event::BooleanSettings)),
            Self::Choice(_, editor) => Some(editor.view().map(Event::ChoiceSettings)),
            Self::Number(_, editor) => Some(editor.view().map(Event::NumberSettings)),
            Self::Currency(_, editor) => Some(editor.view().map(Event::CurrencySettings)),
            Self::Date(_, editor) => Some(editor.view().map(Event::DateSettings)),
            Self::Closed => None,
        }
    }
    pub(super) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        let action = match key.as_ref() {
            Key::Named(Named::Escape) => DialogAction::Cancel,
            Key::Named(Named::Enter) if modifiers.control() => DialogAction::Save,
            _ => DialogAction::MoveFocus(stdwidget_dialog::navigation_direction(key, modifiers)?),
        };
        Some(match self {
            Self::Closed => return None,
            Self::Integer(..) => Event::IntegerSettings(integer_settings::Event::Dialog(action)),
            Self::Boolean(..) => Event::BooleanSettings(boolean_settings::Event::Dialog(action)),
            Self::Choice(..) => Event::ChoiceSettings(choice_settings::Event::Dialog(action)),
            Self::Number(..) => Event::NumberSettings(number_settings::Event::Dialog(action)),
            Self::Currency(..) => Event::CurrencySettings(currency_settings::Event::Dialog(action)),
            Self::Date(..) => Event::DateSettings(date_settings::Event::Dialog(action)),
        })
    }

    pub(super) fn close(&mut self) {
        *self = Self::Closed;
    }

    pub(super) fn move_focus(&self, reverse: bool) -> Task<Event> {
        match self {
            Self::Integer(..) => integer_settings::move_focus(reverse).map(Event::IntegerSettings),
            Self::Boolean(..) => boolean_settings::move_focus(reverse).map(Event::BooleanSettings),
            Self::Choice(..) => choice_settings::move_focus(reverse).map(Event::ChoiceSettings),
            Self::Number(..) => number_settings::move_focus(reverse).map(Event::NumberSettings),
            Self::Currency(..) => currency_settings::move_focus(reverse).map(Event::CurrencySettings),
            Self::Date(..) => date_settings::move_focus(reverse).map(Event::DateSettings),
            Self::Closed => Task::none(),
        }
    }

    pub(super) fn update(
        &mut self,
        event: Event,
    ) -> Option<(usize, DialogOutcome<crate::model::AttributeDefinition>)> {
        match self {
            Self::Integer(index, editor) => {
                let event = match event {
                    Event::IntegerSettings(event) => event,
                    Event::Cancel => integer_settings::Event::Dialog(DialogAction::Cancel),
                    _ => return None,
                };
                Some((*index, editor.update(event)))
            }
            Self::Boolean(index, editor) => {
                let event = match event {
                    Event::BooleanSettings(event) => event,
                    Event::Cancel => boolean_settings::Event::Dialog(DialogAction::Cancel),
                    _ => return None,
                };
                Some((*index, editor.update(event)))
            }
            Self::Choice(index, editor) => {
                let event = match event {
                    Event::ChoiceSettings(event) => event,
                    Event::Cancel => choice_settings::Event::Dialog(DialogAction::Cancel),
                    _ => return None,
                };
                Some((*index, editor.update(event)))
            }
            Self::Number(index, editor) => {
                let event = match event {
                    Event::NumberSettings(event) => event,
                    Event::Cancel => number_settings::Event::Dialog(DialogAction::Cancel),
                    _ => return None,
                };
                Some((*index, editor.update(event)))
            }
            Self::Currency(index, editor) => {
                let event = match event {
                    Event::CurrencySettings(event) => event,
                    Event::Cancel => currency_settings::Event::Dialog(DialogAction::Cancel),
                    _ => return None,
                };
                Some((*index, editor.update(event)))
            }
            Self::Date(index, editor) => {
                let event = match event {
                    Event::DateSettings(event) => event,
                    Event::Cancel => date_settings::Event::Dialog(DialogAction::Cancel),
                    _ => return None,
                };
                Some((*index, editor.update(event)))
            }
            Self::Closed => None,
        }
    }

    pub(super) fn index(&self) -> Option<usize> {
        match self {
            Self::Closed => None,
            Self::Integer(index, _)
            | Self::Boolean(index, _)
            | Self::Choice(index, _)
            | Self::Number(index, _)
            | Self::Currency(index, _)
            | Self::Date(index, _) => Some(*index),
        }
    }
}
