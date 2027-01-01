//! Owns help content and visibility state.

use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HelpContent {
    pub(crate) accessible_name: String,
    pub(crate) lines: Vec<String>,
}

impl HelpContent {
    pub(crate) fn new(
        accessible_name: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            accessible_name: accessible_name.into(),
            lines: lines.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HelpEvent {
    Toggle,
    Open,
    Dismiss,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct DialogHelpState {
    pub(super) open: bool,
}

impl DialogHelpState {
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }
}

pub(crate) struct DialogHelp<'a, Message> {
    pub(crate) content: HelpContent,
    pub(crate) open: bool,
    pub(crate) on_event: Arc<dyn Fn(HelpEvent) -> Message + 'a>,
}

impl<'a, Message> DialogHelp<'a, Message> {
    pub(crate) fn new(
        content: HelpContent,
        open: bool,
        on_event: impl Fn(HelpEvent) -> Message + 'a,
    ) -> Self {
        Self {
            content,
            open,
            on_event: Arc::new(on_event),
        }
    }
}

impl<'a, Message> Clone for DialogHelp<'a, Message> {
    fn clone(&self) -> Self {
        Self {
            content: self.content.clone(),
            open: self.open,
            on_event: Arc::clone(&self.on_event),
        }
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    #[test]
    fn help_content_accepts_borrowed_and_owned_lines() {
        let borrowed = HelpContent::new("Help", ["First", ""]);
        assert_eq!(borrowed.accessible_name, "Help");
        assert_eq!(borrowed.lines, ["First", ""]);

        let dynamic = format!("Example: {}", 42);
        let owned = HelpContent::new("Dynamic", vec![dynamic, "Last".to_owned()]);
        assert_eq!(owned.lines, ["Example: 42", "Last"]);
        assert!(
            HelpContent::new("Empty", std::iter::empty::<&str>())
                .lines
                .is_empty()
        );
    }
}
