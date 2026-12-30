use super::{decode, encode};
use crate::persistence::{
    AttributeKindDocument, CurrencyFormatDocument, DatePresentationDocument, NativeFileError,
    NativeSchemaError,
};

const POPULATED_GOLDEN_FIXTURE: &str = concat!(
    r#"<NativeDocument><schema_version>1</schema_version><attribute_definitions>"#,
    r#"<attribute_definition><id>00000000-0000-4000-8000-000000000001</id><name>Summary</name><kind>text</kind><settings><min_length>1</min_length><max_length>64</max_length></settings><visible>true</visible><default_value>Planned</default_value></attribute_definition>"#,
    r#"<attribute_definition><id>00000000-0000-4000-8000-000000000002</id><name>Approved</name><kind>yes_no</kind><settings/><visible>false</visible><default_value>No</default_value></attribute_definition>"#,
    r#"<attribute_definition><id>00000000-0000-4000-8000-000000000003</id><name>Effort</name><kind>integer</kind><settings><min>-10</min><max>100</max></settings><visible>true</visible><default_value>0</default_value></attribute_definition>"#,
    r#"<attribute_definition><id>00000000-0000-4000-8000-000000000004</id><name>Estimate</name><kind>number</kind><settings><min>-1.250</min><max>99.500</max><precision>3</precision></settings><visible>true</visible><default_value>1.500</default_value></attribute_definition>"#,
    r#"<attribute_definition><id>00000000-0000-4000-8000-000000000005</id><name>Budget</name><kind>currency</kind><settings><precision>2</precision><currency>EUR</currency><format>code</format></settings><visible>false</visible><default_value>0.00</default_value></attribute_definition>"#,
    r#"<attribute_definition><id>00000000-0000-4000-8000-000000000006</id><name>State</name><kind>choice</kind><settings><choices><choice>Planned</choice><choice>Active</choice><choice>Done</choice></choices></settings><visible>true</visible><default_value>Planned</default_value></attribute_definition>"#,
    r#"<attribute_definition><id>00000000-0000-4000-8000-000000000007</id><name>Due</name><kind>date</kind><settings><min/><max>2030-12-31</max><presentation><kind>custom</kind><custom>dd MMM yyyy</custom></presentation></settings><visible>true</visible><default_value>23 Dec 2026</default_value></attribute_definition>"#,
    r#"</attribute_definitions><work_packages>"#,
    r#"<work_package><id>00000000-0000-4000-8000-000000000101</id><hierarchy_code>1</hierarchy_code><attributes>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000001</definition_id><value>Phase one</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000002</definition_id><value>Yes</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000003</definition_id><value>13</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000004</definition_id><value>8.125</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000005</definition_id><value>4200.00</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000006</definition_id><value>Active</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000007</definition_id><value>20 Jan 2027</value></attribute>"#,
    r#"</attributes></work_package>"#,
    r#"<work_package><id>00000000-0000-4000-8000-000000000102</id><hierarchy_code>1.1</hierarchy_code><attributes>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000007</definition_id><value>5 Feb 2027</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000006</definition_id><value>Done</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000005</definition_id><value>750.50</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000004</definition_id><value>2.250</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000003</definition_id><value>3</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000002</definition_id><value>No</value></attribute>"#,
    r#"<attribute><definition_id>00000000-0000-4000-8000-000000000001</definition_id><value>Deliverable</value></attribute>"#,
    r#"</attributes></work_package></work_packages></NativeDocument>"#
);

