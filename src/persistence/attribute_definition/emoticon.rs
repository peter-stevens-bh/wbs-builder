use crate::model::{AttributeType, EmoticonOption, EmoticonOptionId};

use crate::persistence::document::EmoticonOptionDocument;
use crate::persistence::{AttributeKindDocument, NativeFileError};

pub(super) fn snapshot(options: &[EmoticonOption]) -> AttributeKindDocument {
    AttributeKindDocument::Emoticon {
        options: options
            .iter()
            .map(|option| EmoticonOptionDocument {
                id: option.id.to_string(),
                emoticon: option.emoticon.clone(),
                description: option.description.clone(),
            })
            .collect(),
    }
}

pub(super) fn restore(
    options: Vec<EmoticonOptionDocument>,
) -> Result<AttributeType, NativeFileError> {
    let options = options
        .into_iter()
        .map(|option| {
            let id = EmoticonOptionId::from_persisted(&option.id).map_err(|error| {
                NativeFileError::Identity(format!(
                    "emoticon option ID '{}' is invalid: {error}",
                    option.id
                ))
            })?;
            Ok(EmoticonOption {
                id,
                emoticon: option.emoticon,
                description: option.description,
            })
        })
        .collect::<Result<_, NativeFileError>>()?;
    Ok(AttributeType::Emoticon { options })
}
