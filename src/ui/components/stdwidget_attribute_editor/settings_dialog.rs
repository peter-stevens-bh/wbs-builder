//! Adapts the active type-settings component to the attribute editor's parent events.

use super::{
    Event, boolean_settings, choice_settings, currency_settings, date_settings, emoticon,
    integer_settings, number_settings, stdwidget_dialog, text_settings,
};
use iced::Task;
use iced::keyboard::{self, Key, key::Named};
use stdwidget_dialog::DialogAction;
use stdwidget_dialog::DialogOutcome;

#[derive(Debug, Clone)]
/// Active child settings component for one attribute definition row.
///
/// This enum is the adapter between the editor's parent [`Event`] and the seven
/// typed settings components. Every successful child update returns the same
/// normalized result type: a complete [`crate::model::AttributeDefinition`].
pub(super) enum SettingsDialog {
    Closed,
    Text(usize, text_settings::State),
    Integer(usize, integer_settings::State),
    Boolean(usize, boolean_settings::State),
    Choice(usize, choice_settings::State),
    Number(usize, number_settings::State),
    Currency(usize, currency_settings::State),
    Date(usize, date_settings::State),
    Emoticon(usize, emoticon::State),
}

impl SettingsDialog {
    /// Builds the active child view and maps its local event into the parent.
    pub(super) fn view(&self) -> Option<iced::Element<'static, Event>> {
        match self {
            Self::Text(_, editor) => Some(editor.view().map(Event::TextSettings)),
            Self::Integer(_, editor) => Some(editor.view().map(Event::IntegerSettings)),
            Self::Boolean(_, editor) => Some(editor.view().map(Event::BooleanSettings)),
            Self::Choice(_, editor) => Some(editor.view().map(Event::ChoiceSettings)),
            Self::Number(_, editor) => Some(editor.view().map(Event::NumberSettings)),
            Self::Currency(_, editor) => Some(editor.view().map(Event::CurrencySettings)),
            Self::Date(_, editor) => Some(editor.view().map(Event::DateSettings)),
            Self::Emoticon(_, editor) => Some(editor.view().map(Event::EmoticonSettings)),
            Self::Closed => None,
        }
    }

    /// Converts an editor key event into the active child's dialog action.
    pub(super) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        if let Self::Text(_, editor) = self {
            return editor.key_event(key, modifiers).map(Event::TextSettings);
        }
        if let Self::Integer(_, editor) = self {
            return editor.key_event(key, modifiers).map(Event::IntegerSettings);
        }
        if let Self::Emoticon(_, editor) = self {
            return editor
                .key_event(key, modifiers)
                .map(Event::EmoticonSettings);
        }
        let action = match key.as_ref() {
            Key::Named(Named::Escape) => DialogAction::Cancel,
            Key::Named(Named::Enter) if modifiers.control() => DialogAction::Save,
            _ => DialogAction::MoveFocus(stdwidget_dialog::navigation_direction(key, modifiers)?),
        };
        Some(match self {
            Self::Closed => return None,
            Self::Text(..) => unreachable!("Text keys are handled above"),
            Self::Integer(..) => unreachable!("Integer keys are handled above"),
            Self::Boolean(..) => Event::BooleanSettings(boolean_settings::Event::Dialog(action)),
            Self::Choice(..) => Event::ChoiceSettings(choice_settings::Event::Dialog(action)),
            Self::Number(..) => Event::NumberSettings(number_settings::Event::Dialog(action)),
            Self::Currency(..) => Event::CurrencySettings(currency_settings::Event::Dialog(action)),
            Self::Date(..) => Event::DateSettings(date_settings::Event::Dialog(action)),
            Self::Emoticon(..) => unreachable!("Emoticon keys are handled above"),
        })
    }

    /// Closes the child settings component without changing its definition row.
    pub(super) fn close(&mut self) {
        *self = Self::Closed;
    }

    /// Moves focus within the active child's scope.
    pub(super) fn move_focus(&self, reverse: bool) -> Task<Event> {
        match self {
            Self::Text(..) => text_settings::move_focus(reverse).map(Event::TextSettings),
            Self::Integer(..) => integer_settings::move_focus(reverse).map(Event::IntegerSettings),
            Self::Boolean(..) => boolean_settings::move_focus(reverse).map(Event::BooleanSettings),
            Self::Choice(..) => choice_settings::move_focus(reverse).map(Event::ChoiceSettings),
            Self::Number(..) => number_settings::move_focus(reverse).map(Event::NumberSettings),
            Self::Currency(..) => {
                currency_settings::move_focus(reverse).map(Event::CurrencySettings)
            }
            Self::Date(..) => date_settings::move_focus(reverse).map(Event::DateSettings),
            Self::Emoticon(..) => emoticon::move_focus(reverse).map(Event::EmoticonSettings),
            Self::Closed => Task::none(),
        }
    }

    /// Dispatches a parent event to the active child when the event matches it.
    ///
    /// Returns the row index and normalized child outcome, or `None` for a
    /// closed or mismatched child dialog.
    pub(super) fn update(
        &mut self,
        event: Event,
    ) -> Option<(usize, DialogOutcome<crate::model::AttributeDefinition>)> {
        match self {
            Self::Text(index, editor) => {
                let event = match event {
                    Event::TextSettings(event) => event,
                    Event::Cancel => text_settings::Event::Dialog(DialogAction::Cancel),
                    _ => return None,
                };
                Some((*index, editor.update(event)))
            }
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
            Self::Emoticon(index, editor) => {
                let event = match event {
                    Event::EmoticonSettings(event) => event,
                    Event::Cancel => emoticon::Event::Dialog(DialogAction::Cancel),
                    _ => return None,
                };
                Some((*index, editor.update(event)))
            }
            Self::Closed => None,
        }
    }

    /// Returns the row index currently owned by the active child dialog.
    pub(super) fn index(&self) -> Option<usize> {
        match self {
            Self::Closed => None,
            Self::Text(index, _)
            | Self::Integer(index, _)
            | Self::Boolean(index, _)
            | Self::Choice(index, _)
            | Self::Number(index, _)
            | Self::Currency(index, _)
            | Self::Date(index, _)
            | Self::Emoticon(index, _) => Some(*index),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AttributeDefinitions, AttributeType};
    use crate::ui::components::stdwidget_attribute_editor::{DefinitionsEditor, Outcome, State};
    use crate::ui::number_locale::NumberLocale;
    use iced::keyboard::{Key, Modifiers, key::Named};

    #[test]
    fn integer_settings_help_f1_and_escape_preserve_invalid_draft_and_staged_settings() {
        // Arrange previously staged settings and a touched, invalid child draft.
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Count").unwrap();
        definitions
            .set_integer_settings(0, Some(0), Some(10), "2".into())
            .unwrap();
        let original = definitions.clone();
        let mut editor = State::new(&definitions);
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::IntegerSettings(integer_settings::Event::Minimum(
            "1".into(),
        )));
        editor.update(Event::IntegerSettings(integer_settings::Event::Maximum(
            "8".into(),
        )));
        editor.update(Event::IntegerSettings(integer_settings::Event::Default(
            "3".into(),
        )));
        assert!(matches!(
            editor.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        let staged = editor.rows[0].definition.clone();
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::IntegerSettings(integer_settings::Event::Minimum(
            "bad".into(),
        )));
        editor.update(Event::IntegerSettings(integer_settings::Event::Blur(
            integer_settings::Field::Minimum,
        )));
        assert!(matches!(
            editor.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        let SettingsDialog::Integer(_, child) = &editor.active_settings else {
            panic!("invalid Save must leave Integer Settings open");
        };
        // Snapshot the complete child, including draft, touched fields and errors.
        let before_help = format!("{child:?}");

        // Act: opening twice is idempotent; Escape dismisses help, not the child.
        for _ in 0..2 {
            let event = editor
                .key_event(&Key::Named(Named::F1), Modifiers::empty())
                .expect("F1 must reach active Integer Settings help");
            assert!(matches!(&event, Event::IntegerSettings(_)));
            assert!(matches!(editor.update(event), Outcome::None));
            assert_eq!(editor.rows[0].definition, staged);
        }
        let escape = editor
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .expect("Escape must dismiss Integer Settings help");
        assert!(matches!(&escape, Event::IntegerSettings(_)));
        assert!(matches!(editor.update(escape), Outcome::None));

        // Assert: help-only actions preserve validation, draft, and staged data.
        let SettingsDialog::Integer(0, child) = &editor.active_settings else {
            panic!("Escape must leave Integer Settings open");
        };
        assert_eq!(format!("{child:?}"), before_help);
        assert_eq!(editor.rows[0].definition, staged);
        assert_eq!(definitions, original);
        // A subsequent Escape retains ordinary cancellation, without losing
        // the original editor needed to exercise correction and Save.
        let mut cancelled = editor.clone();
        let second_escape = cancelled
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .expect("Escape must cancel after help is dismissed");
        assert!(matches!(
            cancelled.update(second_escape),
            Outcome::FocusName(0)
        ));
        assert!(matches!(cancelled.active_settings, SettingsDialog::Closed));
        assert_eq!(cancelled.rows[0].definition, staged);
        assert!(matches!(
            editor.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        editor.update(Event::IntegerSettings(integer_settings::Event::Minimum(
            "2".into(),
        )));
        assert!(matches!(
            editor.update(Event::IntegerSettings(integer_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(
            editor.rows[0].definition.kind,
            AttributeType::Integer {
                min: Some(2),
                max: Some(8),
            }
        );
        assert_eq!(editor.rows[0].definition.default_value, "3");
        assert_eq!(definitions, original);
    }

    #[test]
    fn text_settings_help_f1_and_escape_preserve_invalid_draft_and_staged_settings() {
        // Arrange staged settings and an invalid, touched child draft.
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Summary").unwrap();
        definitions.set_text_settings(0, Some(1), Some(8)).unwrap();
        let original = definitions.clone();
        let mut editor = State::new(&definitions);
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::TextSettings(text_settings::Event::Minimum(
            "2".into(),
        )));
        editor.update(Event::TextSettings(text_settings::Event::Maximum(
            "6".into(),
        )));
        editor.update(Event::TextSettings(text_settings::Event::Dialog(
            DialogAction::Save,
        )));
        let staged = editor.rows[0].definition.clone();
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::TextSettings(text_settings::Event::Minimum(
            "bad".into(),
        )));
        editor.update(Event::TextSettings(text_settings::Event::Blur(
            text_settings::Field::Minimum,
        )));
        assert!(matches!(
            editor.update(Event::TextSettings(text_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));

        // Act: F1 opens, rather than toggles, and the first Escape only dismisses.
        for _ in 0..2 {
            let event = editor
                .key_event(&Key::Named(Named::F1), Modifiers::empty())
                .expect("F1 must reach active Text Settings help");
            assert!(matches!(&event, Event::TextSettings(_)));
            assert!(matches!(editor.update(event), Outcome::None));
        }
        let escape = editor
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .expect("Escape must dismiss Text Settings help");
        assert!(matches!(&escape, Event::TextSettings(_)));
        assert!(matches!(editor.update(escape), Outcome::None));

        // Assert: the dialog is still open, invalid input remains, and nothing was staged.
        assert!(matches!(editor.active_settings, SettingsDialog::Text(0, _)));
        assert_eq!(editor.rows[0].definition, staged);
        assert_eq!(definitions, original);
        assert!(matches!(
            editor.update(Event::TextSettings(text_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        editor.update(Event::TextSettings(text_settings::Event::Minimum(
            "3".into(),
        )));
        assert!(matches!(
            editor.update(Event::TextSettings(text_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        assert_eq!(
            editor.rows[0].definition.kind,
            AttributeType::Text {
                min_length: Some(3),
                max_length: Some(6),
            }
        );
        assert_eq!(definitions, original);
    }

    #[test]
    fn text_help_is_closed_after_saving_or_cancelling_and_reopening() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Summary").unwrap();
        let mut editor = State::new(&definitions);
        for action in [DialogAction::Save, DialogAction::Cancel] {
            editor.update(Event::OpenTypeSettings(0));
            let open = editor
                .key_event(&Key::Named(Named::F1), Modifiers::empty())
                .unwrap();
            assert!(matches!(editor.update(open), Outcome::None));
            assert!(matches!(
                editor.update(Event::TextSettings(text_settings::Event::Dialog(action))),
                Outcome::FocusName(0)
            ));
            editor.update(Event::OpenTypeSettings(0));
            let escape = editor
                .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                .unwrap();
            assert!(matches!(editor.update(escape), Outcome::FocusName(0)));
        }
    }

    #[test]
    fn keyboard_shortcuts_route_to_the_active_dialog() {
        for kind in AttributeType::all()
            .into_iter()
            .filter(|kind| !matches!(kind, AttributeType::Hyperlink))
        {
            let mut definitions = AttributeDefinitions::default();
            definitions.insert_text(0, "Value").unwrap();
            let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
            draft.update(Event::Kind(0, kind.clone()));
            draft.update(Event::OpenTypeSettings(0));
            if matches!(kind, AttributeType::Choice { .. }) {
                draft.update(Event::ChoiceSettings(choice_settings::Event::Choices(
                    "Ready".into(),
                )));
            }
            for (key, modifiers, reverse) in [
                (Named::Enter, Modifiers::empty(), false),
                (Named::ArrowDown, Modifiers::empty(), false),
                (Named::ArrowUp, Modifiers::empty(), true),
                (Named::Tab, Modifiers::empty(), false),
                (Named::Tab, Modifiers::SHIFT, true),
            ] {
                let event = draft.key_event(&Key::Named(key), modifiers).unwrap();
                assert!(matches!(
                    draft.update(event),
                    Outcome::MoveSettingsFocus(actual) if actual == reverse
                ));
            }
            let save = draft
                .key_event(&Key::Named(Named::Enter), Modifiers::CTRL)
                .unwrap();
            assert!(matches!(draft.update(save), Outcome::FocusName(0)));
            assert!(matches!(
                draft.update(Event::OpenTypeSettings(0)),
                Outcome::FocusControl(_)
            ));
            let cancel = draft
                .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                .unwrap();
            assert!(matches!(draft.update(cancel), Outcome::FocusName(0)));
        }
    }
}
