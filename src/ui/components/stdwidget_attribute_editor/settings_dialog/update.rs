//! Routes settings events, keyboard input, and focus tasks.

use super::super::Event;
#[cfg(test)]
use super::adapter::SettingsMessage;
use super::state::SettingsDialog;
use crate::ui::components::stdwidget_dialog::DialogOutcome;
use iced::Task;
use iced::keyboard::{self, Key};

impl SettingsDialog {
    /// Dispatches a parent event to the active child when the event matches it.
    ///
    /// Returns the row index and normalized child outcome, or `None` for a
    /// closed or mismatched child dialog.
    pub(in crate::ui::components::stdwidget_attribute_editor) fn update(
        &mut self,
        event: Event,
    ) -> Option<(usize, DialogOutcome<crate::model::AttributeDefinition>)> {
        match self {
            Self::Component(index, editor) => {
                let outcome = match event {
                    Event::Settings(message) => editor.update(message)?,
                    #[cfg(test)]
                    Event::TextSettings(event) => {
                        editor.update(SettingsMessage::new(editor.opening(), event))?
                    }
                    #[cfg(test)]
                    Event::EmoticonSettings(event) => {
                        editor.update(SettingsMessage::new(editor.opening(), event))?
                    }
                    #[cfg(test)]
                    Event::IntegerSettings(event) => {
                        editor.update(SettingsMessage::new(editor.opening(), event))?
                    }
                    #[cfg(test)]
                    Event::BooleanSettings(event) => {
                        editor.update(SettingsMessage::new(editor.opening(), event))?
                    }
                    #[cfg(test)]
                    Event::ChoiceSettings(event) => {
                        editor.update(SettingsMessage::new(editor.opening(), event))?
                    }
                    #[cfg(test)]
                    Event::NumberSettings(event) => {
                        editor.update(SettingsMessage::new(editor.opening(), event))?
                    }
                    #[cfg(test)]
                    Event::CurrencySettings(event) => {
                        editor.update(SettingsMessage::new(editor.opening(), event))?
                    }
                    #[cfg(test)]
                    Event::DateSettings(event) => {
                        editor.update(SettingsMessage::new(editor.opening(), event))?
                    }
                    Event::Cancel => editor.cancel(),
                    _ => return None,
                };
                Some((*index, outcome))
            }
            Self::Closed => {
                if matches!(event, Event::Settings(_)) {
                    eprintln!("Ignoring stale settings event for a closed dialog.");
                }
                None
            }
        }
    }

    /// Converts an editor key event into the active child's dialog action.
    pub(in crate::ui::components::stdwidget_attribute_editor) fn key_event(
        &self,
        key: &Key,
        modifiers: keyboard::Modifiers,
    ) -> Option<Event> {
        match self {
            Self::Closed => None,
            Self::Component(_, editor) => editor.key_event(key, modifiers),
        }
    }

