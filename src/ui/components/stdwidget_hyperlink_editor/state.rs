//! Owns the hyperlink draft, session, and dialog contracts.

use super::{DESCRIPTION_ID, URL_ID};
use crate::model::{AttributeId, HyperlinkValue};

/// Messages local to an active hyperlink dialog.
#[derive(Clone)]
pub(crate) enum Event {
    Description(String),
    Url(String),
    Blur {
        session: AttributeId,
        field: Field,
    },
    ClipboardRead {
        session: AttributeId,
        value: Option<String>,
    },
    Save,
    Cancel,
    Open,
}

impl std::fmt::Debug for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Description(value) => f.debug_tuple("Description").field(value).finish(),
            Self::Url(value) => f.debug_tuple("Url").field(value).finish(),
            Self::Blur { session, field } => f
                .debug_struct("Blur")
                .field("session", session)
                .field("field", field)
                .finish(),
            Self::ClipboardRead { session, .. } => f
                .debug_struct("ClipboardRead")
                .field("session", session)
                .field("value", &"<redacted>")
                .finish(),
            Self::Save => f.write_str("Save"),
            Self::Cancel => f.write_str("Cancel"),
            Self::Open => f.write_str("Open"),
        }
    }
}

/// An editable field in the hyperlink dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Description,
    Url,
}

impl Field {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Description => 0,
            Self::Url => 1,
        }
    }

    pub(super) fn input_id(self) -> &'static str {
        match self {
            Self::Description => DESCRIPTION_ID,
            Self::Url => URL_ID,
        }
    }
}

/// Owns an editable copy of a hyperlink pair, including invalid drafts.
///
/// Save returns the complete validated value to the parent; Cancel returns no
/// value. Neither operation mutates the original pair.
pub(crate) struct State {
    pub(super) title: String,
    pub(super) session: AttributeId,
    pub(super) description: String,
    pub(super) url: String,
    pub(super) touched: [bool; 2],
    pub(super) errors: [Option<String>; 2],
    pub(super) clipboard_error: Option<String>,
    pub(super) notice: Option<String>,
}

/// Save stages a validated value; Cancel discards the child draft.
pub(crate) enum Outcome {
    None,
    Focus(Field),
    Open(String),
    Save(HyperlinkValue),
    Cancel,
}

impl State {
    pub(crate) fn new(title: String, value: &HyperlinkValue) -> Self {
        Self {
            title,
            session: AttributeId::new(),
            description: value.description().to_owned(),
            url: value.url().to_owned(),
            touched: [false; 2],
            errors: Default::default(),
            clipboard_error: None,
            notice: None,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn session(&self) -> AttributeId {
        self.session
    }

    #[cfg(test)]
    pub(crate) fn clipboard_test_state(&self) -> (AttributeId, &str) {
        (self.session, &self.url)
    }

    pub(crate) fn report_error(&mut self, error: &str) {
        self.notice = Some(error.to_owned());
    }
}
