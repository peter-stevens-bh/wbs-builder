//! Adapts the Boolean settings draft to a child settings dialog.

use crate::model::{BooleanSettings, BooleanSettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::style::{DIALOG_FIELD_SPACING, DIALOG_SETTINGS_HEIGHT, DIALOG_SETTINGS_WIDTH, INK};
use iced::widget::{column, text};
use iced::{Element, Task, color};

pub(crate) const DEFAULT_INPUT_ID: &str = "boolean-settings-default";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HelpPhase {
    Closed,
    Checking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// The measured help view will construct these events in the next slice.
#[allow(dead_code)]
pub(crate) enum HelpEvent {
    Request,
    Close,
}

#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestSnapshot {
    pub(crate) phase: HelpPhase,
    pub(crate) default_value: String,
    pub(crate) error: Option<String>,
    pub(crate) touched: bool,
    pub(crate) field_error: Option<String>,
}

fn instructional_copy() -> [&'static str; 2] {
    [
        "Use Yes, No, true, false, 1, or 0; leave empty for no default.",
        "Save stages these settings; save Attributes to apply them. Escape cancels.",
    ]
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    // Not emitted by a widget until the measured help view is integrated.
    #[allow(dead_code)]
    Help(HelpEvent),
    Default(String),
    Blur,
    MoveFocus(bool),
    Save,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: BooleanSettingsDraft,
    error: Option<String>,
    touched: bool,
    field_error: Option<String>,
    help_phase: HelpPhase,
}

pub(crate) enum Outcome {
    None,
    MoveFocus(bool),
    Save(BooleanSettings),
    Cancel,
}

impl State {
    /// Creates a dialog around an independent Boolean settings draft.
    pub(crate) fn new(draft: BooleanSettingsDraft) -> Self {
        Self {
            draft,
            error: None,
            touched: false,
            field_error: None,
            help_phase: HelpPhase::Closed,
        }
    }

    #[cfg(test)]
    pub(crate) fn test_snapshot(&self) -> TestSnapshot {
        TestSnapshot {
            phase: self.help_phase,
            default_value: self.draft.default_value.clone(),
            error: self.error.clone(),
            touched: self.touched,
            field_error: self.field_error.clone(),
        }
    }

    /// Updates the draft and returns a validated save or cancellation outcome.
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Help(event) => {
                self.help_phase = match event {
                    HelpEvent::Request => HelpPhase::Checking,
                    HelpEvent::Close => HelpPhase::Closed,
                };
                return Outcome::None;
            }
            Event::Default(value) => self.draft.default_value = value,
            Event::Blur => {
                self.touched = true;
                self.field_error = self.draft.validated().err();
                return Outcome::None;
            }
            Event::MoveFocus(reverse) => return Outcome::MoveFocus(reverse),
            Event::Save => {
                self.help_phase = HelpPhase::Closed;
                self.touched = true;
                self.field_error = self.draft.validated().err();
                match self.draft.validated() {
                    Ok(settings) => return Outcome::Save(settings),
                    Err(error) => {
                        self.error = Some(error);
                        return Outcome::None;
                    }
                }
            }
            Event::Cancel => return Outcome::Cancel,
        }
        self.error = None;
        if self.touched {
            self.field_error = self.draft.validated().err();
        }
        Outcome::None
    }

    /// Builds the Boolean settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let [default_instructions, save_instructions] = instructional_copy();
        let mut content = column![
            text("Yes/No settings").size(22).color(INK),
            text(default_instructions).size(13).color(INK),
            text(save_instructions).size(13).color(INK),
            stdwidget_dialog::text_field(
                "Default",
                "",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Event::Blur,
                self.field_error.as_deref(),
            ),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }

        stdwidget_dialog::panel(
            stdwidget_dialog::BOOLEAN_SCOPE,
            DIALOG_SETTINGS_WIDTH,
            DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(Event::Save, Event::Cancel),
        )
    }
}

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::BOOLEAN_SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instructional_copy_preserves_existing_text_and_order() {
        assert_eq!(
            instructional_copy(),
            [
                "Use Yes, No, true, false, 1, or 0; leave empty for no default.",
                "Save stages these settings; save Attributes to apply them. Escape cancels.",
            ]
        );
    }

    #[test]
    fn default_is_validated_on_blur_and_revalidated_after_editing() {
        let mut state = State::new(BooleanSettingsDraft {
            default_value: "maybe".into(),
        });
        assert!(state.field_error.is_none());
        state.update(Event::Blur);
        assert!(state.field_error.is_some());
        state.update(Event::Default("yes".into()));
        assert!(state.field_error.is_none());
        let Outcome::Save(settings) = state.update(Event::Save) else {
            panic!("valid default should save");
        };
        assert_eq!(settings.default_value, "Yes");
        state.update(Event::Default("invalid".into()));
        assert!(matches!(state.update(Event::Save), Outcome::None));
        assert!(state.field_error.is_some());
    }

    #[test]
    fn help_request_and_close_preserve_invalid_dialog_state() {
        let mut state = State::new(BooleanSettingsDraft {
            default_value: "not a Yes/No value".into(),
        });
        state.update(Event::Blur);
        state.update(Event::Save);

        let before = state.test_snapshot();
        assert!(before.touched);
        assert!(before.error.is_some());
        assert!(before.field_error.is_some());

        assert!(matches!(
            state.update(Event::Help(HelpEvent::Request)),
            Outcome::None
        ));
        assert_eq!(state.help_phase, HelpPhase::Checking);
        let mut checking = before.clone();
        checking.phase = HelpPhase::Checking;
        assert_eq!(state.test_snapshot(), checking);

        assert!(matches!(
            state.update(Event::Help(HelpEvent::Close)),
            Outcome::None
        ));
        assert_eq!(state.help_phase, HelpPhase::Closed);
        let mut closed = before;
        closed.phase = HelpPhase::Closed;
        assert_eq!(state.test_snapshot(), closed);
    }

    #[test]
    fn invalid_save_closes_requested_help_and_preserves_draft_and_errors() {
        let mut state = State::new(BooleanSettingsDraft {
            default_value: "not a Yes/No value".into(),
        });
        assert!(matches!(state.update(Event::Blur), Outcome::None));
        assert!(matches!(state.update(Event::Save), Outcome::None));

        let before = state.test_snapshot();
        assert_eq!(before.default_value, "not a Yes/No value");
        assert!(before.touched);
        assert!(before.error.is_some());
        assert!(before.field_error.is_some());
        assert!(matches!(
            state.update(Event::Help(HelpEvent::Request)),
            Outcome::None
        ));
        assert_eq!(state.test_snapshot().phase, HelpPhase::Checking);

        assert!(matches!(state.update(Event::Save), Outcome::None));
        let after = state.test_snapshot();
        assert_eq!(after.default_value, before.default_value);
        assert_eq!(after.touched, before.touched);
        assert_eq!(after.error, before.error);
        assert_eq!(after.field_error, before.field_error);
        assert_eq!(after.phase, HelpPhase::Closed);
    }

    #[test]
    fn save_closes_help_for_untouched_invalid_and_corrected_valid_draft() {
        let mut state = State::new(BooleanSettingsDraft {
            default_value: "maybe".into(),
        });
        state.update(Event::Help(HelpEvent::Request));
        assert!(matches!(state.update(Event::Save), Outcome::None));
        let invalid = state.test_snapshot();
        assert_eq!(invalid.phase, HelpPhase::Closed);
        assert_eq!(invalid.default_value, "maybe");
        assert!(invalid.touched);
        assert_eq!(invalid.error, state.draft.validated().err());
        assert_eq!(invalid.field_error, invalid.error);
        assert!(invalid.error.is_some());

        state.update(Event::Default("true".into()));
        state.update(Event::Help(HelpEvent::Request));
        let Outcome::Save(settings) = state.update(Event::Save) else {
            panic!("corrected default should save");
        };
        assert_eq!(settings.default_value, "Yes");
        let valid = state.test_snapshot();
        assert_eq!(valid.phase, HelpPhase::Closed);
        assert_eq!(valid.default_value, "true");
        assert!(valid.touched);
        assert!(valid.error.is_none());
        assert!(valid.field_error.is_none());
    }
}