    /// Moves focus within the active child's scope.
    pub(in crate::ui::components::stdwidget_attribute_editor) fn move_focus(
        &self,
        reverse: bool,
    ) -> Task<Event> {
        match self {
            Self::Component(_, editor) => editor.move_focus(reverse),
            Self::Closed => Task::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AttributeDefinitions, AttributeType};
    use crate::ui::components::stdwidget_attribute_editor::{DefinitionsEditor, Outcome, State};
    use crate::ui::components::stdwidget_attribute_editor::{
        choice_settings, currency_settings, emoticon, integer_settings, number_settings,
        stdwidget_dialog, text_settings,
    };
    use crate::ui::components::stdwidget_dialog::DialogAction;
    use crate::ui::number_locale::NumberLocale;
    use iced::keyboard::{Key, Modifiers, key::Named};

    #[test]
    fn emoticon_adapter_stages_fresh_events_and_rejects_stale_events() {
        use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId};

        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Status").unwrap();
        let id = EmoticonOptionId::new();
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
        let original = definitions.clone();
        let mut editor = State::new(&definitions);
        editor.update(Event::OpenTypeSettings(0));
        assert!(
            editor
                .key_event(&Key::Named(Named::F1), Modifiers::empty())
                .is_none()
        );
        assert!(!editor.help.is_open());
        let stale_save = editor
            .key_event(&Key::Named(Named::Enter), Modifiers::CTRL)
            .expect("Emoticon Save must be routed");
        assert!(matches!(
            editor.update(Event::Cancel),
            Outcome::FocusName(0)
        ));
        editor.update(Event::OpenTypeSettings(0));
        let SettingsDialog::Component(_, adapter) = &editor.active_settings else {
            panic!("Emoticon must use the component adapter");
        };
        let opening = adapter.opening();
        assert!(matches!(
            editor.update(Event::Settings(SettingsMessage::new(
                opening.clone(),
                emoticon::Event::Description(id, "Ready".into())
            ))),
            Outcome::None
        ));
        assert!(matches!(editor.update(stale_save), Outcome::None));
        assert_eq!(editor.rows[0].definition, original.as_slice()[0]);
        let save = Event::Settings(SettingsMessage::new(
            opening,
            emoticon::Event::Dialog(DialogAction::Save),
        ));
        assert!(matches!(editor.update(save), Outcome::FocusName(0)));
        let AttributeType::Emoticon { options } = &editor.rows[0].definition.kind else {
            panic!("staged definition must remain Emoticon");
        };
        assert_eq!(options[0].description, "Ready");
        assert_eq!(definitions, original);
    }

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
                let Some(child) = editor.active_settings.state::<currency_settings::State>() else {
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
                let Some(child) = editor.active_settings.state::<currency_settings::State>() else {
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
                        assert!(matches!(
                            open.settings_event::<currency_settings::Event>(),
                            Some(currency_settings::Event::Help(
                                stdwidget_dialog::HelpEvent::Open
                            ))
                        ));
                        assert!(matches!(active.update(open), Outcome::None));
                        assert!(
                            active
                                .active_settings
                                .state::<currency_settings::State>()
                                .is_some()
                        );
                        assert_eq!(active.active_settings.index(), Some(0));
                        assert_eq!(active.rows[0].definition, staged);
                    }
                    let dismiss = active
                        .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                        .expect("Escape must dismiss Currency Settings help");
                    assert!(matches!(
                        dismiss.settings_event::<currency_settings::Event>(),
                        Some(currency_settings::Event::Help(
                            stdwidget_dialog::HelpEvent::Dismiss
                        ))
                    ));
                    assert!(matches!(active.update(dismiss), Outcome::None));

                    // Assert: help alone preserves invalid input and all validation
                    // state, the staged settings, and the uncommitted collection.
                    let Some(child) = active.active_settings.state::<currency_settings::State>()
                    else {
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
        let Some(child) = editor.active_settings.state::<currency_settings::State>() else {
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
                format!(
                    "{:?}",
                    escape.settings_event::<currency_settings::Event>().unwrap()
                ),
                if open {
                    "Help(Dismiss)"
                } else {
                    "Dialog(Cancel)"
                }
            );
        }
        let Some(child) = editor.active_settings.state::<currency_settings::State>() else {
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
                editor
                    .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                    .as_ref()
                    .and_then(Event::settings_event::<currency_settings::Event>)
            ),
            "Some(Dialog(Cancel))"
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
                editor
                    .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                    .as_ref()
                    .and_then(Event::settings_event::<currency_settings::Event>)
            ),
            "Some(Dialog(Cancel))"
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
        let Some(child) = editor.active_settings.state::<number_settings::State>() else {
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
                assert!(event.settings_event::<number_settings::Event>().is_some());
                assert!(matches!(active.update(event), Outcome::None));
                let Some(child) = active.active_settings.state::<number_settings::State>() else {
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
            assert!(escape.settings_event::<number_settings::Event>().is_some());
            assert!(matches!(active.update(escape), Outcome::None));

            // Assert help alone changed neither the draft nor staged settings.
            let Some(child) = active.active_settings.state::<number_settings::State>() else {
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
        let Some(child) = editor.active_settings.state::<number_settings::State>() else {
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
        let Some(child) = editor.active_settings.state::<number_settings::State>() else {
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
        let Some(child) = editor.active_settings.state::<integer_settings::State>() else {
            panic!("invalid Save must leave Integer Settings open");
        };
        // Snapshot the complete child, including draft, touched fields and errors.
        let before_help = format!("{child:?}");

        // Act: opening twice is idempotent; Escape dismisses help, not the child.
        for _ in 0..2 {
            let event = editor
                .key_event(&Key::Named(Named::F1), Modifiers::empty())
                .expect("F1 must reach active Integer Settings help");
            assert!(event.settings_event::<integer_settings::Event>().is_some());
            assert!(matches!(editor.update(event), Outcome::None));
            assert_eq!(editor.rows[0].definition, staged);
        }
        let escape = editor
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .expect("Escape must dismiss Integer Settings help");
        assert!(escape.settings_event::<integer_settings::Event>().is_some());
        assert!(matches!(editor.update(escape), Outcome::None));

        // Assert: help-only actions preserve validation, draft, and staged data.
        let Some(child) = editor.active_settings.state::<integer_settings::State>() else {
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
            assert!(matches!(&event, Event::Settings(_)));
            assert!(matches!(editor.update(event), Outcome::None));
        }
        let escape = editor
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .expect("Escape must dismiss Text Settings help");
        assert!(matches!(&escape, Event::Settings(_)));
        assert!(matches!(editor.update(escape), Outcome::None));

        // Assert: the dialog is still open, invalid input remains, and nothing was staged.
        assert!(matches!(
            editor.active_settings,
            SettingsDialog::Component(0, _)
        ));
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
    fn text_settings_stale_save_cannot_stage_a_reopened_dialog() {
        // Arrange: retain a mapped Save from the first opening of this same row.
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Summary").unwrap();
        definitions.set_text_settings(0, Some(1), Some(8)).unwrap();
        let original = definitions.clone();
        let mut editor = State::new(&definitions);
        editor.update(Event::OpenTypeSettings(0));
        let stale_save = editor
            .key_event(&Key::Named(Named::Enter), Modifiers::CTRL)
            .expect("the first Text opening must map Ctrl+Enter to Save");
        assert!(matches!(
            editor.update(Event::Cancel),
            Outcome::FocusName(0)
        ));
        editor.update(Event::OpenTypeSettings(0));
        assert!(matches!(
            editor.update(Event::TextSettings(text_settings::Event::Minimum(
                "3".into()
            ))),
            Outcome::None
        ));
        let unstaged = editor.rows[0].definition.clone();
        let fresh_save = editor
            .key_event(&Key::Named(Named::Enter), Modifiers::CTRL)
            .expect("the reopened Text dialog must map its own Save");

        // Act: a delayed event from the cancelled opening reaches the new one.
        let outcome = editor.update(stale_save);

        // Assert: ignore the stale Save without staging or closing the new draft.
        assert!(
            matches!(outcome, Outcome::None),
            "a Save from an earlier Text opening must be ignored"
        );
        assert_eq!(editor.rows[0].definition, unstaged);
        assert_eq!(definitions, original);
        assert!(matches!(editor.update(fresh_save), Outcome::FocusName(0)));
        let mut expected = unstaged;
        expected.kind = AttributeType::Text {
            min_length: Some(3),
            max_length: Some(8),
        };
        assert_eq!(editor.rows[0].definition, expected);
        assert_eq!(definitions, original);
    }

    #[test]
    fn stale_text_navigation_cannot_move_focus_in_reopened_dialog() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Summary").unwrap();
        let mut editor = State::new(&definitions);
        editor.update(Event::OpenTypeSettings(0));
        let stale = editor
            .key_event(&Key::Named(Named::Tab), Modifiers::empty())
            .unwrap();
        editor.update(Event::Cancel);
        editor.update(Event::OpenTypeSettings(0));
        assert!(matches!(editor.update(stale), Outcome::None));
        let fresh = editor
            .key_event(&Key::Named(Named::Tab), Modifiers::empty())
            .unwrap();
        assert!(matches!(
            editor.update(fresh),
            Outcome::MoveSettingsFocus(false)
        ));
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

    #[test]
    fn remaining_settings_kinds_route_tab_through_settings_envelope() {
        // Arrange each remaining configurable kind using the existing draft setup.
        let mut failures = Vec::new();
        let mut tested = 0;
        for kind in AttributeType::all() {
            let (name, has_help) = match &kind {
                AttributeType::Integer { .. } => ("Integer", true),
                AttributeType::YesNo => ("Boolean", false),
                AttributeType::Choice { .. } => ("Choice", true),
                AttributeType::Number { .. } => ("Number", true),
                AttributeType::Currency { .. } => ("Currency", true),
                AttributeType::Date { .. } => ("Date", true),
                _ => continue,
            };
            tested += 1;
            let mut definitions = AttributeDefinitions::default();
            definitions.insert_text(0, "Value").unwrap();
            let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
            draft.update(Event::Kind(0, kind));
            draft.update(Event::OpenTypeSettings(0));

            // Act and assert: Tab uses the shared envelope and moves child focus.
            match draft.key_event(&Key::Named(Named::Tab), Modifiers::empty()) {
                Some(event) => {
                    if !matches!(&event, Event::Settings(_)) {
                        failures.push(format!("{name}: Tab emitted {event:?}, not Settings"));
                    }
                    if !matches!(draft.update(event), Outcome::MoveSettingsFocus(false)) {
                        failures.push(format!("{name}: Tab did not move settings focus forward"));
                    }
                }
                None => failures.push(format!("{name}: Tab was not handled")),
            }

            // F1 remains enveloped for help-capable kinds and unhandled for Boolean.
            let help = draft.key_event(&Key::Named(Named::F1), Modifiers::empty());
            if has_help && !matches!(&help, Some(Event::Settings(_))) {
                failures.push(format!("{name}: F1 emitted {help:?}, not Settings"));
            } else if name == "Boolean" && help.is_some() {
                failures.push(format!("Boolean: F1 was unexpectedly handled: {help:?}"));
            }
            if let Some(help) = help {
                assert!(matches!(draft.update(help), Outcome::None));
                let dismiss = draft
                    .key_event(&Key::Named(Named::Escape), Modifiers::empty())
                    .unwrap();
                assert!(matches!(dismiss, Event::Settings(_)));
                assert!(matches!(draft.update(dismiss), Outcome::None));
            }
        }
        assert_eq!(tested, 6, "all six remaining kinds must be tested");
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn remaining_adapters_reject_stale_and_wrong_typed_events() {
        for kind in AttributeType::all().into_iter().filter(|kind| {
            !matches!(
                kind,
                AttributeType::Text { .. }
                    | AttributeType::Emoticon { .. }
                    | AttributeType::Hyperlink
            )
        }) {
            let mut definitions = AttributeDefinitions::default();
            definitions.insert_text(0, "Value").unwrap();
            let original = definitions.clone();
            let mut draft = State::with_locale(&definitions, NumberLocale::new("en-US"));
            draft.update(Event::Kind(0, kind));
            draft.update(Event::OpenTypeSettings(0));
            let stale_navigation = draft
                .key_event(&Key::Named(Named::Tab), Modifiers::empty())
                .unwrap();
            let stale_save = draft
                .key_event(&Key::Named(Named::Enter), Modifiers::CTRL)
                .unwrap();
            let staged = draft.rows[0].definition.clone();
            assert!(matches!(draft.update(Event::Cancel), Outcome::FocusName(0)));
            draft.update(Event::OpenTypeSettings(0));
            let SettingsDialog::Component(_, adapter) = &draft.active_settings else {
                panic!("every configurable kind must use the adapter");
            };
            let invalid = Event::Settings(SettingsMessage::new(
                adapter.opening(),
                text_settings::Event::Minimum("99".into()),
            ));
            assert!(matches!(draft.update(stale_navigation), Outcome::None));
            assert!(matches!(draft.update(stale_save), Outcome::None));
            assert!(matches!(draft.update(invalid), Outcome::None));
            // Test-only injection must use the identical checked downcast.
            assert!(matches!(
                draft.update(Event::TextSettings(text_settings::Event::Minimum(
                    "99".into()
                ))),
                Outcome::None
            ));
            assert_eq!(draft.rows[0].definition, staged);
            let fresh = draft
                .key_event(&Key::Named(Named::Tab), Modifiers::SHIFT)
                .unwrap();
            assert!(matches!(
                draft.update(fresh.clone()),
                Outcome::MoveSettingsFocus(true)
            ));
            assert!(matches!(draft.update(Event::Cancel), Outcome::FocusName(0)));
            assert!(matches!(draft.update(fresh), Outcome::None));
            assert_eq!(draft.rows[0].definition, staged);
            assert_eq!(definitions, original);
        }
    }
}
