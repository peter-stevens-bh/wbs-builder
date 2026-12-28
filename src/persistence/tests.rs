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
