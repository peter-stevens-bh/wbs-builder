use crate::model::AttributeType;

use crate::persistence::document::AttributeKindDocument;

pub(super) fn snapshot(min: Option<i64>, max: Option<i64>) -> AttributeKindDocument {
    AttributeKindDocument::Integer { min, max }
}

pub(super) fn restore(min: Option<i64>, max: Option<i64>) -> AttributeType {
    AttributeType::Integer { min, max }
}
