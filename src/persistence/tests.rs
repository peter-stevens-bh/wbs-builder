use std::path::Path;

use super::{
    AttributeDefinitionDocument, AttributeKindDocument, AttributeValueDocument,
    CURRENT_SCHEMA_VERSION, NativeDocument, NativeFileFormat, WorkPackageDocument, decode, encode,
    validate_document,
};
use crate::model::{AttributeType, EmoticonOptionId, HierarchyCode};

#[test]
fn empty_current_document_round_trips_through_every_native_format() {
    let document = NativeDocument {
        schema_version: CURRENT_SCHEMA_VERSION,
        attribute_definitions: Vec::new(),
        work_packages: Vec::new(),
    };
    let cases = [
        ("empty.json", NativeFileFormat::Json),
        ("empty.xml", NativeFileFormat::Xml),
        ("empty.yaml", NativeFileFormat::Yaml),
        ("empty.yml", NativeFileFormat::Yaml),
    ];

    for (path, expected_format) in cases {
        let format = NativeFileFormat::from_path(Path::new(path)).unwrap();
        assert_eq!(format, expected_format, "{path}");

        let encoded = encode(format, &document).unwrap();
        let decoded = decode(format, &encoded).unwrap();

        assert_eq!(decoded, document, "{path}");
        assert!(decoded.attribute_definitions.is_empty(), "{path}");
        assert!(decoded.work_packages.is_empty(), "{path}");
    }
}

#[test]
fn snapshot_selects_schema_from_definitions_even_without_a_wbs() {
    use crate::model::{AttributeDefinition, AttributeDefinitions, AttributeId};

    let text_definitions = AttributeDefinitions::from_persisted(vec![AttributeDefinition {
        id: AttributeId::from_persisted("00000000-0000-4000-8000-000000000001").unwrap(),
        name: "Summary".into(),
        kind: AttributeType::Text {
            min_length: None,
            max_length: None,
        },
        visible: true,
        default_value: String::new(),
    }])
    .unwrap();
    let hyperlink_definitions = AttributeDefinitions::from_persisted(vec![AttributeDefinition {
        id: AttributeId::from_persisted("00000000-0000-4000-8000-000000000002").unwrap(),
        name: "Reference".into(),
        kind: AttributeType::Hyperlink,
        visible: true,
        default_value: String::new(),
    }])
    .unwrap();

    assert_eq!(
        NativeDocument::snapshot(&text_definitions, None).schema_version,
        CURRENT_SCHEMA_VERSION
    );
    let hyperlink_snapshot = NativeDocument::snapshot(&hyperlink_definitions, None);
    assert_eq!(
        hyperlink_snapshot.schema_version,
        super::HYPERLINK_SCHEMA_VERSION
    );
    assert!(hyperlink_snapshot.work_packages.is_empty());
    assert_eq!(
        hyperlink_snapshot.attribute_definitions[0].kind,
        AttributeKindDocument::Hyperlink {}
    );
    for format in [
        NativeFileFormat::Json,
        NativeFileFormat::Xml,
        NativeFileFormat::Yaml,
    ] {
        let bytes = encode(format, &hyperlink_snapshot).unwrap();
        let reopened = decode(format, &bytes).unwrap();
        assert_eq!(reopened, hyperlink_snapshot, "{format:?}");
        assert!(validate_document(reopened).unwrap().wbs().is_none());
    }
}

