//! Handles help visibility events.

use super::{DialogHelpState, HelpEvent};

impl DialogHelpState {
    pub(crate) fn update(&mut self, event: HelpEvent) {
        match event {
            HelpEvent::Toggle => self.open = !self.open,
            HelpEvent::Open => self.open = true,
            HelpEvent::Dismiss => self.open = false,
        }
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    #[test]
    fn help_visibility_transitions_are_idempotent_for_open_and_dismiss() {
        let mut state = DialogHelpState::default();
        assert!(!state.is_open());
        for (event, expected) in [
            (HelpEvent::Dismiss, false),
            (HelpEvent::Open, true),
            (HelpEvent::Open, true),
            (HelpEvent::Toggle, false),
            (HelpEvent::Toggle, true),
            (HelpEvent::Dismiss, false),
            (HelpEvent::Dismiss, false),
        ] {
            state.update(event);
            assert_eq!(state.is_open(), expected);
        }
    }
}
