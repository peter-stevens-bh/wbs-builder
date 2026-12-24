use crate::model::{AttributeType, DatePresentation};

use crate::persistence::document::{AttributeKindDocument, DatePresentationDocument};

pub(super) fn snapshot(
    presentation: &DatePresentation,
    min: &Option<String>,
    max: &Option<String>,
) -> AttributeKindDocument {
    AttributeKindDocument::Date {
        presentation: match presentation {
            DatePresentation::Short => DatePresentationDocument::Short,
            DatePresentation::Medium => DatePresentationDocument::Medium,
            DatePresentation::Long => DatePresentationDocument::Long,
            DatePresentation::Custom(pattern) => DatePresentationDocument::Custom(pattern.clone()),
        },
        min: min.clone(),
        max: max.clone(),
    }
}

pub(super) fn restore(
    presentation: DatePresentationDocument,
    min: Option<String>,
    max: Option<String>,
) -> AttributeType {
    AttributeType::Date {
        presentation: match presentation {
            DatePresentationDocument::Short => DatePresentation::Short,
            DatePresentationDocument::Medium => DatePresentation::Medium,
            DatePresentationDocument::Long => DatePresentation::Long,
            DatePresentationDocument::Custom(pattern) => DatePresentation::Custom(pattern),
        },
        min,
        max,
    }
}