#[test]
fn hyperlink_definitions_and_values_round_trip_in_json_xml_and_yaml() {
    let first_id = "00000000-0000-4000-8000-000000000011";
    let second_id = "00000000-0000-4000-8000-000000000012";
    let document = NativeDocument {
        schema_version: super::HYPERLINK_SCHEMA_VERSION,
        attribute_definitions: vec![
            AttributeDefinitionDocument {
                id: first_id.into(),
                name: "Reference".into(),
                kind: AttributeKindDocument::Hyperlink {},
                visible: true,
                default_value: String::new(),
            },
            AttributeDefinitionDocument {
                id: second_id.into(),
                name: "Design".into(),
                kind: AttributeKindDocument::Hyperlink {},
                visible: false,
                default_value: String::new(),
            },
        ],
        work_packages: vec![
            WorkPackageDocument {
                id: "00000000-0000-4000-8000-000000000111".into(),
                hierarchy_code: "1".into(),
                attributes: vec![
                    AttributeValueDocument {
                        definition_id: first_id.into(),
                        value: "H1:5:0:4e6f746573".into(),
                    },
                    AttributeValueDocument {
                        definition_id: second_id.into(),
                        value: "H1:1:15:4168747470733a2f2f652e746573742f".into(),
                    },
                ],
            },
            WorkPackageDocument {
                id: "00000000-0000-4000-8000-000000000112".into(),
                hierarchy_code: "1.1".into(),
                attributes: vec![
                    AttributeValueDocument {
                        definition_id: first_id.into(),
                        value: "H1:7:0:410a09000dc285".into(),
                    },
                    AttributeValueDocument {
                        definition_id: second_id.into(),
                        value: String::new(),
                    },
                ],
            },
        ],
    };

    for format in [
        NativeFileFormat::Json,
        NativeFileFormat::Xml,
        NativeFileFormat::Yaml,
    ] {
        let encoded = encode(format, &document).unwrap();
        if format == NativeFileFormat::Xml {
            let xml = std::str::from_utf8(&encoded).unwrap();
            assert!(xml.contains("<kind>hyperlink</kind><settings/>"));
            let invalid_settings = xml.replace(
                "<kind>hyperlink</kind><settings/>",
                "<kind>hyperlink</kind><settings><future/></settings>",
            );
            assert!(matches!(
                decode(format, invalid_settings.as_bytes()),
                Err(super::NativeFileError::Schema(_))
            ));
        }
        let decoded = decode(format, &encoded).unwrap();
        assert_eq!(decoded, document, "{format:?}");
        let candidate = validate_document(decoded).unwrap();
        assert_eq!(candidate.definitions().as_slice().len(), 2);
        assert_eq!(
            candidate.definitions().as_slice()[0].kind,
            AttributeType::Hyperlink
        );
        assert!(candidate.wbs().is_some());
    }
}

#[test]
fn schema_one_rejects_hyperlink_and_malformed_pairs_fail_validation_in_every_format() {
    let definition_id = "00000000-0000-4000-8000-000000000021";
    let long_url = format!("https://e.test/{}", "a".repeat(2034));
    assert_eq!(long_url.len(), 2049);
    let long_hex: String = long_url.bytes().map(|byte| format!("{byte:02x}")).collect();
    let invalid_values = [
        "H1:00:0:".to_owned(),
        "H1:1:7:41687474703a2f2f".to_owned(),
        format!("H1:1:2049:61{long_hex}"),
    ];
    for value in invalid_values {
        let document = NativeDocument {
            schema_version: super::HYPERLINK_SCHEMA_VERSION,
            attribute_definitions: vec![AttributeDefinitionDocument {
                id: definition_id.into(),
                name: "Reference".into(),
                kind: AttributeKindDocument::Hyperlink {},
                visible: true,
                default_value: String::new(),
            }],
            work_packages: vec![WorkPackageDocument {
                id: "00000000-0000-4000-8000-000000000121".into(),
                hierarchy_code: "1".into(),
                attributes: vec![AttributeValueDocument {
                    definition_id: definition_id.into(),
                    value: value.clone(),
                }],
            }],
        };

        for format in [
            NativeFileFormat::Json,
            NativeFileFormat::Xml,
            NativeFileFormat::Yaml,
        ] {
            let bytes = encode(format, &document).unwrap();
            let decoded = decode(format, &bytes).unwrap();
            assert!(
                matches!(
                    validate_document(decoded),
                    Err(super::NativeFileError::Value(_))
                ),
                "{format:?} value {value:?}"
            );

            let mut schema_one_bytes = String::from_utf8(bytes.clone()).unwrap();
            let (from, to): (&str, &str) = match format {
                NativeFileFormat::Json => ("\"schema_version\":2", "\"schema_version\":1"),
                NativeFileFormat::Xml => (
                    "<schema_version>2</schema_version>",
                    "<schema_version>1</schema_version>",
                ),
                NativeFileFormat::Yaml => ("schema_version: 2", "schema_version: 1"),
            };
            schema_one_bytes = schema_one_bytes.replace(from, to);
            assert!(
                matches!(
                    decode(format, schema_one_bytes.as_bytes()),
                    Err(super::NativeFileError::Schema(_))
                ),
                "{format:?}"
            );
        }
    }
}