#[test]
fn populated_golden_fixture_round_trips_without_semantic_changes() {
    let document = decode(POPULATED_GOLDEN_FIXTURE.as_bytes()).unwrap();
    document.validate_schema_version().unwrap();

    assert_eq!(document.attribute_definitions.len(), 7);
    assert_eq!(document.work_packages.len(), 2);
    assert_eq!(
        document
            .attribute_definitions
            .iter()
            .map(|definition| definition.id.as_str())
            .collect::<Vec<_>>(),
        [
            "00000000-0000-4000-8000-000000000001",
            "00000000-0000-4000-8000-000000000002",
            "00000000-0000-4000-8000-000000000003",
            "00000000-0000-4000-8000-000000000004",
            "00000000-0000-4000-8000-000000000005",
            "00000000-0000-4000-8000-000000000006",
            "00000000-0000-4000-8000-000000000007",
        ]
    );
    assert!(matches!(
        document.attribute_definitions[0].kind,
        AttributeKindDocument::Text {
            min_length: Some(1),
            max_length: Some(64)
        }
    ));
    assert_eq!(document.attribute_definitions[1].default_value, "No");
    assert!(!document.attribute_definitions[1].visible);
    assert!(matches!(
        document.attribute_definitions[2].kind,
        AttributeKindDocument::Integer {
            min: Some(-10),
            max: Some(100)
        }
    ));
    assert!(matches!(
        &document.attribute_definitions[3].kind,
        AttributeKindDocument::Number {
            precision: 3,
            min: Some(min),
            max: Some(max)
        } if min == "-1.250" && max == "99.500"
    ));
    assert!(matches!(
        &document.attribute_definitions[4].kind,
        AttributeKindDocument::Currency {
            currency,
            format: CurrencyFormatDocument::Code,
            precision: 2
        } if currency == "EUR"
    ));
    assert!(matches!(
        &document.attribute_definitions[5].kind,
        AttributeKindDocument::Choice { choices }
            if choices == &["Planned", "Active", "Done"]
    ));
    assert!(matches!(
        &document.attribute_definitions[6].kind,
        AttributeKindDocument::Date {
            presentation: DatePresentationDocument::Custom(presentation),
            min: None,
            max: Some(max)
        } if presentation == "dd MMM yyyy" && max == "2030-12-31"
    ));
    assert_eq!(
        document
            .work_packages
            .iter()
            .map(|package| (package.id.as_str(), package.hierarchy_code.as_str()))
            .collect::<Vec<_>>(),
        [
            ("00000000-0000-4000-8000-000000000101", "1"),
            ("00000000-0000-4000-8000-000000000102", "1.1")
        ]
    );
    assert_eq!(
        document.work_packages[1].attributes[0]
            .definition_id
            .as_str(),
        "00000000-0000-4000-8000-000000000007"
    );
    assert_eq!(
        document.work_packages[1].attributes[0].value.as_str(),
        "5 Feb 2027"
    );

    let encoded = encode(&document).unwrap();
    assert_eq!(encoded, POPULATED_GOLDEN_FIXTURE.as_bytes());
    assert_eq!(decode(&encoded).unwrap(), document);
}

#[test]
fn validates_schema_versions_on_decode_and_encode() {
    let unsupported = POPULATED_GOLDEN_FIXTURE.replace(
        "<schema_version>1</schema_version>",
        "<schema_version>3</schema_version>",
    );

    assert_eq!(
        decode(unsupported.as_bytes()),
        Err(NativeFileError::Schema(
            NativeSchemaError::UnsupportedSchemaVersion {
                found: 3,
                supported: 2,
            }
        ))
    );

    let mut document = decode(POPULATED_GOLDEN_FIXTURE.as_bytes()).unwrap();
    document.schema_version = 3;
    assert_eq!(
        encode(&document),
        Err(NativeFileError::Schema(
            NativeSchemaError::UnsupportedSchemaVersion {
                found: 3,
                supported: 2,
            }
        ))
    );
}

#[test]
fn maps_format_schema_and_root_failures_to_the_correct_categories() {
    assert!(matches!(
        decode(b"<NativeDocument>"),
        Err(NativeFileError::Format(_))
    ));
    assert!(matches!(
        decode(b"<Other><schema_version>1</schema_version></Other>"),
        Err(NativeFileError::Schema(
            NativeSchemaError::InvalidStructure(_)
        ))
    ));

    let unknown = POPULATED_GOLDEN_FIXTURE.replace(
        "<schema_version>1</schema_version>",
        "<schema_version>1</schema_version><future/>",
    );
    assert!(matches!(
        decode(unknown.as_bytes()),
        Err(NativeFileError::Schema(
            NativeSchemaError::InvalidStructure(_)
        ))
    ));

    let malformed_schema = POPULATED_GOLDEN_FIXTURE.replace(
        "<schema_version>1</schema_version>",
        "<schema_version>one</schema_version>",
    );
    assert!(matches!(
        decode(malformed_schema.as_bytes()),
        Err(NativeFileError::Schema(
            NativeSchemaError::MalformedSchemaVersion(_)
        ))
    ));
}

