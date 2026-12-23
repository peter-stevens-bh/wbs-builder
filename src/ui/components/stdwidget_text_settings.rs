//! Edits Text-specific settings for one complete attribute definition.
//!
//! The component clones the supplied definition and keeps all edits in a local
//! draft. Save returns a complete updated definition; Cancel returns no value.

use crate::model::{AttributeDefinition, AttributeType, TextSettingsDraft};
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_dialog::{DialogAction, DialogHandler, DialogOutcome};
use crate::ui::style::{DialogStyleExt, Style};
use iced::widget::{column, text};
use iced::{Element, Task};

pub(crate) const MINIMUM_INPUT_ID: &str = "text-settings-min";
const MAXIMUM_INPUT_ID: &str = "text-settings-max";

/// Local messages emitted by the Text settings view.
#[derive(Debug, Clone)]
pub(crate) enum Event {
    Minimum(String),
    Maximum(String),
    Blur(Field),
    Dialog(DialogAction),
}

/// Editable Text fields used for error-indexing and focus recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Minimum,
    Maximum,
}

impl Field {
    fn index(self) -> usize {
        match self {
            Self::Minimum => 0,
            Self::Maximum => 1,
        }
    }
}

/// Owned child-dialog state for one Text definition.
#[derive(Debug, Clone)]
pub(crate) struct State {
    definition: AttributeDefinition,
    draft: TextSettingsDraft,
    error: Option<String>,
    touched: [bool; 2],
    field_errors: [Option<String>; 2],
}

/// Terminal or continuing result of handling a Text settings event.
///
/// Save contains the complete updated definition. Cancel contains no value.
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
        definition.default_value.clear();
        Ok(definition)
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    const SCOPE: &str = "text-settings-dialog";

    /// Creates an isolated draft from a complete Text definition.
    ///
    /// The definition is cloned and is not mutated before a successful Save.
    pub(crate) fn new(definition: AttributeDefinition) -> Self {
        let AttributeType::Text {
            min_length,
            max_length,
        } = definition.kind
        else {
            panic!("Text editor requires a Text definition");
        };
        let draft = TextSettingsDraft {
            min: min_length
                .map(|value| value.to_string())
                .unwrap_or_default(),
            max: max_length
                .map(|value| value.to_string())
                .unwrap_or_default(),
        };
        Self::from_definition(definition, draft)
    }

    fn from_definition(definition: AttributeDefinition, draft: TextSettingsDraft) -> Self {
        Self {
            definition,
            draft,
            error: None,
            touched: [false; 2],
            field_errors: Default::default(),
        }
    }

    #[cfg(test)]
    fn new_draft(draft: TextSettingsDraft) -> Self {
        Self::from_definition(AttributeDefinition::text(String::new()), draft)
    }

    fn refresh_field_errors(&mut self) {
        let candidate = |min: &str, max: &str| TextSettingsDraft {
            min: min.into(),
            max: max.into(),
        };
        let mut errors = [
            candidate(&self.draft.min, "").validated().err(),
            candidate("", &self.draft.max).validated().err(),
        ];
        if errors[0].is_none() && errors[1].is_none() {
            if let Err(error) = candidate(&self.draft.min, &self.draft.max).validated() {
                errors[Field::Minimum.index()] = Some(error.clone());
                errors[Field::Maximum.index()] = Some(error);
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
                "Lengths count Unicode scalar values.",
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
    fn blank_zero_and_equal_bounds_are_valid() {
        for draft in [
            TextSettingsDraft::default(),
            TextSettingsDraft {
                min: "0".into(),
                max: "0".into(),
            },
            TextSettingsDraft {
                min: "4".into(),
                max: "4".into(),
            },
        ] {
            let mut state = State::new_draft(draft);
            assert!(matches!(
                state.update(Event::Dialog(DialogAction::Save)),
                Outcome::Save(_)
            ));
        }
    }

    #[test]
    fn length_above_product_limit_is_rejected() {
        let mut state = State::new_draft(TextSettingsDraft {
            max: "161".into(),
            ..Default::default()
        });
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            Outcome::None
        ));
        state.update(Event::Blur(Field::Maximum));
        assert!(
            state.field_errors[Field::Maximum.index()]
                .as_deref()
                .is_some_and(|error| error.contains("160"))
        );
    }

    #[test]
    fn legacy_definition_above_limit_opens_as_editable_invalid_draft() {
        let mut definition = AttributeDefinition::text("Legacy".into());
        definition.kind = AttributeType::Text {
            min_length: Some(161),
            max_length: Some(200),
        };

        let state = State::new(definition);

        assert_eq!(state.draft.min, "161");
        assert_eq!(state.draft.max, "200");
    }

    #[test]
    fn valid_save_returns_complete_definition_and_cancel_returns_none() {
        let mut definition = AttributeDefinition::text("Summary".into());
        definition.default_value = "Legacy".into();
        let mut state = State::new(definition.clone());
        state.update(Event::Minimum("3".into()));
        state.update(Event::Maximum("5".into()));
        let Outcome::Save(saved) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid settings should save");
        };
        assert_eq!(saved.id, definition.id);
        assert_eq!(saved.name, definition.name);
        assert_eq!(saved.visible, definition.visible);
        assert!(saved.default_value.is_empty());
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
