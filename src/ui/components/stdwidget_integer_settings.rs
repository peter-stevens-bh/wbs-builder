//! Adapts the integer settings draft to a child settings dialog.

use crate::model::{IntegerSettings, IntegerSettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::DialogAction;
use crate::ui::style::{DIALOG_FIELD_SPACING, DIALOG_SETTINGS_HEIGHT, DIALOG_SETTINGS_WIDTH, INK};
use iced::widget::{column, text};
use iced::{Element, Task, color};

pub(crate) const MINIMUM_INPUT_ID: &str = "integer-settings-min";
const MAXIMUM_INPUT_ID: &str = "integer-settings-max";
const DEFAULT_INPUT_ID: &str = "integer-settings-default";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Minimum(String),
    Maximum(String),
    Default(String),
    Blur(Field),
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
    draft: IntegerSettingsDraft,
    error: Option<String>,
    touched: [bool; 3],
    field_errors: [Option<String>; 3],
}

pub(crate) enum Outcome {
    None,
    MoveFocus(bool),
    Save(IntegerSettings),
    Cancel,
}

impl State {
    /// Creates a dialog around an independent integer settings draft.
    pub(crate) fn new(draft: IntegerSettingsDraft) -> Self {
        Self {
            draft,
            error: None,
            touched: [false; 3],
            field_errors: Default::default(),
        }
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
            Event::Dialog(DialogAction::MoveFocus(reverse)) => return Outcome::MoveFocus(reverse),
            Event::Dialog(DialogAction::Save) => {
                self.touched.fill(true);
                self.refresh_field_errors();
                match self.draft.validated() {
                    Ok(settings) => return Outcome::Save(settings),
                    Err(error) => {
                        self.error = Some(error);
                        return Outcome::None;
                    }
                }
            }
            Event::Dialog(DialogAction::Cancel) => return Outcome::Cancel,
        }
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    /// Builds the integer settings dialog and emits its local events.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        let mut content = column![
            text("Integer settings").size(22).color(INK),
            text("Bounds are inclusive; leave them empty for no limit.")
                .size(13)
                .color(INK),
            text("Enter, Up/Down or Tab moves between fields; Ctrl+Enter saves; Escape cancels.")
                .size(13)
                .color(INK),
            text("Save stages these settings; save Attributes to apply them.")
                .size(13)
                .color(INK),
            stdwidget_dialog::text_field(
                "Minimum",
                "",
                &self.draft.min,
                MINIMUM_INPUT_ID,
                Event::Minimum,
                Event::Blur(Field::Minimum),
                self.field_errors[Field::Minimum.index()].as_deref()
            ),
            stdwidget_dialog::text_field(
                "Maximum",
                "",
                &self.draft.max,
                MAXIMUM_INPUT_ID,
                Event::Maximum,
                Event::Blur(Field::Maximum),
                self.field_errors[Field::Maximum.index()].as_deref()
            ),
            stdwidget_dialog::text_field(
                "Default",
                "",
                &self.draft.default_value,
                DEFAULT_INPUT_ID,
                Event::Default,
                Event::Blur(Field::Default),
                self.field_errors[Field::Default.index()].as_deref()
            ),
        ]
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }

        stdwidget_dialog::panel(
            stdwidget_dialog::INTEGER_SCOPE,
            DIALOG_SETTINGS_WIDTH,
            DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(
                Event::Dialog(DialogAction::Save),
                Event::Dialog(DialogAction::Cancel),
            ),
        )
    }
}

/// Moves focus among dialog fields without entering the parent dialog.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::INTEGER_SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_reports_invalid_values_and_revalidates_dependent_fields() {
        let mut state = State::new(IntegerSettingsDraft::default());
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
        let mut state = State::new(IntegerSettingsDraft {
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