#[test]
fn rejects_duplicate_or_misplaced_declarations_and_doctypes() {
    let declaration = r#"<?xml version="1.0" encoding="UTF-8"?>"#;
    let doctype = "<!DOCTYPE NativeDocument>";
    decode(format!("{declaration}{POPULATED_GOLDEN_FIXTURE}").as_bytes()).unwrap();

    let invalid = [
        format!("{declaration}{declaration}{POPULATED_GOLDEN_FIXTURE}"),
        format!("{doctype}{POPULATED_GOLDEN_FIXTURE}"),
        format!("{declaration}{doctype}{POPULATED_GOLDEN_FIXTURE}"),
        format!("<!DOCTYPE NativeDocument garbage>{POPULATED_GOLDEN_FIXTURE}"),
        POPULATED_GOLDEN_FIXTURE.replacen(
            "<NativeDocument>",
            &format!("<NativeDocument>{declaration}"),
            1,
        ),
        POPULATED_GOLDEN_FIXTURE.replacen(
            "<NativeDocument>",
            &format!("<NativeDocument>{doctype}"),
            1,
        ),
        format!("{POPULATED_GOLDEN_FIXTURE}{doctype}"),
    ];

    for document in invalid {
        assert!(
            matches!(decode(document.as_bytes()), Err(NativeFileError::Format(_))),
            "{document}"
        );
    }
}

#[test]
fn rejects_reserved_xml_processing_instruction_targets() {
    for target in ["XML", "Xml"] {
        let instruction = format!("<?{target} version=\"1.0\"?>{POPULATED_GOLDEN_FIXTURE}");
        assert!(matches!(
            decode(instruction.as_bytes()),
            Err(NativeFileError::Format(_))
        ));
    }
}

#[test]
fn rejects_malformed_xml_declarations() {
    let invalid = [
        r#"<?xml version="1.1"?>"#,
        r#"<?xml encoding="UTF-8"?>"#,
        r#"<?xml version="1.0" version="1.0"?>"#,
        r#"<?xml version="1.0" standalone="yes" encoding="UTF-8"?>"#,
        r#"<?xml version="1.0" standalone="maybe"?>"#,
        r#"<?xml version="1.0" encoding="1UTF"?>"#,
        r#"<?xml version="1.0" future="x"?>"#,
    ];

    for declaration in invalid {
        let document = format!("{declaration}{POPULATED_GOLDEN_FIXTURE}");
        assert!(
            matches!(decode(document.as_bytes()), Err(NativeFileError::Format(_))),
            "{declaration}"
        );
    }
}

#[test]
fn rejects_forbidden_xml_characters_on_decode_and_encode() {
    let literal =
        POPULATED_GOLDEN_FIXTURE.replace("<name>Summary</name>", "<name>Summary\u{1}</name>");
    let reference =
        POPULATED_GOLDEN_FIXTURE.replace("<name>Summary</name>", "<name>Summary&#1;</name>");
    for document in [literal, reference] {
        assert!(matches!(
            decode(document.as_bytes()),
            Err(NativeFileError::Format(_))
        ));
    }

    let mut document = decode(POPULATED_GOLDEN_FIXTURE.as_bytes()).unwrap();
    document.attribute_definitions[0].name.push('\u{0}');
    assert!(matches!(encode(&document), Err(NativeFileError::Format(_))));
}

#[test]
fn rejects_attributes_on_every_element_kind() {
    let invalid = [
        POPULATED_GOLDEN_FIXTURE.replace("<NativeDocument>", r#"<NativeDocument future="true">"#),
        POPULATED_GOLDEN_FIXTURE.replace(
            "<attribute_definitions>",
            r#"<attribute_definitions future="true">"#,
        ),
        POPULATED_GOLDEN_FIXTURE.replace(
            "<id>00000000-0000-4000-8000-000000000001</id>",
            r#"<id future="true">00000000-0000-4000-8000-000000000001</id>"#,
        ),
        POPULATED_GOLDEN_FIXTURE.replace("<min/>", r#"<min future="true"/>"#),
    ];

    for document in invalid {
        assert!(matches!(
            decode(document.as_bytes()),
            Err(NativeFileError::Schema(
                NativeSchemaError::InvalidStructure(_)
            ))
        ));
    }
}

#[test]
fn rejects_all_top_level_cdata() {
    for cdata in ["<![CDATA[]]>", "<![CDATA[ ]]>", "<![CDATA[text]]>"] {
        let document = format!("{cdata}{POPULATED_GOLDEN_FIXTURE}");
        assert!(matches!(
            decode(document.as_bytes()),
            Err(NativeFileError::Format(_))
        ));
    }
}
