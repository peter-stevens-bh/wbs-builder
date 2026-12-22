//! Adapts the Boolean settings draft to a child settings dialog.


use crate::model::{AttributeDefinition, AttributeType, BooleanSettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogHandler, DialogOutcome};
use crate::ui::style::{DialogStyleExt, Style};
use iced::widget::{Space, column, row, text};
use iced::{Element, Fill, Task};

pub(crate) const DEFAULT_INPUT_ID: &str = "boolean-settings-default";
const HELP_TEXT: &str = "Use Yes, No, true, false, 1, or 0; leave empty for no default.\n\nSave stages these settings; save Attributes to apply them. Escape cancels.";

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Default(String),
    Blur,
    Dialog(DialogAction),
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    definition: AttributeDefinition,
    draft: BooleanSettingsDraft,
    error: Option<String>,
    touched: bool,
    field_error: Option<String>,
}

pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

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
    const SCOPE: &str = "boolean-settings-dialog";

    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let draft = BooleanSettingsDraft {
            default_value: definition.default_value.clone(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(
        definition: AttributeDefinition,
        draft: BooleanSettingsDraft,
    ) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: false,
            field_error: None
        }
    }

    #[cfg(test)]
    pub(crate) fn new_draft(draft: BooleanSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }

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


    /// Mounted in the outer modal's actual available viewport, not the Attributes stack.


    pub(crate) fn view<Renderer: iced::advanced::text::Renderer + 'static>(
        &self,
    ) -> Element<'static, Event, iced::Theme, Renderer> {
        let content = column![
            row![
                text("Yes/No settings").dialog_title(),
                Space::new().width(Fill)
            ],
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
        .spacing_field();
        content
            .dialog_error_message(self.error.as_deref())
            .into_save_cancel_panel(
            Self::SCOPE,
            Style::DIALOG_SETTINGS_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            Event::Dialog,
        )
    }
}

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}


#[cfg(test)]
mod tests {
    use super::*;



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
