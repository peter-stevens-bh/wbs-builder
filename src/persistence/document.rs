//! Defines the serializer-neutral native project document.

use crate::model::{AttributeDefinitions, WorkBreakdownStructure};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

use super::attribute_definition::document_from_definition;

/// The legacy schema version used when a document needs no schema-2 features.
///
/// Kept under its original name for existing callers; snapshots choose the
/// version from their contents.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;
/// The schema version that adds Hyperlink definitions.
pub const HYPERLINK_SCHEMA_VERSION: u32 = 2;
const SUPPORTED_SCHEMA_VERSIONS: [u32; 2] = [CURRENT_SCHEMA_VERSION, HYPERLINK_SCHEMA_VERSION];

/// A schema-neutral native project document.
///
/// Ordered vectors are part of the wire contract: definitions preserve their
/// configured order and work packages preserve authoritative preorder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeDocument {
    #[serde(deserialize_with = "deserialize_schema_version")]
    pub schema_version: u32,
    pub attribute_definitions: Vec<AttributeDefinitionDocument>,
    pub work_packages: Vec<WorkPackageDocument>,
}

impl NativeDocument {
    /// Captures the complete project model in stable persistence order.
    #[must_use]
    pub fn snapshot(
        definitions: &AttributeDefinitions,
        wbs: Option<&WorkBreakdownStructure>,
    ) -> Self {
        let attribute_definitions = definitions
            .as_slice()
            .iter()
            .map(document_from_definition)
            .collect();
        let work_packages = wbs
            .into_iter()
            .flat_map(WorkBreakdownStructure::iter)
            .map(|node| WorkPackageDocument {
                id: node.content.id().to_string(),
                hierarchy_code: node.content.hierarchy_code.to_string(),
                attributes: definitions
                    .as_slice()
                    .iter()
                    .map(|definition| AttributeValueDocument {
                        definition_id: definition.id.to_string(),
                        value: node.content.attributes()[&definition.id].clone(),
                    })
                    .collect(),
            })
            .collect();
        let schema_version =
            if definitions.as_slice().iter().any(|definition| {
                matches!(&definition.kind, crate::model::AttributeType::Hyperlink)
            }) {
                HYPERLINK_SCHEMA_VERSION
            } else {
                CURRENT_SCHEMA_VERSION
            };
        Self {
            schema_version,
            attribute_definitions,
            work_packages,
        }
    }

    /// Validates the wire schema version without performing semantic validation.
    pub fn validate_schema_version(&self) -> Result<(), NativeFileError> {
        if !SUPPORTED_SCHEMA_VERSIONS.contains(&self.schema_version) {
            Err(NativeFileError::Schema(
                NativeSchemaError::UnsupportedSchemaVersion {
                    found: self.schema_version,
                    supported: HYPERLINK_SCHEMA_VERSION,
                },
            ))
        } else {
            for definition in &self.attribute_definitions {
                if matches!(&definition.kind, AttributeKindDocument::Hyperlink {}) {
                    if self.schema_version == CURRENT_SCHEMA_VERSION {
                        return Err(NativeFileError::Schema(
                            NativeSchemaError::InvalidStructure(format!(
                                "schema_version 1 does not support Hyperlink attribute '{}'.",
                                definition.name
                            )),
                        ));
                    }
                    if !definition.default_value.is_empty() {
                        return Err(NativeFileError::Schema(
                            NativeSchemaError::InvalidStructure(format!(
                                "Hyperlink attribute '{}' must have an empty default_value.",
                                definition.name
                            )),
                        ));
                    }
                }
            }
            Ok(())
        }
    }
}

/// A serializer-neutral attribute definition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttributeDefinitionDocument {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub kind: AttributeKindDocument,
    pub visible: bool,
    pub default_value: String,
}

