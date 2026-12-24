//! Adapts model attribute definitions to and from native persistence DTOs.

use rust_decimal::Decimal;

use crate::model::{
    AttributeDefinition, AttributeId, AttributeType, CurrencyFormat, DatePresentation,
};

use super::document::{
    AttributeDefinitionDocument, AttributeKindDocument, CurrencyFormatDocument,
    DatePresentationDocument, NativeFileError,
};

pub(super) fn document_from_definition(
    definition: &AttributeDefinition,
) -> AttributeDefinitionDocument {
    let AttributeDefinition {
        id,
        name,
        kind,
        visible,
        default_value,
    } = definition;
    AttributeDefinitionDocument {
        id: id.to_string(),
        name: name.clone(),
        kind: kind_document_from_type(kind),
        visible: *visible,
        default_value: default_value.clone(),
    }
}

pub(super) fn definition_from_document(
    document: AttributeDefinitionDocument,
) -> Result<AttributeDefinition, NativeFileError> {
    let AttributeDefinitionDocument {
        id: persisted_id,
        name,
        kind,
        visible,
        default_value,
    } = document;
    let id = parse_definition_id(&persisted_id)?;
    let kind = type_from_kind_document(&name, kind)?;
    Ok(AttributeDefinition {
        id,
        name,
        kind,
        visible,
        default_value,
    })
}

pub(super) fn parse_document_id(
    document: &AttributeDefinitionDocument,
) -> Result<AttributeId, NativeFileError> {
    parse_definition_id(&document.id)
}

fn parse_definition_id(id: &str) -> Result<AttributeId, NativeFileError> {
    AttributeId::from_persisted(id).map_err(|error| {
        NativeFileError::Identity(format!(
            "attribute definition ID '{id}' is invalid: {error}"
        ))
    })
}

fn kind_document_from_type(kind: &AttributeType) -> AttributeKindDocument {
    match kind {
        AttributeType::Text {
            min_length,
            max_length,
        } => AttributeKindDocument::Text {
            min_length: min_length.map(|value| {
                u32::try_from(value).expect("validated text limits fit the persistence schema")
            }),
            max_length: max_length.map(|value| {
                u32::try_from(value).expect("validated text limits fit the persistence schema")
            }),
        },
        AttributeType::YesNo => AttributeKindDocument::YesNo {},
        AttributeType::Integer { min, max } => AttributeKindDocument::Integer {
            min: *min,
            max: *max,
        },
        AttributeType::Number {
            precision,
            min,
            max,
        } => AttributeKindDocument::Number {
            precision: *precision,
            min: min.map(|value| value.to_string()),
            max: max.map(|value| value.to_string()),
        },
        AttributeType::Currency {
            currency,
            format,
            precision,
        } => AttributeKindDocument::Currency {
            currency: currency.code().to_owned(),
            format: match format {
                CurrencyFormat::Symbol => CurrencyFormatDocument::Symbol,
                CurrencyFormat::Code => CurrencyFormatDocument::Code,
            },
            precision: *precision,
        },
        AttributeType::Choice { choices } => AttributeKindDocument::Choice {
            choices: choices.clone(),
        },
        AttributeType::Date {
            presentation,
            min,
            max,
        } => AttributeKindDocument::Date {
            presentation: match presentation {
                DatePresentation::Short => DatePresentationDocument::Short,
                DatePresentation::Medium => DatePresentationDocument::Medium,
                DatePresentation::Long => DatePresentationDocument::Long,
                DatePresentation::Custom(pattern) => {
                    DatePresentationDocument::Custom(pattern.clone())
                }
            },
            min: min.clone(),
            max: max.clone(),
        },
    }
}

