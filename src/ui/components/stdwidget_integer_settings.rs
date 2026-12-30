//! Adapts the integer settings draft to a child settings dialog.

use crate::model::{AttributeDefinition, AttributeType, IntegerSettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::{
    DialogAction, DialogHandler, DialogHelp, DialogOutcome, HelpContent, HelpEvent,
};
use crate::ui::style::{DialogStyleExt, Style};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::column;
use iced::{Element, Task};

pub(crate) const MINIMUM_INPUT_ID: &str = "integer-settings-min";
const MAXIMUM_INPUT_ID: &str = "integer-settings-max";
const DEFAULT_INPUT_ID: &str = "integer-settings-default";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Minimum(String),
    Maximum(String),
    Default(String),
    Blur(Field),
    Help(HelpEvent),
    Dialog(DialogAction),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Field {
    Minimum,
    Maximum,
    Default,
}

impl Field {
    fn index(self) -> usize {
        match self {
            Self::Minimum => 0,
            Self::Maximum => 1,
            Self::Default => 2,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    definition: AttributeDefinition,
    draft: IntegerSettingsDraft,
    error: Option<String>,
    touched: [bool; 3],
    field_errors: [Option<String>; 3],
    help_open: bool,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let settings = self.draft.validated()?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Integer {
            min: settings.min,
            max: settings.max,
        };
        definition.default_value = settings.default_value;
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    const SCOPE: &str = "integer-settings-dialog";

    /// Creates a dialog around an independent integer settings draft.
    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let AttributeType::Integer { min, max } = definition.kind else {
            panic!("Integer editor requires an Integer definition");
        };
        let draft = IntegerSettingsDraft {
            min: min.map(|value| value.to_string()).unwrap_or_default(),
            max: max.map(|value| value.to_string()).unwrap_or_default(),
            default_value: definition.default_value.clone(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(definition: AttributeDefinition, draft: IntegerSettingsDraft) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: [false; 3],
            field_errors: Default::default(),
            help_open: false,
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: IntegerSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }

    fn refresh_field_errors(&mut self) {
        let candidate = |min: &str, max: &str, default_value: &str| IntegerSettingsDraft {
            min: min.into(),
            max: max.into(),
            default_value: default_value.into(),
        };
        let mut errors = [
            candidate(&self.draft.min, "", "").validated().err(),
            candidate("", &self.draft.max, "").validated().err(),
            candidate("", "", &self.draft.default_value)
                .validated()
                .err(),
        ];
        if errors[0].is_none() && errors[1].is_none() {
            if let Err(error) = candidate(&self.draft.min, &self.draft.max, "").validated() {
                errors[0] = Some(error.clone());
                errors[1] = Some(error);
            } else if errors[2].is_none() {
                errors[2] = self.draft.validated().err();
            }
        }
        for (index, error) in errors.into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    fn help_content() -> Option<HelpContent> {
        Some(HelpContent::new(
            "Help: Integer Settings",
            [
                "Bounds are inclusive; leave them empty for no limit.",
                "Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        ))
    }

    /// Routes keyboard actions for the active integer settings dialog.
    pub(crate) fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        match key.as_ref() {
            Key::Named(Named::F1) if Self::help_content().is_some() => {
                Some(Event::Help(HelpEvent::Open))
            }
            Key::Named(Named::Escape) if self.help_open => Some(Event::Help(HelpEvent::Dismiss)),
            Key::Named(Named::Escape) => Some(Event::Dialog(DialogAction::Cancel)),
            Key::Named(Named::Enter) if modifiers.control() => {
                Some(Event::Dialog(DialogAction::Save))
            }
            _ => stdwidget_dialog::navigation_direction(key, modifiers)
                .map(|reverse| Event::Dialog(DialogAction::MoveFocus(reverse))),
        }
    }

    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Minimum(value) => self.draft.min = value,
            Event::Maximum(value) => self.draft.max = value,
            Event::Default(value) => self.draft.default_value = value,
            Event::Blur(field) => {
                self.touched[field.index()] = true;
                self.refresh_field_errors();
                return Outcome::None;
            }
            Event::Help(event) => {
                match event {
                    HelpEvent::Toggle => self.help_open = !self.help_open,
                    HelpEvent::Open => self.help_open = true,
                    HelpEvent::Dismiss => self.help_open = false,
                }
                return Outcome::None;
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    /// Builds the integer settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let content = column![]
            .push(stdwidget_dialog::text_field(
                "Minimum",
                "",
                &self.draft.min,
                MINIMUM_INPUT_ID,
                Event::Minimum,
                Event::Blur(Field::Minimum),
                self.field_errors[Field::Minimum.index()].as_deref(),
            ))
            .push(stdwidget_dialog::text_field(
                "Maximum",
                "",
                &self.draft.max,
                MAXIMUM_INPUT_ID,
                Event::Maximum,
                Event::Blur(Field::Maximum),
                self.field_errors[Field::Maximum.index()].as_deref(),
            ))
            .push(stdwidget_dialog::text_field(
                "Default",
                "",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Event::Blur(Field::Default),
                self.field_errors[Field::Default.index()].as_deref(),
            ))
            .spacing_field()
            .dialog_error_message(self.error.as_deref());
        stdwidget_dialog::panel_with_help(
            Self::SCOPE,
            Style::DIALOG_SETTINGS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            "Integer settings",
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
            Self::help_content()
                .map(|content| DialogHelp::new(content, self.help_open, Event::Help)),
        )
    }
}

/// Moves focus among dialog fields without entering the parent dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_content_is_supplied_and_initially_closed() {
        let state = State::new_draft(IntegerSettingsDraft::default());
        let content = State::help_content().expect("Integer settings provide help");
        assert_eq!(content.accessible_name, "Help: Integer Settings");
        assert_eq!(
            content.lines,
            [
                "Bounds are inclusive; leave them empty for no limit.",
                "Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ]
        );
        assert!(!state.help_open);
    }

    #[test]
    fn help_events_preserve_invalid_draft_and_validation() {
        let mut state = State::new_draft(IntegerSettingsDraft {
            min: "bad".into(),
            max: "8".into(),
            default_value: "3".into(),
        });
        state.update(Event::Blur(Field::Minimum));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        let error = state.error.clone();
        let touched = state.touched;
        let field_errors = state.field_errors.clone();
        for (event, open) in [
            (HelpEvent::Toggle, true),
            (HelpEvent::Toggle, false),
            (HelpEvent::Open, true),
            (HelpEvent::Dismiss, false),
        ] {
            assert!(matches!(state.update(Event::Help(event)), Outcome::None));
            assert_eq!(state.help_open, open);
            assert_eq!(state.draft.min, "bad");
            assert_eq!(state.draft.max, "8");
            assert_eq!(state.draft.default_value, "3");
            assert_eq!(state.error, error);
            assert_eq!(state.touched, touched);
            assert_eq!(state.field_errors, field_errors);
        }
        state.update(Event::Minimum("2".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::Save(_)
        ));
    }

    #[test]
    fn blur_reports_invalid_values_and_revalidates_dependent_fields() {
        let mut state = State::new_draft(IntegerSettingsDraft::default());
        state.update(Event::Minimum("bad".into()));
        assert!(state.field_errors[Field::Minimum.index()].is_none());
        state.update(Event::Blur(Field::Minimum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        state.update(Event::Minimum("5".into()));
        state.update(Event::Maximum("4".into()));
        state.update(Event::Blur(Field::Maximum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        assert!(state.field_errors[Field::Maximum.index()].is_some());
        state.update(Event::Maximum("8".into()));
        assert!(state.field_errors.iter().all(Option::is_none));
        state.update(Event::Default("9".into()));
        state.update(Event::Blur(Field::Default));
        assert!(state.field_errors[Field::Default.index()].is_some());
        state.update(Event::Maximum("10".into()));
        assert!(state.field_errors[Field::Default.index()].is_none());
    }

    #[test]
    fn saving_untouched_invalid_default_highlights_it_without_discarding_the_draft() {
        let mut state = State::new_draft(IntegerSettingsDraft {
            default_value: "9223372036854775808".into(),
            ..IntegerSettingsDraft::default()
        });
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        assert!(state.field_errors[Field::Default.index()].is_some());
        assert_eq!(state.draft.default_value, "9223372036854775808");
    }
}