/// A tagged attribute kind and its strictly shaped settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "settings",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum AttributeKindDocument {
    Text {
        #[serde(deserialize_with = "deserialize_required_option")]
        min_length: Option<u32>,
        #[serde(deserialize_with = "deserialize_required_option")]
        max_length: Option<u32>,
    },
    YesNo {},
    Integer {
        #[serde(deserialize_with = "deserialize_required_option")]
        min: Option<i64>,
        #[serde(deserialize_with = "deserialize_required_option")]
        max: Option<i64>,
    },
    Number {
        precision: u32,
        #[serde(deserialize_with = "deserialize_required_option")]
        min: Option<String>,
        #[serde(deserialize_with = "deserialize_required_option")]
        max: Option<String>,
    },
    Currency {
        currency: String,
        format: CurrencyFormatDocument,
        precision: u32,
    },
    Choice {
        choices: Vec<String>,
    },
    Emoticon {
        options: Vec<EmoticonOptionDocument>,
    },
    Hyperlink {},
    Date {
        presentation: DatePresentationDocument,
        #[serde(deserialize_with = "deserialize_required_option")]
        min: Option<String>,
        #[serde(deserialize_with = "deserialize_required_option")]
        max: Option<String>,
    },
}

/// The persisted identity and presentation fields for one Emoticon option.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmoticonOptionDocument {
    pub id: String,
    pub emoticon: String,
    pub description: String,
}

/// The portable representation of currency presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurrencyFormatDocument {
    Symbol,
    Code,
}

/// The portable representation of date presentation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatePresentationDocument {
    Short,
    Medium,
    Long,
    Custom(String),
}

/// A serializer-neutral work package in authoritative hierarchy order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPackageDocument {
    pub id: String,
    pub hierarchy_code: String,
    pub attributes: Vec<AttributeValueDocument>,
}

/// A definition-keyed persisted work-package value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttributeValueDocument {
    pub definition_id: String,
    pub value: String,
}

/// A typed failure at a native-file persistence boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeFileError {
    Format(String),
    Schema(NativeSchemaError),
    Identity(String),
    Hierarchy(String),
    Reference(String),
    Value(String),
    Io(String),
    Cancelled,
}

impl NativeFileError {
    /// Classifies a successful syntactic parse that failed to decode the DTO.
    #[must_use]
    pub fn from_schema_deserialization_error(error: impl fmt::Display) -> Self {
        let message = error.to_string();
        if message.starts_with("missing field `schema_version`") {
            Self::Schema(NativeSchemaError::MissingSchemaVersion)
        } else if let Some(message) = message.strip_prefix(MALFORMED_SCHEMA_VERSION_PREFIX) {
            Self::Schema(NativeSchemaError::MalformedSchemaVersion(
                message.to_owned(),
            ))
        } else {
            Self::Schema(NativeSchemaError::InvalidStructure(message))
        }
    }

    /// Returns the user-readable error category.
    #[must_use]
    pub const fn category(&self) -> &'static str {
        match self {
            Self::Format(_) => "Format",
            Self::Schema(_) => "Schema",
            Self::Identity(_) => "Identity",
            Self::Hierarchy(_) => "Hierarchy",
            Self::Reference(_) => "Reference",
            Self::Value(_) => "Value",
            Self::Io(_) => "Io",
            Self::Cancelled => "Cancelled",
        }
    }
}

impl fmt::Display for NativeFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(message) => write!(formatter, "Format error: {message}"),
            Self::Schema(error) => write!(formatter, "Schema error: {error}"),
            Self::Identity(message) => write!(formatter, "Identity error: {message}"),
            Self::Hierarchy(message) => write!(formatter, "Hierarchy error: {message}"),
            Self::Reference(message) => write!(formatter, "Reference error: {message}"),
            Self::Value(message) => write!(formatter, "Value error: {message}"),
            Self::Io(message) => write!(formatter, "I/O error: {message}"),
            Self::Cancelled => formatter.write_str("Operation cancelled."),
        }
    }
}

impl std::error::Error for NativeFileError {}

/// A schema-specific persistence failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeSchemaError {
    MissingSchemaVersion,
    MalformedSchemaVersion(String),
    UnsupportedSchemaVersion { found: u32, supported: u32 },
    InvalidStructure(String),
}