fn type_from_kind_document(
    name: &str,
    document: AttributeKindDocument,
) -> Result<AttributeType, NativeFileError> {
    let kind = match document {
        AttributeKindDocument::Text {
            min_length,
            max_length,
        } => AttributeType::Text {
            min_length: min_length
                .map(usize::try_from)
                .transpose()
                .map_err(|_| invalid_definition(name, "text minimum length is out of range"))?,
            max_length: max_length
                .map(usize::try_from)
                .transpose()
                .map_err(|_| invalid_definition(name, "text maximum length is out of range"))?,
        },
        AttributeKindDocument::YesNo {} => AttributeType::YesNo,
        AttributeKindDocument::Integer { min, max } => AttributeType::Integer { min, max },
        AttributeKindDocument::Number {
            precision,
            min,
            max,
        } => AttributeType::Number {
            precision,
            min: parse_optional_decimal(name, "minimum", min.as_deref())?,
            max: parse_optional_decimal(name, "maximum", max.as_deref())?,
        },
        AttributeKindDocument::Currency {
            currency,
            format,
            precision,
        } => AttributeType::Currency {
            currency: iso_currency::Currency::from_code(&currency).ok_or_else(|| {
                invalid_definition(name, format!("currency code '{currency}' is invalid"))
            })?,
            format: match format {
                CurrencyFormatDocument::Symbol => CurrencyFormat::Symbol,
                CurrencyFormatDocument::Code => CurrencyFormat::Code,
            },
            precision,
        },
        AttributeKindDocument::Choice { choices } => AttributeType::Choice { choices },
        AttributeKindDocument::Date {
            presentation,
            min,
            max,
        } => AttributeType::Date {
            presentation: match presentation {
                DatePresentationDocument::Short => DatePresentation::Short,
                DatePresentationDocument::Medium => DatePresentation::Medium,
                DatePresentationDocument::Long => DatePresentation::Long,
                DatePresentationDocument::Custom(pattern) => DatePresentation::Custom(pattern),
            },
            min,
            max,
        },
    };
    Ok(kind)
}

fn parse_optional_decimal(
    definition: &str,
    bound: &str,
    value: Option<&str>,
) -> Result<Option<Decimal>, NativeFileError> {
    value
        .map(Decimal::from_str_exact)
        .transpose()
        .map_err(|error| {
            invalid_definition(
                definition,
                format!("the number {bound} is invalid: {error}"),
            )
        })
}

