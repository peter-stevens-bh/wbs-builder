//! Represents picker items and resolves their stored identities.

use crate::model::{EmoticonOption, EmoticonOptionId};
use std::fmt;

#[derive(Debug, Clone)]
pub(super) enum Item {
    Empty,
    Option {
        id: EmoticonOptionId,
        emoticon: String,
        description: String,
        compact: bool,
    },
    Invalid(String),
}

/// Resolves a stored value for display without changing its identity.
pub(crate) fn display(options: &[EmoticonOption], value: &str) -> Result<String, String> {
    match items(options, value, true).1 {
        Item::Empty => Ok(String::new()),
        Item::Option { emoticon, .. } => Ok(emoticon),
        Item::Invalid(_) => Err("value is not a configured emoticon option".to_owned()),
    }
}

pub(super) fn items(options: &[EmoticonOption], value: &str, compact: bool) -> (Vec<Item>, Item) {
    let items = std::iter::once(Item::Empty)
        .chain(options.iter().map(|option| Item::Option {
            id: option.id,
            emoticon: option.emoticon.clone(),
            description: option.description.clone(),
            compact: false,
        }))
        .collect();
    let selected = if value.is_empty() {
        Item::Empty
    } else if let Some(option) = value
        .parse::<EmoticonOptionId>()
        .ok()
        .and_then(|id| options.iter().find(|option| option.id == id))
    {
        Item::Option {
            id: option.id,
            emoticon: option.emoticon.clone(),
            description: option.description.clone(),
            compact,
        }
    } else {
        Item::Invalid(value.to_owned())
    };
    (items, selected)
}

impl Item {
    pub(super) fn value(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Option { id, .. } => id.to_string(),
            Self::Invalid(value) => value.clone(),
        }
    }
}

// A selected item can use a compact label while matching its full menu entry.
impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Empty, Self::Empty) => true,
            (Self::Option { id: left, .. }, Self::Option { id: right, .. }) => left == right,
            (Self::Invalid(left), Self::Invalid(right)) => left == right,
            _ => false,
        }
    }
}

impl fmt::Display for Item {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("(empty)"),
            Self::Option {
                emoticon,
                description,
                compact,
                ..
            } => {
                if *compact {
                    formatter.write_str(emoticon)
                } else {
                    write!(formatter, "{emoticon} {description}")
                }
            }
            Self::Invalid(value) => write!(formatter, "Invalid emoticon value: {value}"),
        }
    }
}
