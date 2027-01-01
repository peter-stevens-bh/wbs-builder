//! Delegates the active settings view to its adapter.

use super::super::Event;
use super::state::SettingsDialog;

impl SettingsDialog {
    /// Builds the active child view and maps its local event into the parent.
    pub(in crate::ui::components::stdwidget_attribute_editor) fn view(
        &self,
    ) -> Option<iced::Element<'static, Event>> {
        match self {
            Self::Component(_, editor) => Some(editor.view()),
            Self::Closed => None,
        }
    }
}