impl fmt::Display for NativeSchemaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSchemaVersion => formatter.write_str("schema_version is missing."),
            Self::MalformedSchemaVersion(message) => {
                write!(formatter, "schema_version is malformed: {message}.")
            }
            Self::UnsupportedSchemaVersion { found, supported }
                if *supported == HYPERLINK_SCHEMA_VERSION =>
            {
                write!(
                    formatter,
                    "schema_version {found} is unsupported; supported versions are {CURRENT_SCHEMA_VERSION} and {supported}."
                )
            }
            Self::UnsupportedSchemaVersion { found, supported } => write!(
                formatter,
                "schema_version {found} is unsupported; expected version {supported}."
            ),
            Self::InvalidStructure(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for NativeSchemaError {}

fn deserialize_required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

const MALFORMED_SCHEMA_VERSION_PREFIX: &str = "malformed schema_version: ";

fn deserialize_schema_version<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    u32::deserialize(deserializer).map_err(|error| {
        <D::Error as serde::de::Error>::custom(format!("{MALFORMED_SCHEMA_VERSION_PREFIX}{error}"))
    })
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use serde_json::Value;

    use super::{
        AttributeKindDocument, AttributeValueDocument, CURRENT_SCHEMA_VERSION,
        HYPERLINK_SCHEMA_VERSION, NativeDocument, NativeFileError, NativeSchemaError,
        WorkPackageDocument,
    };
    use crate::persistence::{NativeFileFormat, ProjectCandidate, decode, encode};

    fn document_json(populated: bool, schema_version: Option<&str>) -> String {
        let mut document = String::from("{");
        if let Some(schema_version) = schema_version {
            write!(document, r#""schema_version":{schema_version},"#).unwrap();
        }
        if populated {
            document.push_str(
                r#""attribute_definitions":[{
                    "id":"8e80ae2e-c7ea-4a7f-aae2-1d42f8c1bce9",
                    "name":"Status",
                    "kind":"text",
                    "settings":{"min_length":1,"max_length":40},
                    "visible":true,
                    "default_value":""
                }],"work_packages":[{
                    "id":"c6cc80c8-5f3d-4c50-b76c-36c7a8ee94c0",
                    "hierarchy_code":"1",
                    "attributes":[{
                        "definition_id":"8e80ae2e-c7ea-4a7f-aae2-1d42f8c1bce9",
                        "value":"Open"
                    }]
                }]"#,
            );
        } else {
            document.push_str(r#""attribute_definitions":[],"work_packages":[]"#);
        }
        document.push('}');
        document
    }

    fn every_kind_document_json() -> String {
        format!(
            r#"{{
                "schema_version":{CURRENT_SCHEMA_VERSION},
                "attribute_definitions":[
                    {{"id":"1","name":"Text","kind":"text","settings":{{"min_length":1,"max_length":40}},"visible":true,"default_value":""}},
                    {{"id":"2","name":"YesNo","kind":"yes_no","settings":{{}},"visible":true,"default_value":"Yes"}},
                    {{"id":"3","name":"Integer","kind":"integer","settings":{{"min":-2,"max":8}},"visible":true,"default_value":"3"}},
                    {{"id":"4","name":"Number","kind":"number","settings":{{"precision":2,"min":"-1.50","max":"9.25"}},"visible":true,"default_value":"2.50"}},
                    {{"id":"5","name":"Currency","kind":"currency","settings":{{"currency":"USD","format":"symbol","precision":2}},"visible":true,"default_value":"12.00"}},
                    {{"id":"6","name":"Choice","kind":"choice","settings":{{"choices":["Open","Closed"]}},"visible":true,"default_value":"Open"}},
                    {{"id":"7","name":"Date","kind":"date","settings":{{"presentation":"medium","min":null,"max":"2028-12-31"}},"visible":true,"default_value":"2026-12-23"}}
                ],
                "work_packages":[]
            }}"#
        )
    }

    fn decode_document(input: &str) -> Result<NativeDocument, NativeFileError> {
        let document: NativeDocument = serde_json::from_str(input)
            .map_err(NativeFileError::from_schema_deserialization_error)?;
        document.validate_schema_version()?;
        Ok(document)
    }

    #[test]
    fn accepts_current_schema_version_for_empty_and_populated_documents() {
        for populated in [false, true] {
            let input = document_json(populated, Some(&CURRENT_SCHEMA_VERSION.to_string()));
            let document = decode_document(&input).unwrap();

            assert_eq!(document.schema_version, CURRENT_SCHEMA_VERSION);
            assert_eq!(!document.attribute_definitions.is_empty(), populated);
            assert_eq!(!document.work_packages.is_empty(), populated);
        }
    }

    #[test]
    fn rejects_missing_schema_version_for_empty_and_populated_documents() {
        for populated in [false, true] {
            let error = decode_document(&document_json(populated, None)).unwrap_err();

            assert_eq!(
                error,
                NativeFileError::Schema(NativeSchemaError::MissingSchemaVersion)
            );
        }
    }

    #[test]
    fn rejects_malformed_schema_version_for_empty_and_populated_documents() {
        for malformed in [r#""1""#, "1.5", "null", "-1", "true"] {
            for populated in [false, true] {
                let error =
                    decode_document(&document_json(populated, Some(malformed))).unwrap_err();

                assert!(matches!(
                    error,
                    NativeFileError::Schema(NativeSchemaError::MalformedSchemaVersion(_))
                ));
            }
        }
    }

    #[test]
    fn rejects_unsupported_schema_version_for_empty_and_populated_documents() {
        for unsupported in [0, HYPERLINK_SCHEMA_VERSION + 1] {
            for populated in [false, true] {
                let error =
                    decode_document(&document_json(populated, Some(&unsupported.to_string())))
                        .unwrap_err();

                assert_eq!(
                    error,
                    NativeFileError::Schema(NativeSchemaError::UnsupportedSchemaVersion {
                        found: unsupported,
                        supported: HYPERLINK_SCHEMA_VERSION,
                    })
                );
            }
        }
    }

    #[test]
    fn accepts_schema_two_and_rejects_hyperlink_in_schema_one_or_with_a_default() {
        let schema_one = r#"{
            "schema_version":1,
            "attribute_definitions":[{
                "id":"00000000-0000-4000-8000-000000000001",
                "name":"Reference",
                "kind":"hyperlink",
                "settings":{},
                "visible":true,
                "default_value":""
            }],
            "work_packages":[]
        }"#;
        let mut schema_two = schema_one.replace(r#""schema_version":1"#, r#""schema_version":2"#);

        assert!(matches!(
            decode_document(schema_one),
            Err(NativeFileError::Schema(
                NativeSchemaError::InvalidStructure(_)
            ))
        ));
        assert_eq!(decode_document(&schema_two).unwrap().schema_version, 2);

        let mut missing_settings: serde_json::Value = serde_json::from_str(&schema_two).unwrap();
        missing_settings["attribute_definitions"][0]
            .as_object_mut()
            .unwrap()
            .remove("settings");
        assert!(serde_json::from_value::<NativeDocument>(missing_settings).is_err());

        let mut unknown_settings: serde_json::Value = serde_json::from_str(&schema_two).unwrap();
        unknown_settings["attribute_definitions"][0]["settings"]["future"] =
            serde_json::Value::Bool(true);
        assert!(serde_json::from_value::<NativeDocument>(unknown_settings).is_err());

        schema_two = schema_two.replace(
            r#""default_value":""#,
            r#""default_value":"H1:5:0:4e6f746573""#,
        );
        assert!(matches!(
            decode_document(&schema_two),
            Err(NativeFileError::Schema(
                NativeSchemaError::InvalidStructure(_)
            ))
        ));

        let mut schema_two_without_hyperlink = document_json(false, Some("2"));
        assert_eq!(
            decode_document(&schema_two_without_hyperlink)
                .unwrap()
                .schema_version,
            HYPERLINK_SCHEMA_VERSION
        );
        schema_two_without_hyperlink = schema_two_without_hyperlink.replace(
            r#""attribute_definitions":[],"work_packages":[]}"#,
            r#""attribute_definitions":[{"id":"00000000-0000-4000-8000-000000000001","name":"Reference","kind":"hyperlink","visible":true,"default_value":""}],"work_packages":[]}"#,
        );
        assert!(decode_document(&schema_two_without_hyperlink).is_err());
    }

    #[test]
    fn rejects_unknown_fields_at_every_dto_boundary() {
        let base: Value = serde_json::from_str(&document_json(
            true,
            Some(&CURRENT_SCHEMA_VERSION.to_string()),
        ))
        .unwrap();
        let mutations: [fn(&mut Value); 6] = [
            |value| {
                value["future"] = Value::Bool(true);
            },
            |value| {
                value["attribute_definitions"][0]["future"] = Value::Bool(true);
            },
            |value| {
                value["attribute_definitions"][0]["settings"]["future"] = Value::Bool(true);
            },
            |value| {
                value["work_packages"][0]["future"] = Value::Bool(true);
            },
            |value| {
                value["work_packages"][0]["attributes"][0]["future"] = Value::Bool(true);
            },
            |value| {
                value["attribute_definitions"][0]["settings"] = serde_json::json!({
                    "min_length": 1,
                    "max_length": 40,
                    "future": true
                });
            },
        ];

        for mutate in mutations {
            let mut candidate = base.clone();
            mutate(&mut candidate);
            assert!(serde_json::from_value::<NativeDocument>(candidate).is_err());
        }
    }

    #[test]
    fn requires_every_document_dto_field() {
        let base: Value = serde_json::from_str(&document_json(
            true,
            Some(&CURRENT_SCHEMA_VERSION.to_string()),
        ))
        .unwrap();
        let paths = [
            "/schema_version",
            "/attribute_definitions",
            "/work_packages",
            "/attribute_definitions/0/id",
            "/attribute_definitions/0/name",
            "/attribute_definitions/0/kind",
            "/attribute_definitions/0/settings",
            "/attribute_definitions/0/visible",
            "/attribute_definitions/0/default_value",
            "/work_packages/0/id",
            "/work_packages/0/hierarchy_code",
            "/work_packages/0/attributes",
            "/work_packages/0/attributes/0/definition_id",
            "/work_packages/0/attributes/0/value",
        ];

        for path in paths {
            let mut candidate = base.clone();
            assert!(candidate.pointer_mut(path).is_some());
            let (parent_path, field) = path.rsplit_once('/').unwrap();
            let parent = candidate.pointer_mut(parent_path).unwrap();
            parent.as_object_mut().unwrap().remove(field);
            assert!(
                serde_json::from_value::<NativeDocument>(candidate).is_err(),
                "{path} unexpectedly remained optional"
            );
        }
    }

    #[test]
    fn decodes_every_tagged_definition_kind_and_preserves_field_order() {
        let document: NativeDocument = serde_json::from_str(&every_kind_document_json()).unwrap();

        assert!(matches!(
            document.attribute_definitions[0].kind,
            AttributeKindDocument::Text { .. }
        ));
        assert!(matches!(
            document.attribute_definitions[6].kind,
            AttributeKindDocument::Date { .. }
        ));

        let serialized = serde_json::to_string(&document).unwrap();
        assert_eq!(
            &serialized[..serialized.find(r#","visible""#).unwrap()],
            concat!(
                r#"{"schema_version":1,"attribute_definitions":[{"id":"1","name":"Text","#,
                r#""kind":"text","settings":{"min_length":1,"max_length":40}"#
            )
        );
        assert_eq!(
            serde_json::from_str::<NativeDocument>(&serialized).unwrap(),
            document
        );
    }

    #[test]
    fn preserves_work_package_preorder_serialization() {
        let mut value: Value = serde_json::from_str(&document_json(
            true,
            Some(&CURRENT_SCHEMA_VERSION.to_string()),
        ))
        .unwrap();
        value["work_packages"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": "78b2dce4-0c28-49c0-bdc9-f149ea9f5d33",
                "hierarchy_code": "1.1",
                "attributes": [{
                    "definition_id": "8e80ae2e-c7ea-4a7f-aae2-1d42f8c1bce9",
                    "value": "Closed"
                }]
            }));

        let document: NativeDocument = serde_json::from_value(value).unwrap();
        let serialized = serde_json::to_string(&document).unwrap();
        let reparsed: NativeDocument = serde_json::from_str(&serialized).unwrap();

        assert_eq!(
            reparsed
                .work_packages
                .iter()
                .map(|package| package.hierarchy_code.as_str())
                .collect::<Vec<_>>(),
            ["1", "1.1"]
        );
        assert_eq!(reparsed, document);
    }

    #[test]
    fn snapshots_complete_project_semantics_in_definition_and_preorder() {
        let mut document: NativeDocument =
            serde_json::from_str(&every_kind_document_json()).unwrap();
        let definition_ids = [
            "10000000-0000-4000-8000-000000000001",
            "10000000-0000-4000-8000-000000000002",
            "10000000-0000-4000-8000-000000000003",
            "10000000-0000-4000-8000-000000000004",
            "10000000-0000-4000-8000-000000000005",
            "10000000-0000-4000-8000-000000000006",
            "10000000-0000-4000-8000-000000000007",
        ];
        for (definition, id) in document
            .attribute_definitions
            .iter_mut()
            .zip(definition_ids)
        {
            definition.id = id.to_owned();
        }
        document.attribute_definitions[0].visible = false;
        let values = ["Alpha", "Yes", "3", "2.50", "12.00", "Open", "2026-12-23"];
        document.work_packages = [
            ("1", "20000000-0000-4000-8000-000000000001"),
            ("1.1", "20000000-0000-4000-8000-000000000002"),
        ]
        .into_iter()
        .map(|(hierarchy_code, id)| WorkPackageDocument {
            id: id.into(),
            hierarchy_code: hierarchy_code.into(),
            attributes: definition_ids
                .into_iter()
                .zip(values)
                .map(|(definition_id, value)| AttributeValueDocument {
                    definition_id: definition_id.into(),
                    value: value.into(),
                })
                .collect(),
        })
        .collect();

        let candidate = ProjectCandidate::try_from(document.clone()).unwrap();
        let snapshot = NativeDocument::snapshot(candidate.definitions(), candidate.wbs());

        assert_eq!(snapshot, document);
        for format in [
            NativeFileFormat::Json,
            NativeFileFormat::Xml,
            NativeFileFormat::Yaml,
        ] {
            let bytes = encode(format, &snapshot).unwrap();
            let reopened = decode(format, &bytes).unwrap();
            assert_eq!(reopened, document, "{format:?} changed the snapshot");
            assert!(ProjectCandidate::try_from(reopened).is_ok());
        }
    }

    #[test]
    fn requires_every_kind_specific_setting() {
        let base: Value = serde_json::from_str(&every_kind_document_json()).unwrap();
        let fields = [
            (0, "min_length"),
            (0, "max_length"),
            (2, "min"),
            (2, "max"),
            (3, "precision"),
            (3, "min"),
            (3, "max"),
            (4, "currency"),
            (4, "format"),
            (4, "precision"),
            (5, "choices"),
            (6, "presentation"),
            (6, "min"),
            (6, "max"),
        ];

        for (index, field) in fields {
            let mut candidate = base.clone();
            candidate["attribute_definitions"][index]["settings"]
                .as_object_mut()
                .unwrap()
                .remove(field);
            assert!(
                serde_json::from_value::<NativeDocument>(candidate).is_err(),
                "definition {index} setting {field} unexpectedly remained optional"
            );
        }
    }

    #[test]
    fn reports_native_file_error_categories_with_messages() {
        let errors = [
            NativeFileError::Format("bad syntax".into()),
            NativeFileError::Schema(NativeSchemaError::InvalidStructure("bad structure".into())),
            NativeFileError::Identity("bad identity".into()),
            NativeFileError::Hierarchy("bad hierarchy".into()),
            NativeFileError::Reference("bad reference".into()),
            NativeFileError::Value("bad value".into()),
            NativeFileError::Io("bad I/O".into()),
            NativeFileError::Cancelled,
        ];
        let categories = [
            "Format",
            "Schema",
            "Identity",
            "Hierarchy",
            "Reference",
            "Value",
            "Io",
            "Cancelled",
        ];

        for (error, category) in errors.into_iter().zip(categories) {
            assert_eq!(error.category(), category);
            assert!(!error.to_string().is_empty());
        }
        assert_eq!(
            NativeFileError::Format("bad syntax".into()).to_string(),
            "Format error: bad syntax"
        );
        assert_eq!(
            NativeFileError::Schema(NativeSchemaError::MissingSchemaVersion).to_string(),
            "Schema error: schema_version is missing."
        );
        assert_eq!(
            NativeFileError::Schema(NativeSchemaError::MalformedSchemaVersion(
                "bad version".into()
            ))
            .to_string(),
            "Schema error: schema_version is malformed: bad version."
        );
        assert_eq!(
            NativeFileError::Schema(NativeSchemaError::UnsupportedSchemaVersion {
                found: 3,
                supported: 2,
            })
            .to_string(),
            "Schema error: schema_version 3 is unsupported; supported versions are 1 and 2."
        );
        assert_eq!(
            NativeFileError::Schema(NativeSchemaError::UnsupportedSchemaVersion {
                found: 2,
                supported: 1,
            })
            .to_string(),
            "Schema error: schema_version 2 is unsupported; expected version 1."
        );
    }
}
