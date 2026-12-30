use std::str::FromStr;

use rust_decimal::Decimal;

use super::{definition_from_document, document_from_definition};
use crate::model::{
    AttributeDefinition, AttributeId, AttributeType, CurrencyFormat, DatePresentation,
    EmoticonOption, EmoticonOptionId,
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
        definition(
            12,
            "Emoticon",
            AttributeType::Emoticon {
                options: vec![
                    EmoticonOption {
                        id: EmoticonOptionId::from_persisted(
                            "00000000-0000-4000-8000-000000000201",
                        )
                        .unwrap(),
                        emoticon: "✅".into(),
                        description: "Ready".into(),
                    },
                    EmoticonOption {
                        id: EmoticonOptionId::from_persisted(
                            "00000000-0000-4000-8000-000000000202",
                        )
                        .unwrap(),
                        emoticon: "🛑".into(),
                        description: "Blocked".into(),
                    },
                ],
            },
            true,
            "00000000-0000-4000-8000-000000000201",
        ),
        definition(13, "Reference", AttributeType::Hyperlink, false, ""),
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
            AttributeDefinitionDocument {
                id: "00000000-0000-4000-8000-000000000012".into(),
                name: "Emoticon".into(),
                kind: AttributeKindDocument::Emoticon {
                    options: vec![
                        crate::persistence::EmoticonOptionDocument {
                            id: "00000000-0000-4000-8000-000000000201".into(),
                            emoticon: "✅".into(),
                            description: "Ready".into(),
                        },
                        crate::persistence::EmoticonOptionDocument {
                            id: "00000000-0000-4000-8000-000000000202".into(),
                            emoticon: "🛑".into(),
                            description: "Blocked".into(),
                        },
                    ],
                },
                visible: true,
                default_value: "00000000-0000-4000-8000-000000000201".into(),
            },
            AttributeDefinitionDocument {
                id: "00000000-0000-4000-8000-000000000013".into(),
                name: "Reference".into(),
                kind: AttributeKindDocument::Hyperlink {},
                visible: false,
                default_value: String::new(),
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
