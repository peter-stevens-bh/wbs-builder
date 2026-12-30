//! Adapts native project documents to YAML.

use serde::de::IgnoredAny;

use super::{NativeDocument, NativeFileError};

/// Decodes a strict native YAML document and validates its schema version.
pub fn decode(bytes: &[u8]) -> Result<NativeDocument, NativeFileError> {
    serde_yaml::from_slice::<IgnoredAny>(bytes)
        .map_err(|error| NativeFileError::Format(error.to_string()))?;

    let deserializer = serde_yaml::Deserializer::from_slice(bytes);
    let document: NativeDocument =
        serde_yaml::with::singleton_map_recursive::deserialize(deserializer)
            .map_err(NativeFileError::from_schema_deserialization_error)?;
    document.validate_schema_version()?;
    Ok(document)
}

/// Encodes a native document as YAML after validating its schema version.
pub fn encode(document: &NativeDocument) -> Result<Vec<u8>, NativeFileError> {
    document.validate_schema_version()?;
    let mut output = Vec::new();
    let mut serializer = serde_yaml::Serializer::new(&mut output);
    serde_yaml::with::singleton_map_recursive::serialize(document, &mut serializer)
        .map_err(|error| NativeFileError::Format(error.to_string()))?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::{decode, encode};
    use crate::persistence::{
        AttributeKindDocument, CurrencyFormatDocument, DatePresentationDocument, NativeFileError,
        NativeSchemaError,
    };

    const POPULATED_GOLDEN_FIXTURE: &str = concat!(
        "schema_version: 1\n",
        "attribute_definitions:\n",
        "- id: 00000000-0000-4000-8000-000000000001\n",
        "  name: Summary\n",
        "  kind: text\n",
        "  settings:\n",
        "    min_length: 1\n",
        "    max_length: 64\n",
        "  visible: true\n",
        "  default_value: Planned\n",
        "- id: 00000000-0000-4000-8000-000000000002\n",
        "  name: Approved\n",
        "  kind: yes_no\n",
        "  settings: {}\n",
        "  visible: false\n",
        "  default_value: No\n",
        "- id: 00000000-0000-4000-8000-000000000003\n",
        "  name: Effort\n",
        "  kind: integer\n",
        "  settings:\n",
        "    min: -10\n",
        "    max: 100\n",
        "  visible: true\n",
        "  default_value: '0'\n",
        "- id: 00000000-0000-4000-8000-000000000004\n",
        "  name: Estimate\n",
        "  kind: number\n",
        "  settings:\n",
        "    precision: 3\n",
        "    min: '-1.250'\n",
        "    max: '99.500'\n",
        "  visible: true\n",
        "  default_value: '1.500'\n",
        "- id: 00000000-0000-4000-8000-000000000005\n",
        "  name: Budget\n",
        "  kind: currency\n",
        "  settings:\n",
        "    currency: EUR\n",
        "    format: code\n",
        "    precision: 2\n",
        "  visible: false\n",
        "  default_value: '0.00'\n",
        "- id: 00000000-0000-4000-8000-000000000006\n",
        "  name: State\n",
        "  kind: choice\n",
        "  settings:\n",
        "    choices:\n",
        "    - Planned\n",
        "    - Active\n",
        "    - Done\n",
        "  visible: true\n",
        "  default_value: Planned\n",
        "- id: 00000000-0000-4000-8000-000000000007\n",
        "  name: Due\n",
        "  kind: date\n",
        "  settings:\n",
        "    presentation:\n",
        "      custom: dd MMM yyyy\n",
        "    min: null\n",
        "    max: 2030-12-31\n",
        "  visible: true\n",
        "  default_value: 23 Dec 2026\n",
        "work_packages:\n",
        "- id: 00000000-0000-4000-8000-000000000101\n",
        "  hierarchy_code: '1'\n",
        "  attributes:\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000001\n",
        "    value: Phase one\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000002\n",
        "    value: Yes\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000003\n",
        "    value: '13'\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000004\n",
        "    value: '8.125'\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000005\n",
        "    value: '4200.00'\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000006\n",
        "    value: Active\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000007\n",
        "    value: 20 Jan 2027\n",
        "- id: 00000000-0000-4000-8000-000000000102\n",
        "  hierarchy_code: '1.1'\n",
        "  attributes:\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000007\n",
        "    value: 5 Feb 2027\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000006\n",
        "    value: Done\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000005\n",
        "    value: '750.50'\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000004\n",
        "    value: '2.250'\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000003\n",
        "    value: '3'\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000002\n",
        "    value: No\n",
        "  - definition_id: 00000000-0000-4000-8000-000000000001\n",
        "    value: Deliverable\n",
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
    fn maps_syntax_and_strict_schema_failures_to_the_correct_categories() {
        assert!(matches!(
            decode(b"schema_version: ["),
            Err(NativeFileError::Format(_))
        ));
        assert!(matches!(
            decode(b"schema_version: 1\nattribute_definitions: []\n"),
            Err(NativeFileError::Schema(
                NativeSchemaError::InvalidStructure(message)
            )) if message.contains("missing field `work_packages`")
        ));

        let unknown = POPULATED_GOLDEN_FIXTURE.replacen(
            "schema_version: 1\n",
            "schema_version: 1\nfuture: true\n",
            1,
        );
        assert!(matches!(
            decode(unknown.as_bytes()),
            Err(NativeFileError::Schema(
                NativeSchemaError::InvalidStructure(_)
            ))
        ));

        let unknown_setting = POPULATED_GOLDEN_FIXTURE.replacen(
            "    min_length: 1\n",
            "    min_length: 1\n    future: true\n",
            1,
        );
        assert!(matches!(
            decode(unknown_setting.as_bytes()),
            Err(NativeFileError::Schema(
                NativeSchemaError::InvalidStructure(_)
            ))
        ));
    }

    #[test]
    fn classifies_malformed_schema_versions_as_schema_failures() {
        let malformed =
            POPULATED_GOLDEN_FIXTURE.replacen("schema_version: 1", "schema_version: one", 1);

        assert!(matches!(
            decode(malformed.as_bytes()),
            Err(NativeFileError::Schema(
                NativeSchemaError::MalformedSchemaVersion(_)
            ))
        ));
    }

    #[test]
    fn validates_schema_versions_on_decode_and_encode() {
        let unsupported =
            POPULATED_GOLDEN_FIXTURE.replacen("schema_version: 1", "schema_version: 3", 1);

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
}
