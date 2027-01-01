//! Owns the active settings dialog and its component identity.

use super::adapter::{ComponentAdapter, SettingsAdapter, SettingsComponent};

#[derive(Debug, Clone)]
/// Active child settings component for one attribute definition row.
///
/// All configurable kinds use one opening-identified trait-object adapter.
/// Every successful child update returns the same
/// normalized result type: a complete [`crate::model::AttributeDefinition`].
pub(in crate::ui::components::stdwidget_attribute_editor) enum SettingsDialog {
    Closed,
    Component(usize, Box<dyn SettingsAdapter>),
}

impl SettingsDialog {
    pub(in crate::ui::components::stdwidget_attribute_editor) fn component<S: SettingsComponent>(
        index: usize,
        state: S,
    ) -> Self {
        Self::Component(index, Box::new(ComponentAdapter::new(state)))
    }

    /// Closes the child settings component without changing its definition row.
    pub(in crate::ui::components::stdwidget_attribute_editor) fn close(&mut self) {
        *self = Self::Closed;
    }

    /// Returns the row index currently owned by the active child dialog.
    pub(in crate::ui::components::stdwidget_attribute_editor) fn index(&self) -> Option<usize> {
        match self {
            Self::Closed => None,
            Self::Component(index, _) => Some(*index),
        }
    }

    /// Read-only typed inspection, never a test dispatch shortcut.
    #[cfg(test)]
    pub(in crate::ui::components::stdwidget_attribute_editor) fn state<S: SettingsComponent>(
        &self,
    ) -> Option<&S> {
        match self {
            Self::Component(_, adapter) => adapter.state().downcast_ref(),
            Self::Closed => None,
        }
    }
}
