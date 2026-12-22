//! Extensible child-settings dialog template for Iced 0.14.
//!
//! COPY AND CUSTOMIZE: TemplateSettings, TemplateSettingsDraft, `first`, and
//! TEMPLATE_SCOPE are placeholders, not existing application definitions.
//! The template deliberately keeps widget construction and field validation
//! local, while standardizing touched/error handling and dialog outcomes.

use crate::model::{TemplateSettings, TemplateSettingsDraft}; // CUSTOMIZE
use crate::ui::components::stdwidget_dialog::{self, DialogAction, DialogHandler, DialogOutcome};
use crate::ui::style::{DIALOG_FIELD_SPACING, DIALOG_SETTINGS_HEIGHT, DIALOG_SETTINGS_WIDTH, INK};
use iced::widget::{column, text};
use iced::{Element, Task, color};

pub(crate) const FIRST_INPUT_ID: &str = "template-settings-first"; // CUSTOMIZE

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    First, // CUSTOMIZE: add one variant per field
}

impl Field {
    // The single source of truth for the number and ordering of fields.
    const ALL: &'static [Self] = &[Self::First]; // CUSTOMIZE alongside variants

    fn index(self) -> usize {
        Self::ALL.iter().position(|field| *field == self)
            .expect("every Field variant must appear in Field::ALL")
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    FirstChanged(String), // CUSTOMIZE: add typed events for other widgets
    Blur(Field),
    Dialog(DialogAction),
}

#[derive(Debug, Clone)]
pub(crate) struct State {
    draft: TemplateSettingsDraft,
    error: Option<String>,
    touched: Vec<bool>,
    field_errors: Vec<Option<String>>,
}

pub(crate) type Outcome = DialogOutcome<TemplateSettings>;

impl DialogHandler for State {
    type Saved = TemplateSettings;

    fn save(&mut self) -> Result<Self::Saved, String> {
        self.touched.fill(true);
        self.refresh_field_errors();
        // The model remains the authority for complete validation and normalization.
        // Field-specific errors are only for presentation.
        self.draft.validated()
    }

    fn report_save_error(&mut self, error: String) {
        self.error = Some(error);
    }
}

impl State {
    pub(crate) fn new(draft: TemplateSettingsDraft) -> Self {
        let field_count = Field::ALL.len();
        Self {
            draft,
            error: None,
            touched: vec![false; field_count],
            field_errors: vec![None; field_count],
        }
    }

    /// Return errors for ALL fields, independent of whether they were touched.
    /// CUSTOMIZE this function. Validate prerequisites before dependent fields.
    /// For example, a choice list must be valid before validating its default.
    /// Use the same rules as the draft's validated() method, so displayed errors
    /// agree with save-time validation. Never mutate the draft here.
    fn validate_fields(&self) -> Vec<Option<String>> {
        vec![
            self.draft.validated().err(), // CUSTOMIZE: first field only
        ]
    }

    fn refresh_field_errors(&mut self) {
        let errors = self.validate_fields();
        assert_eq!(errors.len(), Field::ALL.len(), "one validation result per field");
        for (index, error) in errors.into_iter().enumerate() {
            self.field_errors[index] = if self.touched[index] { error } else { None };
        }
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::FirstChanged(value) => {
                self.draft.first = value; // CUSTOMIZE
            }
            Event::Blur(field) => {
                self.touched[field.index()] = true;
                self.refresh_field_errors();
                return Outcome::None;
            }
            Event::Dialog(action) => return self.handle_action(action),
        }
        self.error = None;
        // Revalidate all touched fields: changing one field may invalidate another.
        self.refresh_field_errors();
        Outcome::None
    }

    pub(crate) fn view(&self) -> Element<'static, Event> {
        // CUSTOMIZE title, widgets, help text, and any dependent-field UI.
        let mut content = column![
            text("Template settings").size(22).color(INK),
            stdwidget_dialog::text_field(
                "First field",
                "",
                &self.draft.first, // CUSTOMIZE
                FIRST_INPUT_ID,
                Event::FirstChanged,
                Event::Blur(Field::First),
                self.field_errors[Field::First.index()].as_deref(),
            ),
        ]
        .spacing(DIALOG_FIELD_SPACING);

        if let Some(error) = &self.error {
            content = content.push(text(error.clone()).size(14).color(color!(0xf14c4c)));
        }

        stdwidget_dialog::panel(
            stdwidget_dialog::TEMPLATE_SCOPE, // CUSTOMIZE: declare dialog scope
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
    stdwidget_dialog::move_focus(stdwidget_dialog::TEMPLATE_SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    // CUSTOMIZE fixtures to your actual draft validation rules.
    fn valid_draft() -> TemplateSettingsDraft {
        TemplateSettingsDraft { first: String::new() }
    }

    fn invalid_draft() -> TemplateSettingsDraft {
        TemplateSettingsDraft { first: "invalid".into() }
    }

    #[test]
    fn cancel_returns_cancel_outcome() {
        let mut state = State::new(valid_draft());
        assert_eq!(state.update(Event::Dialog(DialogAction::Cancel)), Outcome::Cancel);
    }

    #[test]
    fn blur_only_exposes_errors_for_touched_fields() {
        let mut state = State::new(invalid_draft());
        assert!(state.field_errors.iter().all(Option::is_none));
        state.update(Event::Blur(Field::First));
        assert!(state.field_errors[Field::First.index()].is_some());
    }

    #[test]
    fn invalid_save_preserves_draft() {
        let mut state = State::new(invalid_draft());
        let before = state.draft.first.clone();
        assert_eq!(state.update(Event::Dialog(DialogAction::Save)), Outcome::None);
        assert_eq!(state.draft.first, before);
    }

    #[test]
    fn invalid_save_exposes_field_error() {
        let mut state = State::new(invalid_draft());
        assert_eq!(state.update(Event::Dialog(DialogAction::Save)), Outcome::None);
        assert!(state.field_errors[Field::First.index()].is_some());
    }

    // CUSTOMIZE: add successful save, edit-after-blur, and cross-field
    // dependency tests. For multi-field dialogs, test that editing a
    // prerequisite revalidates already-touched dependent fields.
}