fn invalid_definition(name: &str, reason: impl std::fmt::Display) -> NativeFileError {
    NativeFileError::Value(format!(
        "attribute definition '{name}' is invalid: {reason}"
    ))
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use rust_decimal::Decimal;

    use super::{definition_from_document, document_from_definition};
    use crate::model::{
        AttributeDefinition, AttributeId, AttributeType, CurrencyFormat, DatePresentation,
    };
    use crate::persistence::{
        AttributeDefinitionDocument, AttributeKindDocument, CurrencyFormatDocument,
        DatePresentationDocument,
    };

    fn definition(
        suffix: u32,
        name: &str,
        kind: AttributeType,
        visible: bool,
        default_value: &str,
    ) -> AttributeDefinition {
        AttributeDefinition {
            id: persisted_id(suffix),
            name: name.into(),
            kind,
            visible,
            default_value: default_value.into(),
        }
    }

    fn persisted_id(suffix: u32) -> AttributeId {
        AttributeId::from_str(&format!("00000000-0000-4000-8000-{suffix:012}")).unwrap()
    }

    #[test]
    fn maps_every_kind_bidirectionally_with_all_fields_and_nested_representations() {
        let definitions = vec![
            definition(
                1,
                "Text",
                AttributeType::Text {
                    min_length: Some(1),
                    max_length: None,
                },
                false,
                "",
            ),
            definition(2, "Flag", AttributeType::YesNo, true, "Yes"),
            definition(
                3,
                "Count",
                AttributeType::Integer {
                    min: None,
                    max: Some(8),
                },
                true,
                "3",
            ),
            definition(
                4,
                "Estimate",
                AttributeType::Number {
                    precision: 2,
                    min: Some(Decimal::from_str_exact("-1.50").unwrap()),
                    max: None,
                },
                false,
                "2.50",
            ),
            definition(
                5,
                "Budget Symbol",
                AttributeType::Currency {
                    currency: iso_currency::Currency::EUR,
                    format: CurrencyFormat::Symbol,
                    precision: 2,
                },
                true,
                "12.00",
            ),
            definition(
                6,
                "Budget Code",
                AttributeType::Currency {
                    currency: iso_currency::Currency::USD,
                    format: CurrencyFormat::Code,
                    precision: 3,
                },
                false,
                "12.000",
            ),
            definition(
                7,
                "State",
                AttributeType::Choice {
                    choices: vec!["Open".into(), "Closed".into()],
                },
                true,
                "Open",
            ),
            definition(
                8,
                "Date Short",
                AttributeType::Date {
                    presentation: DatePresentation::Short,
                    min: None,
                    max: Some("2028-12-31".into()),
                },
                true,
                "2026-12-23",
            ),
            definition(
                9,
                "Date Medium",
                AttributeType::Date {
                    presentation: DatePresentation::Medium,
                    min: Some("2020-01-01".into()),
                    max: None,
                },
                false,
                "",
            ),
            definition(
                10,
                "Date Long",
                AttributeType::Date {
                    presentation: DatePresentation::Long,
                    min: None,
                    max: None,
                },
                true,
                "2027-06-30",
            ),
            definition(
                11,
                "Date Custom",
                AttributeType::Date {
                    presentation: DatePresentation::Custom("dd-mm-yyyy".into()),
                    min: Some("2025-01-01".into()),
                    max: Some("2029-12-31".into()),
                },
                false,
                "2026-12-23",
            ),
        ];
        let documents = definitions
            .iter()
            .map(document_from_definition)
            .collect::<Vec<_>>();

        assert_eq!(
            documents,
            vec![
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000001".into(),
                    name: "Text".into(),
                    kind: AttributeKindDocument::Text {
                        min_length: Some(1),
                        max_length: None,
                    },
                    visible: false,
                    default_value: String::new(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000002".into(),
                    name: "Flag".into(),
                    kind: AttributeKindDocument::YesNo {},
                    visible: true,
                    default_value: "Yes".into(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000003".into(),
                    name: "Count".into(),
                    kind: AttributeKindDocument::Integer {
                        min: None,
                        max: Some(8),
                    },
                    visible: true,
                    default_value: "3".into(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000004".into(),
                    name: "Estimate".into(),
                    kind: AttributeKindDocument::Number {
                        precision: 2,
                        min: Some("-1.50".into()),
                        max: None,
                    },
                    visible: false,
                    default_value: "2.50".into(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000005".into(),
                    name: "Budget Symbol".into(),
                    kind: AttributeKindDocument::Currency {
                        currency: "EUR".into(),
                        format: CurrencyFormatDocument::Symbol,
                        precision: 2,
                    },
                    visible: true,
                    default_value: "12.00".into(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000006".into(),
                    name: "Budget Code".into(),
                    kind: AttributeKindDocument::Currency {
                        currency: "USD".into(),
                        format: CurrencyFormatDocument::Code,
                        precision: 3,
                    },
                    visible: false,
                    default_value: "12.000".into(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000007".into(),
                    name: "State".into(),
                    kind: AttributeKindDocument::Choice {
                        choices: vec!["Open".into(), "Closed".into()],
                    },
                    visible: true,
                    default_value: "Open".into(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000008".into(),
                    name: "Date Short".into(),
                    kind: AttributeKindDocument::Date {
                        presentation: DatePresentationDocument::Short,
                        min: None,
                        max: Some("2028-12-31".into()),
                    },
                    visible: true,
                    default_value: "2026-12-23".into(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000009".into(),
                    name: "Date Medium".into(),
                    kind: AttributeKindDocument::Date {
                        presentation: DatePresentationDocument::Medium,
                        min: Some("2020-01-01".into()),
                        max: None,
                    },
                    visible: false,
                    default_value: String::new(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000010".into(),
                    name: "Date Long".into(),
                    kind: AttributeKindDocument::Date {
                        presentation: DatePresentationDocument::Long,
                        min: None,
                        max: None,
                    },
                    visible: true,
                    default_value: "2027-06-30".into(),
                },
                AttributeDefinitionDocument {
                    id: "00000000-0000-4000-8000-000000000011".into(),
                    name: "Date Custom".into(),
                    kind: AttributeKindDocument::Date {
                        presentation: DatePresentationDocument::Custom("dd-mm-yyyy".into()),
                        min: Some("2025-01-01".into()),
                        max: Some("2029-12-31".into()),
                    },
                    visible: false,
                    default_value: "2026-12-23".into(),
                },
            ]
        );

        let restored = documents
            .into_iter()
            .map(definition_from_document)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(restored, definitions);
    }
}
