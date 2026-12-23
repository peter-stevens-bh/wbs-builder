//! Edits Text-specific settings for one complete attribute definition.
//!
//! The component clones the supplied definition and keeps all edits in a local
//! draft. Save returns a complete updated definition; Cancel returns no value.

use crate::model::{
    AttributeDefinition, AttributeDefinitionType, AttributeType, TextSettingsDraft, TextType,
};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogHandler, DialogOutcome};
use crate::ui::style::{DialogStyleExt, Style};
use iced::widget::{column, text};
use iced::{Element, Task};

pub(crate) const MINIMUM_INPUT_ID: &str = "text-settings-min";
const MAXIMUM_INPUT_ID: &str = "text-settings-max";
const DEFAULT_INPUT_ID: &str = "text-settings-default";

/// Local messages emitted by the Text settings view.
#[derive(Debug, Clone)]
pub(crate) enum Event {
    Minimum(String),
    Maximum(String),
    Default(String),
    Blur(Field),
    Dialog(DialogAction),
}

/// Editable Text fields used for error-indexing and focus recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Owned child-dialog state for one Text definition.
#[derive(Debug, Clone)]
pub(crate) struct State {
    definition: AttributeDefinition,
    draft: TextSettingsDraft,
    error: Option<String>,
    touched: [bool; 3],
    field_errors: [Option<String>; 3],
}

/// Terminal or continuing result of handling a Text settings event.
pub(crate) type Outcome = DialogOutcome<AttributeDefinition>;

impl DialogHandler for State {
    type Saved = AttributeDefinition;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        let settings = self.draft.validated()?;
        let mut definition = self.definition.clone();
        definition.kind = AttributeType::Text {
            min_length: settings.min_length,
            max_length: settings.max_length,
        };
        definition.default_value = settings.default_value;
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    const SCOPE: &str = "text-settings-dialog";

    /// Creates an isolated draft from a complete Text definition.
    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let AttributeType::Text {
            min_length,
            max_length,
        } = definition.kind
        else {
            panic!("Text editor requires a Text definition");
        };
        let mut text = TextType::default();
        text.load_settings(crate::model::TextSettings {
            min_length,
            max_length,
            default_value: definition.default_value.clone(),
        })
        .expect("Text editor requires a valid Text definition");
        Self::from_definition(definition, text.edit_settings())
    }

    fn from_definition(definition: AttributeDefinition, draft: TextSettingsDraft) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: [false; 3],
            field_errors: Default::default(),
        }
    }

    #[cfg(test)]
    fn new_draft(draft: TextSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }

    fn refresh_field_errors(&mut self) {
        let candidate = |min: &str, max: &str, default_value: &str| TextSettingsDraft {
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
                errors[Field::Minimum.index()] = Some(error.clone());
                errors[Field::Maximum.index()] = Some(error);
            } else if errors[Field::Default.index()].is_none() {
                errors[Field::Default.index()] = self.draft.validated().err();
            }
        }
        for (index, error) in errors.into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    /// Applies a local field or dialog action.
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
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        self.refresh_field_errors();
        Outcome::None
    }

    /// Builds the Text settings view.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        column![text("Text settings").dialog_title()]
            .dialog_help([
                "Minimum and Maximum are optional non-negative whole numbers.",
                "Enter/Tab moves through fields; Ctrl+Enter saves; Escape cancels.",
                "Save stages these settings; save Attributes to apply them.",
            ])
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
            .dialog_error_message(self.error.as_deref())
            .into_save_cancel_panel(
                Self::SCOPE,
                Style::DIALOG_SETTINGS_WIDTH,
                Style::DIALOG_SETTINGS_HEIGHT,
                Event::Dialog,
            )
    }
}

/// Moves focus among Text settings fields.
pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(State::SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_drafts_are_revalidated_without_losing_input() {
        let mut state = State::new_draft(TextSettingsDraft {
            min: "bad".into(),
            ..Default::default()
        });
        state.update(Event::Blur(Field::Minimum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        assert_eq!(state.draft.min, "bad");
        state.update(Event::Minimum("3".into()));
        state.update(Event::Maximum("5".into()));
        state.update(Event::Default("x".into()));
        state.update(Event::Blur(Field::Default));
        assert!(state.field_errors[Field::Default.index()].is_some());
        state.update(Event::Default("Good".into()));
        assert!(state.field_errors.iter().all(Option::is_none));
    }

    #[test]
    fn inverted_bounds_are_reported_on_both_fields() {
        let mut state = State::new_draft(TextSettingsDraft {
            min: "5".into(),
            max: "3".into(),
            ..Default::default()
        });
        state.update(Event::Blur(Field::Minimum));
        state.update(Event::Blur(Field::Maximum));
        assert!(state.field_errors[Field::Minimum.index()].is_some());
        assert!(state.field_errors[Field::Maximum.index()].is_some());
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
    }

    #[test]
    fn valid_save_returns_complete_definition_and_cancel_returns_none() {
        let definition = AttributeDefinition::text("Summary".into());
        let mut state = State::new(definition.clone());
        state.update(Event::Minimum("3".into()));
        state.update(Event::Maximum("5".into()));
        state.update(Event::Default("Good".into()));
        let Outcome::Save(saved) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid settings should save");
        };
        assert_eq!(saved.id, definition.id);
        assert_eq!(saved.name, definition.name);
        assert_eq!(saved.visible, definition.visible);
        assert_eq!(saved.default_value, "Good");
        assert!(matches!(
            saved.kind,
            AttributeType::Text {
                min_length: Some(3),
                max_length: Some(5)
            }
        ));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Cancel)),
            Outcome::Cancel
        ));
    }
}
