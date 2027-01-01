//! Handles Boolean settings events and validation.

use super::{Event, Outcome, State};
use crate::model::{AttributeDefinition, AttributeType};
use crate::ui::components::stdwidget_dialog::DialogHandler;

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched = true;
        self.field_error = self.draft.validated().err();
        let settings = self.draft.validated()?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::YesNo;
        definition.default_value = settings.default_value;
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Default(value) => self.draft.default_value = value,
            Event::Blur => {
                self.touched = true;
                self.field_error = self.draft.validated().err();
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        if self.touched {
            self.field_error = self.draft.validated().err();
        }
        Outcome::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BooleanSettingsDraft;
    use crate::ui::components::stdwidget_dialog::DialogAction;

    #[test]
    fn default_is_validated_on_blur_and_revalidated_after_editing() {
        let mut state = State::new_draft(BooleanSettingsDraft {
            default_value: "maybe".into(),
        });
        assert!(state.field_error.is_none());
        state.update(Event::Blur);
        assert!(state.field_error.is_some());
        state.update(Event::Default("yes".into()));
        assert!(state.field_error.is_none());
        let Outcome::Save(settings) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid default should save");
        };
        assert_eq!(settings.default_value, "Yes");
    }

    #[test]
    fn invalid_save_preserves_the_draft() {
        let mut state = State::new_draft(BooleanSettingsDraft {
            default_value: "invalid".into(),
        });
        assert_eq!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        );
        assert_eq!(state.draft.default_value, "invalid");
        assert!(state.field_error.is_some());
        assert_eq!(state.error, state.field_error);
    }

    #[test]
    fn cancel_discards_the_child_outside_the_dialog_owner() {
        let mut state = State::new_draft(BooleanSettingsDraft {
            default_value: "Yes".into(),
        });
        assert_eq!(
            state.update(Event::Dialog(DialogAction::Cancel)),
            Outcome::Cancel
        );
    }
}
