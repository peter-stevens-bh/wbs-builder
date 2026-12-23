//! Validates complete native documents and restores project candidates.

use std::collections::{HashMap, HashSet};

use rust_decimal::Decimal;

use crate::model::{
    AttributeDefinition, AttributeDefinitions, AttributeId, AttributeType, CurrencyFormat,
    DatePresentation, HierarchyCode, WorkBreakdownStructure, WorkPackageData, WorkPackageId,
};

use super::{
    AttributeDefinitionDocument, AttributeKindDocument, CurrencyFormatDocument,
    DatePresentationDocument, NativeDocument, NativeFileError, WorkPackageDocument,
};

/// A fully validated native project ready for one atomic state replacement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectCandidate {
    definitions: AttributeDefinitions,
    wbs: Option<WorkBreakdownStructure>,
}

impl ProjectCandidate {
    /// Returns the restored ordered attribute definitions.
    #[must_use]
    pub const fn definitions(&self) -> &AttributeDefinitions {
        &self.definitions
    }

    /// Returns the restored work breakdown, or `None` for an empty/package-free project.
    #[must_use]
    pub const fn wbs(&self) -> Option<&WorkBreakdownStructure> {
        self.wbs.as_ref()
    }

    /// Consumes the candidate into the values committed by project state.
    #[must_use]
    pub fn into_parts(self) -> (AttributeDefinitions, Option<WorkBreakdownStructure>) {
        (self.definitions, self.wbs)
    }
}

impl TryFrom<NativeDocument> for ProjectCandidate {
    type Error = NativeFileError;

    fn try_from(document: NativeDocument) -> Result<Self, Self::Error> {
        document.validate_schema_version()?;
        let definitions = restore_definitions(document.attribute_definitions)?;
        let packages = restore_packages(document.work_packages, &definitions)?;
        let wbs = if packages.is_empty() {
            None
        } else {
            Some(
                WorkBreakdownStructure::from_persisted(definitions.clone(), packages)
                    .map_err(|error| NativeFileError::Hierarchy(error.to_string()))?,
            )
        };
        Ok(Self { definitions, wbs })
    }
}

/// Validates and restores one complete native project document.
pub fn validate_document(document: NativeDocument) -> Result<ProjectCandidate, NativeFileError> {
    ProjectCandidate::try_from(document)
}

/// Validates and restores one complete native project document.
pub fn validate(document: NativeDocument) -> Result<ProjectCandidate, NativeFileError> {
    validate_document(document)
}

