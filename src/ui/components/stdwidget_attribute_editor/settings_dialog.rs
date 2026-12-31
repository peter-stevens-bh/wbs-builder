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
        if let Self::Number(_, editor) = self {
            return editor.key_event(key, modifiers).map(Event::NumberSettings);
        }
        if let Self::Currency(_, editor) = self {
            return editor
                .key_event(key, modifiers)
                .map(Event::CurrencySettings);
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
            Self::Number(..) => unreachable!("Number keys are handled above"),
            Self::Currency(..) => unreachable!("Currency keys are handled above"),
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
    fn currency_settings_help_f1_and_escape_preserve_invalid_draft_and_staged_settings() {
        use crate::model::CurrencyFormat;
        use currency_settings::{CurrencyChoice, CurrencyFormatChoice, Field};
        use iso_currency::Currency;

        for locale_name in ["de-DE", "en-US"] {
            for (format_choice, format) in [
                (CurrencyFormatChoice::Symbol, CurrencyFormat::Symbol),
                (CurrencyFormatChoice::Code, CurrencyFormat::Code),
            ] {
                // Arrange: stage a changed currency/format and a rounded localized
                // default before opening a second, invalid and touched draft.
                let locale = NumberLocale::new(locale_name).unwrap();
                let mut definitions = AttributeDefinitions::default();
                definitions.insert_text(0, "Cost").unwrap();
                definitions
                    .set_currency_settings(0, Currency::EUR, CurrencyFormat::Code, 2, "2".into())
                    .unwrap();
                let original = definitions.clone();
                let mut editor = State::with_locale(&definitions, Ok(locale.clone()));
                editor.update(Event::OpenTypeSettings(0));
                editor.update(Event::CurrencySettings(currency_settings::Event::Currency(
                    CurrencyChoice(Currency::USD),
                )));
                editor.update(Event::CurrencySettings(currency_settings::Event::Format(
                    format_choice,
                )));
                editor.update(Event::CurrencySettings(currency_settings::Event::Default(
                    locale
                        .format_currency(Currency::USD, format, "1234.565")
                        .unwrap(),
                )));
                assert!(matches!(
                    editor.update(Event::CurrencySettings(currency_settings::Event::Dialog(
                        DialogAction::Save
                    ))),
                    Outcome::FocusName(0)
                ));
                let staged = editor.rows[0].definition.clone();
                assert_eq!(
                    staged.kind,
                    AttributeType::Currency {
                        currency: Currency::USD,
                        format,
                        precision: 2,
                    }
                );
                assert_eq!(staged.default_value, "1234.57");
                editor.update(Event::OpenTypeSettings(0));
                let SettingsDialog::Currency(0, child) = &editor.active_settings else {
                    panic!("Currency Settings must reopen");
                };
                let localized = locale
                    .format_currency(Currency::USD, format, "1234.57")
                    .unwrap();
                assert!(format!("{child:?}").contains(&format!("default_value: {localized:?}")));
                editor.update(Event::CurrencySettings(
                    currency_settings::Event::Precision("1".into()),
                ));
                // A differently configured currency is invalid even though its
                // number separators are correct for the active locale.
                let invalid_default = locale
                    .format_currency(Currency::EUR, format, "9.99")
                    .unwrap();
                editor.update(Event::CurrencySettings(currency_settings::Event::Default(
                    invalid_default.clone(),
                )));
                for field in [Field::Precision, Field::Default] {
                    editor.update(Event::CurrencySettings(currency_settings::Event::Blur(
                        field,
                    )));
                }
                assert!(matches!(
                    editor.update(Event::CurrencySettings(currency_settings::Event::Dialog(
                        DialogAction::Save
                    ))),
                    Outcome::None
                ));
                let SettingsDialog::Currency(0, child) = &editor.active_settings else {
                    panic!("invalid Save must leave Currency Settings open");
                };
                // The existing snapshot convention includes the draft, locale,
                // touched flags, field errors, dialog error and original definition.
                let before_help = format!("{child:?}");
                assert!(before_help.contains(&format!("default_value: {invalid_default:?}")));
                assert!(before_help.contains("touched: [true, true]"));
                assert!(before_help.contains("field_errors: [Some("));

                // Act: both one F1 and repeated F1 must open help, not toggle it.
                for presses in [1, 2] {
                    let mut active = editor.clone();
                    for _ in 0..presses {
                        let open = active
                            .key_event(&Key::Named(Named::F1), Modifiers::empty())
                            .expect("F1 must reach active Currency Settings help");
                        // Assert the emitted local action without referring to a
                        // not-yet-added variant, so red is behavioral, not a compile error.
                        assert_eq!(format!("{open:?}"), "CurrencySettings(Help(Open))");
                        assert!(matches!(active.update(open), Outcome::None));
                        assert!(matches!(
                            active.active_settings,
                            SettingsDialog::Currency(0, _)
                        ));
                        assert_eq!(active.rows[0].definition, staged);
                    }
                    let dismiss = active
                        .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                        .expect("Escape must dismiss Currency Settings help");
                    assert_eq!(format!("{dismiss:?}"), "CurrencySettings(Help(Dismiss))");
                    assert!(matches!(active.update(dismiss), Outcome::None));

                    // Assert: help alone preserves invalid input and all validation
                    // state, the staged settings, and the uncommitted collection.
                    let SettingsDialog::Currency(0, child) = &active.active_settings else {
                        panic!("first Escape must leave Currency Settings open");
                    };
                    assert_eq!(format!("{child:?}"), before_help);
                    assert_eq!(active.rows[0].definition, staged);
                    assert_eq!(definitions, original);

                    let mut cancelled = active.clone();
                    let cancel = cancelled
                        .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                        .expect("second Escape must retain ordinary cancellation");
                    assert!(matches!(cancelled.update(cancel), Outcome::FocusName(0)));
                    assert!(matches!(cancelled.active_settings, SettingsDialog::Closed));
                    assert_eq!(cancelled.rows[0].definition, staged);

                    // Invalid Save still fails. Correcting both fields accepts the
                    // configured affixes and localized decimals, then rounds normally.
                    assert!(matches!(
                        active.update(Event::CurrencySettings(currency_settings::Event::Dialog(
                            DialogAction::Save
                        ))),
                        Outcome::None
                    ));
                    active.update(Event::CurrencySettings(
                        currency_settings::Event::Precision("2".into()),
                    ));
                    active.update(Event::CurrencySettings(currency_settings::Event::Default(
                        locale
                            .format_currency(Currency::USD, format, "9.995")
                            .unwrap(),
                    )));
                    let save = active
                        .key_event(&Key::Named(Named::Enter), Modifiers::CTRL)
                        .expect("Ctrl+Enter must still stage corrected Currency Settings");
                    assert!(matches!(active.update(save), Outcome::FocusName(0)));
                    assert!(matches!(active.active_settings, SettingsDialog::Closed));
                    assert_eq!(active.rows[0].definition.kind, staged.kind);
                    assert_eq!(active.rows[0].definition.default_value, "10.00");
                    assert_eq!(definitions, original);
                }
            }
        }
    }

    #[test]
    fn currency_help_toggle_and_outside_dismiss_route_only_to_active_child() {
        use crate::model::CurrencyFormat;
        use stdwidget_dialog::HelpEvent;

        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Cost").unwrap();
        definitions
            .set_currency_settings(
                0,
                iso_currency::Currency::EUR,
                CurrencyFormat::Code,
                2,
                String::new(),
            )
            .unwrap();
        let mut editor = State::with_locale(&definitions, NumberLocale::new("de-DE"));
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::CurrencySettings(
            currency_settings::Event::Precision("1".into()),
        ));
        editor.update(Event::CurrencySettings(currency_settings::Event::Blur(
            currency_settings::Field::Precision,
        )));
        let staged = editor.rows[0].definition.clone();
        let SettingsDialog::Currency(_, child) = &editor.active_settings else {
            panic!("Currency Settings must be open");
        };
        let before = format!("{child:?}");

        for (event, open) in [
            (HelpEvent::Toggle, true),
            (HelpEvent::Toggle, false),
            (HelpEvent::Open, true),
            (HelpEvent::Dismiss, false),
        ] {
            assert!(matches!(
                editor.update(Event::CurrencySettings(currency_settings::Event::Help(
                    event
                ))),
                Outcome::None
            ));
            let escape = editor
                .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                .unwrap();
            assert_eq!(
                format!("{escape:?}"),
                if open {
                    "CurrencySettings(Help(Dismiss))"
                } else {
                    "CurrencySettings(Dialog(Cancel))"
                }
            );
        }
        let SettingsDialog::Currency(_, child) = &editor.active_settings else {
            panic!("help events must not close Currency Settings");
        };
        assert_eq!(format!("{child:?}"), before);
        assert_eq!(editor.rows[0].definition, staged);

        editor.update(Event::Cancel);
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::CurrencySettings(currency_settings::Event::Help(
            HelpEvent::Open,
        )));
        editor.update(Event::Cancel);
        editor.update(Event::OpenTypeSettings(0));
        assert_eq!(
            format!(
                "{:?}",
                editor.key_event(&Key::Named(Named::Escape), Modifiers::empty())
            ),
            "Some(CurrencySettings(Dialog(Cancel)))"
        );

        editor.update(Event::Cancel);
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::CurrencySettings(currency_settings::Event::Help(
            HelpEvent::Open,
        )));
        editor.update(Event::CurrencySettings(currency_settings::Event::Dialog(
            DialogAction::Save,
        )));
        editor.update(Event::OpenTypeSettings(0));
        assert_eq!(
            format!(
                "{:?}",
                editor.key_event(&Key::Named(Named::Escape), Modifiers::empty())
            ),
            "Some(CurrencySettings(Dialog(Cancel)))"
        );

        editor.update(Event::Cancel);
        assert!(
            editor
                .active_settings
                .update(Event::CurrencySettings(currency_settings::Event::Help(
                    HelpEvent::Open
                )))
                .is_none()
        );
    }

    #[test]
    fn number_settings_help_f1_and_escape_preserve_invalid_draft_and_staged_settings() {
        // Arrange localized staged settings and a touched, invalid Number draft.
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        definitions
            .set_number_settings(0, 2, Some(0.into()), Some(10.into()), "2".into())
            .unwrap();
        let original = definitions.clone();
        let mut editor = State::with_locale(&definitions, NumberLocale::new("de-DE"));
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::NumberSettings(number_settings::Event::Minimum(
            "-1,50".into(),
        )));
        editor.update(Event::NumberSettings(number_settings::Event::Maximum(
            "8,00".into(),
        )));
        editor.update(Event::NumberSettings(number_settings::Event::Default(
            "3,455".into(),
        )));
        assert!(matches!(
            editor.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::FocusName(0)
        ));
        let staged = editor.rows[0].definition.clone();
        assert_eq!(staged.default_value, "3.46");
        editor.update(Event::OpenTypeSettings(0));
        editor.update(Event::NumberSettings(number_settings::Event::Minimum(
            "1.5".into(),
        )));
        editor.update(Event::NumberSettings(number_settings::Event::Blur(
            number_settings::Field::Minimum,
        )));
        assert!(matches!(
            editor.update(Event::NumberSettings(number_settings::Event::Dialog(
                DialogAction::Save
            ))),
            Outcome::None
        ));
        let SettingsDialog::Number(0, child) = &editor.active_settings else {
            panic!("invalid Save must leave Number Settings open");
        };
        let field_error = child
            .field_error(number_settings::Field::Minimum)
            .expect("invalid localized minimum must be marked")
            .to_owned();
        // The snapshot includes the draft, touched fields and validation errors.
        let before_help = format!("{child:?}");

        // Act: one or two F1 presses must both leave help open for Escape.
        for presses in [1, 2] {
            let mut active = editor.clone();
            for _ in 0..presses {
                let event = active
                    .key_event(&Key::Named(Named::F1), Modifiers::empty())
                    .expect("F1 must reach active Number Settings help");
                assert!(matches!(&event, Event::NumberSettings(_)));
                assert!(matches!(active.update(event), Outcome::None));
                let SettingsDialog::Number(0, child) = &active.active_settings else {
                    panic!("opening help must leave Number Settings open");
                };
                assert_eq!(
                    child.field_error(number_settings::Field::Minimum),
                    Some(field_error.as_str())
                );
                assert_eq!(active.rows[0].definition, staged);
            }
            let escape = active
                .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                .expect("Escape must dismiss Number Settings help");
            assert!(matches!(&escape, Event::NumberSettings(_)));
            assert!(matches!(active.update(escape), Outcome::None));

            // Assert help alone changed neither the draft nor staged settings.
            let SettingsDialog::Number(0, child) = &active.active_settings else {
                panic!("first Escape must leave Number Settings open");
            };
            assert_eq!(format!("{child:?}"), before_help);
            assert_eq!(active.rows[0].definition, staged);
            assert_eq!(definitions, original);

            // A second Escape cancels the child without discarding staged settings.
            let mut cancelled = active.clone();
            let escape = cancelled
                .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                .expect("Escape must cancel after help is dismissed");
            assert!(matches!(cancelled.update(escape), Outcome::FocusName(0)));
            assert!(matches!(cancelled.active_settings, SettingsDialog::Closed));
            assert_eq!(cancelled.rows[0].definition, staged);

            // Invalid Save still fails; localized correction can be staged normally.
            assert!(matches!(
                active.update(Event::NumberSettings(number_settings::Event::Dialog(
                    DialogAction::Save
                ))),
                Outcome::None
            ));
            active.update(Event::NumberSettings(number_settings::Event::Minimum(
                "2,50".into(),
            )));
            assert!(matches!(
                active.update(Event::NumberSettings(number_settings::Event::Dialog(
                    DialogAction::Save
                ))),
                Outcome::FocusName(0)
            ));
            assert_eq!(
                active.rows[0].definition.kind,
                AttributeType::Number {
                    precision: 2,
                    min: Some("2.50".parse().unwrap()),
                    max: Some("8.00".parse().unwrap()),
                }
            );
            assert_eq!(active.rows[0].definition.default_value, "3.46");
            assert_eq!(definitions, original);
        }
    }

    #[test]
    fn number_help_toggle_and_outside_dismiss_route_to_active_child() {
        use stdwidget_dialog::HelpEvent;

        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        definitions
            .set_number_settings(0, 2, None, None, String::new())
            .unwrap();
        let mut editor = State::with_locale(&definitions, NumberLocale::new("de-DE"));
        editor.update(Event::OpenTypeSettings(0));
        let staged = editor.rows[0].definition.clone();
        editor.update(Event::NumberSettings(number_settings::Event::Minimum(
            "1.5".into(),
        )));
        editor.update(Event::NumberSettings(number_settings::Event::Blur(
            number_settings::Field::Minimum,
        )));
        let SettingsDialog::Number(_, child) = &editor.active_settings else {
            panic!("Number Settings must be open");
        };
        let before = format!("{child:?}");
        for help in [
            HelpEvent::Toggle,
            HelpEvent::Toggle,
            HelpEvent::Open,
            HelpEvent::Dismiss,
        ] {
            assert!(matches!(
                editor.update(Event::NumberSettings(number_settings::Event::Help(help))),
                Outcome::None
            ));
        }
        let SettingsDialog::Number(_, child) = &editor.active_settings else {
            panic!("help events must not close Number Settings");
        };
        assert_eq!(format!("{child:?}"), before);
        assert_eq!(editor.rows[0].definition, staged);
    }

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
