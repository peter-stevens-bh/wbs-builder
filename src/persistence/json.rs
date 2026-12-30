//! Adapts native project documents to JSON.

use serde::de::IgnoredAny;
use serde_json::error::Category;

use super::{NativeDocument, NativeFileError};

/// Decodes a strict native JSON document and validates its schema version.
pub fn decode(bytes: &[u8]) -> Result<NativeDocument, NativeFileError> {
    serde_json::from_slice::<IgnoredAny>(bytes).map_err(|error| match error.classify() {
        Category::Syntax | Category::Data | Category::Eof => {
            NativeFileError::Format(error.to_string())
        }
        Category::Io => NativeFileError::Io(error.to_string()),
    })?;

    let document: NativeDocument =
        serde_json::from_slice(bytes).map_err(|error| match error.classify() {
            Category::Syntax | Category::Eof => NativeFileError::Format(error.to_string()),
            Category::Data => NativeFileError::from_schema_deserialization_error(error),
            Category::Io => NativeFileError::Io(error.to_string()),
        })?;
    document.validate_schema_version()?;
    Ok(document)
}

/// Encodes a native document as compact JSON after validating its schema version.
pub fn encode(document: &NativeDocument) -> Result<Vec<u8>, NativeFileError> {
    document.validate_schema_version()?;
    serde_json::to_vec(document).map_err(|error| match error.classify() {
        Category::Io => NativeFileError::Io(error.to_string()),
        Category::Syntax | Category::Data | Category::Eof => {
            NativeFileError::Format(error.to_string())
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{decode, encode};
    use crate::persistence::{NativeFileError, NativeSchemaError};

    const POPULATED_GOLDEN_FIXTURE: &str = concat!(
        r#"{"schema_version":1,"attribute_definitions":["#,
        r#"{"id":"00000000-0000-4000-8000-000000000001","name":"Summary","kind":"text","settings":{"min_length":1,"max_length":64},"visible":true,"default_value":"Planned"},"#,
        r#"{"id":"00000000-0000-4000-8000-000000000002","name":"Approved","kind":"yes_no","settings":{},"visible":false,"default_value":"No"},"#,
        r#"{"id":"00000000-0000-4000-8000-000000000003","name":"Effort","kind":"integer","settings":{"min":-10,"max":100},"visible":true,"default_value":"0"},"#,
        r#"{"id":"00000000-0000-4000-8000-000000000004","name":"Estimate","kind":"number","settings":{"precision":3,"min":"-1.250","max":"99.500"},"visible":true,"default_value":"1.500"},"#,
        r#"{"id":"00000000-0000-4000-8000-000000000005","name":"Budget","kind":"currency","settings":{"currency":"EUR","format":"code","precision":2},"visible":false,"default_value":"0.00"},"#,
        r#"{"id":"00000000-0000-4000-8000-000000000006","name":"State","kind":"choice","settings":{"choices":["Planned","Active","Done"]},"visible":true,"default_value":"Planned"},"#,
        r#"{"id":"00000000-0000-4000-8000-000000000007","name":"Due","kind":"date","settings":{"presentation":{"custom":"dd MMM yyyy"},"min":null,"max":"2030-12-31"},"visible":true,"default_value":"23 Dec 2026"}"#,
        r#"],"work_packages":["#,
        r#"{"id":"00000000-0000-4000-8000-000000000101","hierarchy_code":"1","attributes":["#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000001","value":"Phase one"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000002","value":"Yes"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000003","value":"13"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000004","value":"8.125"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000005","value":"4200.00"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000006","value":"Active"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000007","value":"20 Jan 2027"}]},"#,
        r#"{"id":"00000000-0000-4000-8000-000000000102","hierarchy_code":"1.1","attributes":["#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000007","value":"5 Feb 2027"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000006","value":"Done"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000005","value":"750.50"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000004","value":"2.250"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000003","value":"3"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000002","value":"No"},"#,
        r#"{"definition_id":"00000000-0000-4000-8000-000000000001","value":"Deliverable"}]}]}"#
    );

    #[test]
    fn populated_golden_fixture_round_trips_without_semantic_changes() {
        let document = decode(POPULATED_GOLDEN_FIXTURE.as_bytes()).unwrap();
        document.validate_schema_version().unwrap();

        assert_eq!(document.attribute_definitions.len(), 7);
        assert_eq!(document.work_packages.len(), 2);
        assert_eq!(
            document
                .work_packages
                .iter()
                .map(|package| package.hierarchy_code.as_str())
                .collect::<Vec<_>>(),
            ["1", "1.1"]
        );
        assert_eq!(
            document.work_packages[1].attributes[0]
                .definition_id
                .as_str(),
            "00000000-0000-4000-8000-000000000007"
        );

        let encoded = encode(&document).unwrap();
        assert_eq!(encoded, POPULATED_GOLDEN_FIXTURE.as_bytes());
        assert_eq!(decode(&encoded).unwrap(), document);
    }

    #[test]
    fn maps_syntax_and_strict_decode_failures_to_the_correct_categories() {
        assert!(matches!(
            decode(br#"{"schema_version":1"#),
            Err(NativeFileError::Format(_))
        ));
        let error = decode(br#"{"schema_version":1,"attribute_definitions":[]}"#).unwrap_err();
        assert!(matches!(
            error,
            NativeFileError::Schema(NativeSchemaError::InvalidStructure(message))
                if message.contains("missing field `work_packages`")
        ));
    }

    #[test]
    fn classifies_leading_zero_json_number_as_format_error() {
        assert!(matches!(
            decode(br#"{"schema_version":01}"#),
            Err(NativeFileError::Format(_))
        ));
    }

    #[test]
    fn classifies_valid_json_field_type_mismatch_as_schema_error() {
        let mismatch = POPULATED_GOLDEN_FIXTURE.replace(
            r#""default_value":"Planned""#,
            r#""default_value":999999999999999999999999999999999999999999"#,
        );

        assert!(matches!(
            decode(mismatch.as_bytes()),
            Err(NativeFileError::Schema(
                NativeSchemaError::InvalidStructure(_)
            ))
        ));
    }

    #[test]
    fn validates_schema_versions_on_decode_and_encode() {
        let unsupported =
            POPULATED_GOLDEN_FIXTURE.replace(r#""schema_version":1"#, r#""schema_version":3"#);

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