fn restore_definitions(
    documents: Vec<AttributeDefinitionDocument>,
) -> Result<AttributeDefinitions, NativeFileError> {
    let mut seen = HashSet::with_capacity(documents.len());
    let documents = documents
        .into_iter()
        .map(|document| {
            let id = AttributeId::from_persisted(&document.id).map_err(|error| {
                NativeFileError::Identity(format!(
                    "attribute definition ID '{}' is invalid: {error}",
                    document.id
                ))
            })?;
            if !seen.insert(id) {
                return Err(NativeFileError::Identity(format!(
                    "attribute definition ID '{id}' appears more than once."
                )));
            }
            Ok((id, document))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let definitions = documents
        .into_iter()
        .map(|(id, document)| restore_definition(id, document))
        .collect::<Result<Vec<_>, _>>()?;
    AttributeDefinitions::from_persisted(definitions)
        .map_err(|error| NativeFileError::Value(error.to_string()))
}

fn restore_definition(
    id: AttributeId,
    document: AttributeDefinitionDocument,
) -> Result<AttributeDefinition, NativeFileError> {
    let kind = restore_kind(&document.name, document.kind)?;
    Ok(AttributeDefinition {
        id,
        name: document.name,
        kind,
        visible: document.visible,
        default_value: document.default_value,
    })
}

fn restore_kind(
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

fn restore_packages(
    documents: Vec<WorkPackageDocument>,
    definitions: &AttributeDefinitions,
) -> Result<Vec<WorkPackageData>, NativeFileError> {
    let mut seen = HashSet::with_capacity(documents.len());
    let identified = documents
        .into_iter()
        .map(|document| {
            let id = WorkPackageId::from_persisted(&document.id).map_err(|error| {
                NativeFileError::Identity(format!(
                    "work package ID '{}' is invalid: {error}",
                    document.id
                ))
            })?;
            if !seen.insert(id) {
                return Err(NativeFileError::Identity(format!(
                    "work package ID '{id}' appears more than once."
                )));
            }
            Ok((id, document))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let typed = identified
        .into_iter()
        .map(|(id, document)| {
            let hierarchy_code =
                HierarchyCode::parse(&document.hierarchy_code).map_err(|error| {
                    NativeFileError::Hierarchy(format!(
                        "work package ID '{id}' has invalid hierarchy: {error}"
                    ))
                })?;
            let package = WorkPackageData::from_persisted(id, hierarchy_code, HashMap::new())
                .map_err(|error| NativeFileError::Hierarchy(error.to_string()))?;
            Ok((package, document.attributes))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let hierarchy = typed
        .iter()
        .map(|(package, _)| package.clone())
        .collect::<Vec<_>>();
    if !hierarchy.is_empty() {
        WorkBreakdownStructure::from_persisted(AttributeDefinitions::default(), hierarchy)
            .map_err(|error| NativeFileError::Hierarchy(error.to_string()))?;
    }

    let mut packages = Vec::with_capacity(typed.len());
    for (package, documents) in typed {
        let attributes = restore_values(package.hierarchy_code(), documents, definitions)?;
        packages.push(
            WorkPackageData::from_persisted(
                package.id(),
                package.hierarchy_code().clone(),
                attributes,
            )
            .map_err(|error| NativeFileError::Hierarchy(error.to_string()))?,
        );
    }
    Ok(packages)
}

fn restore_values(
    code: &HierarchyCode,
    documents: Vec<super::AttributeValueDocument>,
    definitions: &AttributeDefinitions,
) -> Result<HashMap<AttributeId, String>, NativeFileError> {
    let by_id = definitions
        .as_slice()
        .iter()
        .map(|definition| (definition.id, definition))
        .collect::<HashMap<_, _>>();
    let mut seen = HashSet::with_capacity(documents.len());
    let mut parsed = Vec::with_capacity(documents.len());
    for document in documents {
        let id = AttributeId::from_persisted(&document.definition_id).map_err(|error| {
            NativeFileError::Identity(format!(
                "attribute reference '{}' is invalid: {error}",
                document.definition_id
            ))
        })?;
        if !seen.insert(id) {
            return Err(NativeFileError::Value(format!(
                "work package '{code}' has more than one value for attribute '{id}'."
            )));
        }
        if !by_id.contains_key(&id) {
            return Err(NativeFileError::Reference(format!(
                "work package '{code}' references undefined attribute '{id}'."
            )));
        }
        parsed.push((id, document.value));
    }
    if parsed.len() != definitions.as_slice().len() {
        return Err(NativeFileError::Value(format!(
            "work package '{code}' has {} attribute values; expected {}.",
            parsed.len(),
            definitions.as_slice().len()
        )));
    }

    let mut values = HashMap::with_capacity(parsed.len());
    for (id, raw) in parsed {
        let definition = by_id
            .get(&id)
            .expect("all references were validated before values");
        let value = definition.normalize_value(&raw).map_err(|error| {
            NativeFileError::Value(format!(
                "work package '{code}' has invalid value for attribute '{}': {error}",
                definition.name
            ))
        })?;
        values.insert(id, value);
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::{ProjectCandidate, validate_document};
    use crate::model::{AttributeId, AttributeType, HierarchyCode, WorkPackageId};
    use crate::persistence::{
        AttributeDefinitionDocument, AttributeKindDocument, AttributeValueDocument,
        CURRENT_SCHEMA_VERSION, CurrencyFormatDocument, DatePresentationDocument, NativeDocument,
        NativeFileError, WorkPackageDocument,
    };

    const DEFINITION_ID: &str = "00000000-0000-4000-8000-000000000001";
    const OTHER_DEFINITION_ID: &str = "00000000-0000-4000-8000-000000000002";
    const ROOT_ID: &str = "00000000-0000-4000-8000-000000000101";
    const CHILD_ID: &str = "00000000-0000-4000-8000-000000000102";
    const GRANDCHILD_ID: &str = "00000000-0000-4000-8000-000000000103";

    fn document(
        definitions: Vec<AttributeDefinitionDocument>,
        packages: Vec<WorkPackageDocument>,
    ) -> NativeDocument {
        NativeDocument {
            schema_version: CURRENT_SCHEMA_VERSION,
            attribute_definitions: definitions,
            work_packages: packages,
        }
    }

    fn definition(id: &str, name: &str) -> AttributeDefinitionDocument {
        AttributeDefinitionDocument {
            id: id.into(),
            name: name.into(),
            kind: AttributeKindDocument::YesNo {},
            visible: true,
            default_value: "No".into(),
        }
    }

    fn package(id: &str, hierarchy_code: &str, value: &str) -> WorkPackageDocument {
        WorkPackageDocument {
            id: id.into(),
            hierarchy_code: hierarchy_code.into(),
            attributes: vec![AttributeValueDocument {
                definition_id: DEFINITION_ID.into(),
                value: value.into(),
            }],
        }
    }

    fn populated_document() -> NativeDocument {
        document(
            vec![definition(DEFINITION_ID, "Complete")],
            vec![
                package(ROOT_ID, "1", "false"),
                package(CHILD_ID, "1.1", "true"),
            ],
        )
    }

    fn assert_category<T: std::fmt::Debug>(result: Result<T, NativeFileError>, expected: &str) {
        let error = result.expect_err("document unexpectedly validated");
        assert_eq!(error.category(), expected, "{error}");
    }

    #[test]
    fn restores_populated_definition_only_and_empty_candidates() {
        let populated = validate_document(populated_document()).unwrap();
        assert_eq!(populated.definitions().as_slice().len(), 1);
        let wbs = populated.wbs().expect("populated candidate has a WBS");
        assert_eq!(wbs.attribute_names(), ["Complete"]);
        assert_eq!(
            wbs.iter().map(|node| node.content.id()).collect::<Vec<_>>(),
            [
                WorkPackageId::from_str(ROOT_ID).unwrap(),
                WorkPackageId::from_str(CHILD_ID).unwrap(),
            ]
        );
        assert_eq!(
            wbs.attribute(&HierarchyCode::parse("1.1").unwrap(), "Complete"),
            Some("Yes")
        );

        let definition_only = validate_document(document(
            vec![definition(DEFINITION_ID, "Complete")],
            vec![],
        ))
        .unwrap();
        assert_eq!(definition_only.definitions().as_slice().len(), 1);
        assert!(definition_only.wbs().is_none());

        let empty = validate_document(document(vec![], vec![])).unwrap();
        assert!(empty.definitions().as_slice().is_empty());
        assert!(empty.wbs().is_none());
    }

    #[test]
    fn every_format_round_trips_full_open_candidates_for_all_supported_project_shapes() {
        use crate::persistence::{NativeFileFormat, decode, encode};

        let documents = [
            populated_document(),
            document(vec![definition(DEFINITION_ID, "Complete")], vec![]),
            document(vec![], vec![]),
        ];
        for source in documents {
            let expected = validate_document(source.clone()).unwrap();
            for format in [
                NativeFileFormat::Json,
                NativeFileFormat::Xml,
                NativeFileFormat::Yaml,
            ] {
                let snapshot = crate::persistence::NativeDocument::snapshot(
                    expected.definitions(),
                    expected.wbs(),
                );
                let bytes = encode(format, &snapshot).unwrap();
                let actual = validate_document(decode(format, &bytes).unwrap()).unwrap();
                assert_eq!(actual, expected, "format {format:?}");
            }
        }
    }

    #[test]
    fn rejects_unsupported_schema_before_restoring_domain_state() {
        let mut document = populated_document();
        document.schema_version += 1;

        assert_category(validate_document(document), "Schema");
    }

    #[test]
    fn separates_definition_and_package_identity_sets() {
        let mut duplicate_definition = populated_document();
        duplicate_definition
            .attribute_definitions
            .push(definition(DEFINITION_ID, "Other"));
        assert_category(validate_document(duplicate_definition), "Identity");

        let mut duplicate_package = populated_document();
        duplicate_package
            .work_packages
            .push(package(ROOT_ID, "1.2", "No"));
        assert_category(validate_document(duplicate_package), "Identity");

        let mut cross_kind_equal = populated_document();
        cross_kind_equal.work_packages[0].id = DEFINITION_ID.into();
        assert!(validate_document(cross_kind_equal).is_ok());
    }

    #[test]
    fn rejects_invalid_uuid_identities_at_every_reference_boundary() {
        let mut invalid_definition = populated_document();
        invalid_definition.attribute_definitions[0].id = "not-a-uuid".into();
        assert_category(validate_document(invalid_definition), "Identity");

        let mut invalid_package = populated_document();
        invalid_package.work_packages[0].id = "not-a-uuid".into();
        assert_category(validate_document(invalid_package), "Identity");

        let mut invalid_reference = populated_document();
        invalid_reference.work_packages[0].attributes[0].definition_id = "not-a-uuid".into();
        assert_category(validate_document(invalid_reference), "Identity");
    }

    #[test]
    fn restores_valid_hierarchy_and_rejects_every_invalid_shape() {
        let cases = [
            vec![package(ROOT_ID, "bad", "No")],
            vec![package(ROOT_ID, "1", "No"), package(CHILD_ID, "1", "No")],
            vec![package(ROOT_ID, "1.1", "No")],
            vec![package(ROOT_ID, "1", "No"), package(CHILD_ID, "2", "No")],
            vec![
                package(ROOT_ID, "1", "No"),
                package(CHILD_ID, "1.1", "No"),
                package(GRANDCHILD_ID, "1.2", "No"),
                package("00000000-0000-4000-8000-000000000104", "1.1.1", "No"),
            ],
        ];

        for packages in cases {
            assert_category(
                validate_document(document(
                    vec![definition(DEFINITION_ID, "Complete")],
                    packages,
                )),
                "Hierarchy",
            );
        }
    }

    #[test]
    fn restores_every_supported_definition_kind() {
        let definitions = vec![
            AttributeDefinitionDocument {
                id: DEFINITION_ID.into(),
                name: "Text".into(),
                kind: AttributeKindDocument::Text {
                    min_length: Some(1),
                    max_length: Some(20),
                },
                visible: true,
                default_value: String::new(),
            },
            kind_definition(2, "Flag", AttributeKindDocument::YesNo {}, "Yes"),
            kind_definition(
                3,
                "Count",
                AttributeKindDocument::Integer {
                    min: Some(-2),
                    max: Some(8),
                },
                "3",
            ),
            kind_definition(
                4,
                "Estimate",
                AttributeKindDocument::Number {
                    precision: 2,
                    min: Some("-1.50".into()),
                    max: Some("9.25".into()),
                },
                "2.5",
            ),
            kind_definition(
                5,
                "Budget",
                AttributeKindDocument::Currency {
                    currency: "EUR".into(),
                    format: CurrencyFormatDocument::Code,
                    precision: 2,
                },
                "12.00",
            ),
            kind_definition(
                6,
                "State",
                AttributeKindDocument::Choice {
                    choices: vec!["Open".into(), "Closed".into()],
                },
                " open ",
            ),
            kind_definition(
                7,
                "Due",
                AttributeKindDocument::Date {
                    presentation: DatePresentationDocument::Custom("dd-mm-yyyy".into()),
                    min: Some("2026-01-01".into()),
                    max: Some("2028-12-31".into()),
                },
                "2026-12-23",
            ),
        ];

        let candidate = validate_document(document(definitions, vec![])).unwrap();
        assert_eq!(candidate.definitions().as_slice().len(), 7);
        assert!(matches!(
            candidate.definitions().as_slice()[0].kind,
            AttributeType::Text {
                min_length: Some(1),
                max_length: Some(20)
            }
        ));
        assert_eq!(candidate.definitions().as_slice()[3].default_value, "2.50");
        assert_eq!(candidate.definitions().as_slice()[5].default_value, "Open");
    }

    #[test]
    fn rejects_invalid_names_settings_and_defaults_for_every_kind() {
        let invalid = vec![
            definition(DEFINITION_ID, " "),
            AttributeDefinitionDocument {
                kind: AttributeKindDocument::Text {
                    min_length: None,
                    max_length: None,
                },
                default_value: "Unexpected".into(),
                ..definition(DEFINITION_ID, "Text")
            },
            kind_definition(
                1,
                "Text",
                AttributeKindDocument::Text {
                    min_length: Some(4),
                    max_length: Some(3),
                },
                "",
            ),
            kind_definition(1, "Flag", AttributeKindDocument::YesNo {}, "Maybe"),
            kind_definition(
                1,
                "Integer",
                AttributeKindDocument::Integer {
                    min: Some(10),
                    max: Some(0),
                },
                "0",
            ),
            kind_definition(
                1,
                "Integer",
                AttributeKindDocument::Integer {
                    min: Some(0),
                    max: Some(10),
                },
                "11",
            ),
            kind_definition(
                1,
                "Number",
                AttributeKindDocument::Number {
                    precision: 10,
                    min: None,
                    max: None,
                },
                "",
            ),
            kind_definition(
                1,
                "Number",
                AttributeKindDocument::Number {
                    precision: 2,
                    min: None,
                    max: None,
                },
                "not-a-number",
            ),
            kind_definition(
                1,
                "Number",
                AttributeKindDocument::Number {
                    precision: 2,
                    min: Some("not-a-number".into()),
                    max: None,
                },
                "",
            ),
            kind_definition(
                1,
                "Currency",
                AttributeKindDocument::Currency {
                    currency: "ZZZ".into(),
                    format: CurrencyFormatDocument::Symbol,
                    precision: 2,
                },
                "0.00",
            ),
            kind_definition(
                1,
                "Currency",
                AttributeKindDocument::Currency {
                    currency: "USD".into(),
                    format: CurrencyFormatDocument::Symbol,
                    precision: 2,
                },
                "not-a-number",
            ),
            kind_definition(
                1,
                "Currency",
                AttributeKindDocument::Currency {
                    currency: "USD".into(),
                    format: CurrencyFormatDocument::Symbol,
                    precision: 1,
                },
                "0.0",
            ),
            kind_definition(
                1,
                "Choice",
                AttributeKindDocument::Choice {
                    choices: Vec::new(),
                },
                "",
            ),
            kind_definition(
                1,
                "Choice",
                AttributeKindDocument::Choice {
                    choices: vec!["Open".into(), "open".into()],
                },
                "",
            ),
            kind_definition(
                1,
                "Choice",
                AttributeKindDocument::Choice {
                    choices: vec!["Open".into()],
                },
                "Closed",
            ),
            kind_definition(
                1,
                "Date",
                AttributeKindDocument::Date {
                    presentation: DatePresentationDocument::Custom("MM-DD".into()),
                    min: None,
                    max: None,
                },
                "",
            ),
            kind_definition(
                1,
                "Date",
                AttributeKindDocument::Date {
                    presentation: DatePresentationDocument::Medium,
                    min: Some("2028-01-01".into()),
                    max: Some("2027-01-01".into()),
                },
                "",
            ),
            kind_definition(
                1,
                "Date",
                AttributeKindDocument::Date {
                    presentation: DatePresentationDocument::Medium,
                    min: None,
                    max: None,
                },
                "2024-02-30",
            ),
        ];

        for definition in invalid {
            assert_category(
                validate_document(document(vec![definition], vec![])),
                "Value",
            );
        }

        assert_category(
            validate_document(document(
                vec![
                    definition(DEFINITION_ID, " Same "),
                    definition(OTHER_DEFINITION_ID, "Same"),
                ],
                vec![],
            )),
            "Value",
        );
    }

    #[test]
    fn rejects_unknown_duplicate_missing_and_invalid_values_strictly() {
        let mut unknown = populated_document();
        unknown.work_packages[0].attributes[0].definition_id = OTHER_DEFINITION_ID.into();
        assert_category(validate_document(unknown), "Reference");

        let mut extra = populated_document();
        extra.work_packages[0]
            .attributes
            .push(AttributeValueDocument {
                definition_id: OTHER_DEFINITION_ID.into(),
                value: "No".into(),
            });
        assert_category(validate_document(extra), "Reference");

        let mut duplicate = populated_document();
        duplicate.work_packages[0]
            .attributes
            .push(AttributeValueDocument {
                definition_id: DEFINITION_ID.into(),
                value: "Yes".into(),
            });
        assert_category(validate_document(duplicate), "Value");

        let mut missing = populated_document();
        missing.work_packages[0].attributes.clear();
        assert_category(validate_document(missing), "Value");

        let mut invalid = populated_document();
        invalid.work_packages[0].attributes[0].value = "Maybe".into();
        assert_category(validate_document(invalid), "Value");
    }

    fn kind_definition(
        id_suffix: u32,
        name: &str,
        kind: AttributeKindDocument,
        default_value: &str,
    ) -> AttributeDefinitionDocument {
        AttributeDefinitionDocument {
            id: format!("00000000-0000-4000-8000-{id_suffix:012}"),
            name: name.into(),
            kind,
            visible: true,
            default_value: default_value.into(),
        }
    }

    #[test]
    fn exposes_stable_typed_ids_without_reassigning_them() {
        let candidate = ProjectCandidate::try_from(populated_document()).unwrap();
        assert_eq!(
            candidate.definitions().as_slice()[0].id,
            AttributeId::from_str(DEFINITION_ID).unwrap()
        );
    }
}
