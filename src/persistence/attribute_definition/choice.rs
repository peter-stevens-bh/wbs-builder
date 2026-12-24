use crate::model::AttributeType;

use crate::persistence::document::AttributeKindDocument;

pub(super) fn snapshot(choices: &[String]) -> AttributeKindDocument {
    AttributeKindDocument::Choice {
        choices: choices.to_vec(),
    }
}

pub(super) fn restore(choices: Vec<String>) -> AttributeType {
    AttributeType::Choice { choices }
}