#[test]
fn emoticon_option_ids_defaults_and_package_references_round_trip_fresh_projects() {
    let option_id = "00000000-0000-4000-8000-000000000201";
    let other_option_id = "00000000-0000-4000-8000-000000000202";
    let definition_id = "00000000-0000-4000-8000-000000000001";
    let document = NativeDocument {
        schema_version: CURRENT_SCHEMA_VERSION,
        attribute_definitions: vec![AttributeDefinitionDocument {
            id: definition_id.into(),
            name: "Status".into(),
            kind: AttributeKindDocument::Emoticon {
                options: vec![
                    super::EmoticonOptionDocument {
                        id: option_id.into(),
                        emoticon: "✅".into(),
                        description: "Ready".into(),
                    },
                    super::EmoticonOptionDocument {
                        id: other_option_id.into(),
                        emoticon: "🛑".into(),
                        description: "Blocked".into(),
                    },
                ],
            },
            visible: true,
            default_value: option_id.into(),
        }],
        work_packages: vec![
            WorkPackageDocument {
                id: "00000000-0000-4000-8000-000000000101".into(),
                hierarchy_code: "1".into(),
                attributes: vec![AttributeValueDocument {
                    definition_id: definition_id.into(),
                    value: option_id.into(),
                }],
            },
            WorkPackageDocument {
                id: "00000000-0000-4000-8000-000000000102".into(),
                hierarchy_code: "1.1".into(),
                attributes: vec![AttributeValueDocument {
                    definition_id: definition_id.into(),
                    value: String::new(),
                }],
            },
        ],
    };

    for format in [
        NativeFileFormat::Json,
        NativeFileFormat::Xml,
        NativeFileFormat::Yaml,
    ] {
        let bytes = encode(format, &document).unwrap();
        let decoded = decode(format, &bytes).unwrap();
        assert_eq!(decoded, document, "{format:?}");

        // Restore a fresh candidate from decoded data: IDs must not be regenerated.
        let candidate = validate_document(decoded).unwrap();
        let definition = &candidate.definitions().as_slice()[0];
        assert_eq!(definition.default_value, option_id, "{format:?}");
        assert_eq!(
            definition.kind,
            AttributeType::Emoticon {
                options: vec![
                    crate::model::EmoticonOption {
                        id: EmoticonOptionId::from_persisted(option_id).unwrap(),
                        emoticon: "✅".into(),
                        description: "Ready".into(),
                    },
                    crate::model::EmoticonOption {
                        id: EmoticonOptionId::from_persisted(other_option_id).unwrap(),
                        emoticon: "🛑".into(),
                        description: "Blocked".into(),
                    },
                ],
            },
            "{format:?}"
        );
        let wbs = candidate.wbs().unwrap();
        assert_eq!(
            wbs.attribute(&HierarchyCode::parse("1").unwrap(), "Status"),
            Some(option_id)
        );
        assert_eq!(
            wbs.attribute(&HierarchyCode::parse("1.1").unwrap(), "Status"),
            Some("")
        );
    }

    let mut invalid_reference = document.clone();
    invalid_reference.work_packages[0].attributes[0].value =
        "00000000-0000-4000-8000-000000000203".into();
    assert!(matches!(
        validate_document(invalid_reference),
        Err(super::NativeFileError::Value(_))
    ));

    let mut invalid_option_id = document.clone();
    let AttributeKindDocument::Emoticon { options } =
        &mut invalid_option_id.attribute_definitions[0].kind
    else {
        unreachable!();
    };
    options[0].id = "not-a-uuid".into();
    assert!(matches!(
        validate_document(invalid_option_id),
        Err(super::NativeFileError::Identity(_))
    ));

    let mut invalid_default_reference = document.clone();
    invalid_default_reference.attribute_definitions[0].default_value =
        "00000000-0000-4000-8000-000000000203".into();
    assert!(matches!(
        validate_document(invalid_default_reference),
        Err(super::NativeFileError::Value(_))
    ));

    let json = encode(NativeFileFormat::Json, &document).unwrap();
    let json = String::from_utf8(json).unwrap().replace(
        r#""settings":{"options":["#,
        r#""settings":{"unknown":true,"options":["#,
    );
    assert!(matches!(
        decode(NativeFileFormat::Json, json.as_bytes()),
        Err(super::NativeFileError::Schema(_))
    ));
}
