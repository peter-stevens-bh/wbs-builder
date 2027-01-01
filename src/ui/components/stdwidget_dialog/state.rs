//! Defines dialog actions, outcomes, and save handling.

use super::HelpEvent;

pub(crate) const NO_ACTIVE_INPUT_ID: &str = "no-active-input";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DialogAction {
    Cancel,
    Save,
    MoveFocus(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsKeyAction {
    Help(HelpEvent),
    Dialog(DialogAction),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DialogOutcome<T> {
    None,
    MoveFocus(bool),
    Save(T),
    Cancel,
}

pub(crate) trait DialogHandler {
    type Saved;

    fn save(&mut self) -> Result<Self::Saved, String>;
    fn report_save_error(&mut self, error: String);

    fn handle_action(&mut self, action: DialogAction) -> DialogOutcome<Self::Saved> {
        match action {
            DialogAction::Cancel => DialogOutcome::Cancel,
            DialogAction::MoveFocus(reverse) => DialogOutcome::MoveFocus(reverse),
            DialogAction::Save => match self.save() {
                Ok(settings) => DialogOutcome::Save(settings),
                Err(error) => {
                    self.report_save_error(error);
                    DialogOutcome::None
                }
            },
        }
    }
}
