//! Adapts the Boolean settings draft to a child settings dialog.

use crate::model::{BooleanSettings, BooleanSettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::DialogAction;
use crate::ui::components::stdwidget_dialog_help as help;
use crate::ui::style::{DIALOG_FIELD_SPACING, DIALOG_SETTINGS_HEIGHT, DIALOG_SETTINGS_WIDTH, INK};
use iced::widget::{Space, column, row, text};
use iced::{Element, Fill, Task, color};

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
    draft: BooleanSettingsDraft,
    error: Option<String>,
    touched: bool,
    field_error: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    None,
    MoveFocus(bool),
    Save(BooleanSettings),
    Cancel
}

impl State {
    pub(crate) fn new(draft: BooleanSettingsDraft) -> Self {
        Self {
            draft,
            error: None,
            touched: false,
            field_error: None
        }
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {

            Event::Default(value) => self.draft.default_value = value,
            Event::Blur => {
                self.touched = true;
                self.field_error = self.draft.validated().err();
            }
            Event::Dialog(DialogAction::MoveFocus(reverse)) => return Outcome::MoveFocus(reverse),
            Event::Dialog(DialogAction::Save) => {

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
            Event::Dialog(DialogAction::Cancel) => {

                return Outcome::Cancel;
            }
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
        let mut content = column![
            row![
                text("Yes/No settings").size(22).color(INK),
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
        .spacing(DIALOG_FIELD_SPACING);
        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }

        stdwidget_dialog::panel(
            stdwidget_dialog::BOOLEAN_SCOPE,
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

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::BOOLEAN_SCOPE, reverse)
}


#[cfg(test)]
mod tests {
    use super::*;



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
        let Outcome::Save(settings) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid default should save");
        };
        assert_eq!(settings.default_value, "Yes");
    }

    #[test]
    fn invalid_save_preserves_the_draft() {
        let mut state = State::new(BooleanSettingsDraft {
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
        let mut state = State::new(BooleanSettingsDraft {
            default_value: "Yes".into(),
        });
        assert_eq!(
            state.update(Event::Dialog(DialogAction::Cancel)),
            Outcome::Cancel
        );
    }
}
