//! Adapts the Boolean settings draft to a child settings dialog.

use crate::model::{BooleanSettings, BooleanSettingsDraft};
use crate::ui::components::stdwidget_dialog;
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
    MoveFocus(bool),
    Save,
    Cancel,
    Help(help::Event),
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: BooleanSettingsDraft,
    error: Option<String>,
    touched: bool,
    field_error: Option<String>,
    help: help::State,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    None,
    MoveFocus(bool),
    Save(BooleanSettings),
    Cancel,
    Help(help::Effect),
}

impl State {
    pub(crate) fn new(draft: BooleanSettingsDraft) -> Self {
        Self {
            draft,
            error: None,
            touched: false,
            field_error: None,
            help: help::State::default(),
        }
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Help(event) => return Outcome::Help(self.help.update(event)),
            Event::Default(value) => self.draft.default_value = value,
            Event::Blur => {
                self.touched = true;
                self.field_error = self.draft.validated().err();
            }
            Event::MoveFocus(reverse) => return Outcome::MoveFocus(reverse),
            Event::Save => {
                self.help.reset();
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
            Event::Cancel => {
                self.help.reset();
                return Outcome::Cancel;
            }
        }
        self.error = None;
        if self.touched {
            self.field_error = self.draft.validated().err();
        }
        Outcome::None
    }

    pub(crate) fn help_requested(&self) -> bool {
        self.help.is_requested()
    }

    /// Mounted in the outer modal's actual available viewport, not the Attributes stack.
    pub(crate) fn modal<Message: Clone + 'static, Renderer: iced::advanced::text::Renderer + 'static>(
        &self,
        parent: Element<'static, Message, iced::Theme, Renderer>,
        map: fn(Event) -> Message,
    ) -> Element<'static, Message, iced::Theme, Renderer> {
        let help_panel = self.help.is_requested().then(|| {
            help::panel(
                help::HELP_SCOPE,
                help::HELP_WIDTH,
                DIALOG_SETTINGS_HEIGHT,
                "Yes/No settings help",
                HELP_TEXT,
            ).map(Event::Help).map(map)
        });
        help::on_f1(
            help::compose(parent, self.view().map(map), help_panel, move |event| map(Event::Help(event))),
            map(Event::Help(help::Event::Request)),
        )
    }

    pub(crate) fn view<Renderer: iced::advanced::text::Renderer + 'static>(
        &self,
    ) -> Element<'static, Event, iced::Theme, Renderer> {
        let mut content = column![
            row![
                text("Yes/No settings").size(22).color(INK),
                Space::new().width(Fill),
                help::control().map(Event::Help),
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
            stdwidget_dialog::save_cancel(Event::Save, Event::Cancel),
        )
    }
}

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(stdwidget_dialog::BOOLEAN_SCOPE, reverse)
}

pub(crate) fn help_effect(effect: help::Effect) -> Task<Event> {
    match effect {
        help::Effect::None => Task::none(),
        help::Effect::ParentFocus(reverse) => iced::widget::operation::focus(help::ICON_ID)
            .chain(move_focus(reverse)),
        _ => help::effect(effect)
            .map(Event::Help)
            .chain(stdwidget_dialog::collect_blurs(stdwidget_dialog::BOOLEAN_SCOPE)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boolean_help_preserves_invalid_draft_and_save_closes_help() {
        use crate::ui::components::stdwidget_dialog_help as help;
        let mut state = State::new(BooleanSettingsDraft {
            default_value: "maybe".into(),
        });
        state.update(Event::Blur);
        let error = state.field_error.clone();
        state.update(Event::Help(help::Event::Request));
        assert!(state.help.is_requested());
        assert_eq!(state.field_error, error);
        state.update(Event::Help(help::Event::Close));
        assert!(!state.help.is_requested());
        assert_eq!(state.draft.default_value, "maybe");
        assert_eq!(state.field_error, error);
        state.update(Event::Help(help::Event::Request));
        state.update(Event::Save);
        assert!(!state.help.is_requested());
        assert_eq!(state.draft.default_value, "maybe");
        assert_eq!(state.field_error, error);
        state.update(Event::Default("1".into()));
        assert_eq!(state.field_error, None);
        assert!(matches!(state.update(Event::Save), Outcome::Save(_)));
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
    }

    #[test]
    fn invalid_save_preserves_the_draft() {
        let mut state = State::new(BooleanSettingsDraft {
            default_value: "invalid".into(),
        });
        assert_eq!(state.update(Event::Save), Outcome::None);
        assert_eq!(state.draft.default_value, "invalid");
        assert!(state.field_error.is_some());
        assert_eq!(state.error, state.field_error);
    }

    #[test]
    fn cancel_discards_the_child_outside_the_dialog_owner() {
        let mut state = State::new(BooleanSettingsDraft {
            default_value: "Yes".into(),
        });
        assert_eq!(state.update(Event::Cancel), Outcome::Cancel);
    }
}
