use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::persistence::{
    AttributeKindDocument, CurrencyFormatDocument, DatePresentationDocument, NativeFileError,
};

use super::invalid_structure;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum XmlAttributeKind {
    Text,
    YesNo,
    Integer,
    Number,
    Currency,
    Choice,
    Emoticon,
    Hyperlink,
    Date,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct XmlSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    min_length: Option<XmlNullableString>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_length: Option<XmlNullableString>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    min: Option<XmlNullableString>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max: Option<XmlNullableString>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    precision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    format: Option<CurrencyFormatDocument>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    choices: Option<XmlChoices>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    emoticon_options: Option<XmlEmoticonOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    presentation: Option<XmlDatePresentation>,
}

impl XmlSettings {
    pub(super) fn from_kind(kind: &AttributeKindDocument) -> (XmlAttributeKind, Self) {
        match kind {
            AttributeKindDocument::Text {
                min_length,
                max_length,
            } => (
                XmlAttributeKind::Text,
                Self {
                    min_length: Some(XmlNullableString::from_number(*min_length)),
                    max_length: Some(XmlNullableString::from_number(*max_length)),
                    ..Self::default()
                },
            ),
            AttributeKindDocument::YesNo {} => (XmlAttributeKind::YesNo, Self::default()),
            AttributeKindDocument::Integer { min, max } => (
                XmlAttributeKind::Integer,
                Self {
                    min: Some(XmlNullableString::from_number(*min)),
                    max: Some(XmlNullableString::from_number(*max)),
                    ..Self::default()
                },
            ),
            AttributeKindDocument::Number {
                precision,
                min,
                max,
            } => (
                XmlAttributeKind::Number,
                Self {
                    precision: Some(precision.to_string()),
                    min: Some(XmlNullableString::from_text(min.as_deref())),
                    max: Some(XmlNullableString::from_text(max.as_deref())),
                    ..Self::default()
                },
            ),
            AttributeKindDocument::Currency {
                currency,
                format,
                precision,
            } => (
                XmlAttributeKind::Currency,
                Self {
                    currency: Some(currency.clone()),
                    format: Some(*format),
                    precision: Some(precision.to_string()),
                    ..Self::default()
                },
            ),
            AttributeKindDocument::Choice { choices } => (
                XmlAttributeKind::Choice,
                Self {
                    choices: Some(XmlChoices {
                        items: choices.clone(),
                    }),
                    ..Self::default()
                },
            ),
            AttributeKindDocument::Emoticon { options } => (
                XmlAttributeKind::Emoticon,
                Self {
                    emoticon_options: Some(XmlEmoticonOptions {
                        items: options
                            .iter()
                            .map(|option| XmlEmoticonOption {
                                id: option.id.clone(),
                                emoticon: option.emoticon.clone(),
                                description: option.description.clone(),
                            })
                            .collect(),
                    }),
                    ..Self::default()
                },
            ),
            AttributeKindDocument::Hyperlink {} => (XmlAttributeKind::Hyperlink, Self::default()),
            AttributeKindDocument::Date {
                presentation,
                min,
                max,
            } => (
                XmlAttributeKind::Date,
                Self {
                    presentation: Some(XmlDatePresentation::from(presentation)),
                    min: Some(XmlNullableString::from_text(min.as_deref())),
                    max: Some(XmlNullableString::from_text(max.as_deref())),
                    ..Self::default()
                },
            ),
        }
    }

    pub(super) fn into_kind(
        self,
        kind: XmlAttributeKind,
    ) -> Result<AttributeKindDocument, NativeFileError> {
        match kind {
            XmlAttributeKind::Text => {
                self.require_only(&["min_length", "max_length"])?;
                Ok(AttributeKindDocument::Text {
                    min_length: self.min_length.parse_nullable("min_length")?,
                    max_length: self.max_length.parse_nullable("max_length")?,
                })
            }
            XmlAttributeKind::YesNo => {
                self.require_only(&[])?;
                Ok(AttributeKindDocument::YesNo {})
            }
            XmlAttributeKind::Integer => {
                self.require_only(&["min", "max"])?;
                Ok(AttributeKindDocument::Integer {
                    min: self.min.parse_nullable("min")?,
                    max: self.max.parse_nullable("max")?,
                })
            }
            XmlAttributeKind::Number => {
                self.require_only(&["precision", "min", "max"])?;
                Ok(AttributeKindDocument::Number {
                    precision: parse_value(
                        required(self.precision, "number precision")?,
                        "number precision",
                    )?,
                    min: self.min.nullable("number min")?,
                    max: self.max.nullable("number max")?,
                })
            }
            XmlAttributeKind::Currency => {
                self.require_only(&["currency", "format", "precision"])?;
                Ok(AttributeKindDocument::Currency {
                    currency: required(self.currency, "currency")?,
                    format: required(self.format, "currency format")?,
                    precision: parse_value(
                        required(self.precision, "currency precision")?,
                        "currency precision",
                    )?,
                })
            }
            XmlAttributeKind::Choice => {
                self.require_only(&["choices"])?;
                Ok(AttributeKindDocument::Choice {
                    choices: required(self.choices, "choices")?.items,
                })
            }
            XmlAttributeKind::Emoticon => {
                self.require_only(&["emoticon_options"])?;
                let options = required(self.emoticon_options, "emoticon options")?
                    .items
                    .into_iter()
                    .map(|option| crate::persistence::EmoticonOptionDocument {
                        id: option.id,
                        emoticon: option.emoticon,
                        description: option.description,
                    })
                    .collect();
                Ok(AttributeKindDocument::Emoticon { options })
            }
            XmlAttributeKind::Hyperlink => {
                self.require_only(&[])?;
                Ok(AttributeKindDocument::Hyperlink {})
            }
            XmlAttributeKind::Date => {
                self.require_only(&["presentation", "min", "max"])?;
                Ok(AttributeKindDocument::Date {
                    presentation: required(self.presentation, "date presentation")?.try_into()?,
                    min: self.min.nullable("date min")?,
                    max: self.max.nullable("date max")?,
                })
            }
        }
    }

    fn require_only(&self, allowed: &[&str]) -> Result<(), NativeFileError> {
        let unexpected = self
            .present_fields()
            .into_iter()
            .find(|field| !allowed.contains(field));
        match unexpected {
            Some(field) => Err(invalid_structure(format!(
                "field `{field}` is not valid for the selected attribute kind"
            ))),
            None => Ok(()),
        }
    }

    fn present_fields(&self) -> Vec<&'static str> {
        [
            ("min_length", self.min_length.is_some()),
            ("max_length", self.max_length.is_some()),
            ("min", self.min.is_some()),
            ("max", self.max.is_some()),
            ("precision", self.precision.is_some()),
            ("currency", self.currency.is_some()),
            ("format", self.format.is_some()),
            ("choices", self.choices.is_some()),
            ("emoticon_options", self.emoticon_options.is_some()),
            ("presentation", self.presentation.is_some()),
        ]
        .into_iter()
        .filter_map(|(field, present)| present.then_some(field))
        .collect()
    }
}

#[derive(Clone, Debug)]
struct XmlNullableString(Option<String>);

impl XmlNullableString {
    fn from_number(value: Option<impl ToString>) -> Self {
        Self(value.map(|value| value.to_string()))
    }

    fn from_text(value: Option<&str>) -> Self {
        Self(value.map(str::to_owned))
    }
}

impl Serialize for XmlNullableString {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for XmlNullableString {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(Self((!value.is_empty()).then_some(value)))
    }
}

trait OptionalXmlNullableString {
    fn parse_nullable<T>(self, field: &str) -> Result<Option<T>, NativeFileError>
    where
        T: FromStr,
        T::Err: std::fmt::Display;

    fn nullable(self, field: &str) -> Result<Option<String>, NativeFileError>;
}

impl OptionalXmlNullableString for Option<XmlNullableString> {
    fn parse_nullable<T>(self, field: &str) -> Result<Option<T>, NativeFileError>
    where
        T: FromStr,
        T::Err: std::fmt::Display,
    {
        match required(self, field)?.0 {
            Some(value) => parse_value(value, field).map(Some),
            None => Ok(None),
        }
    }

    fn nullable(self, field: &str) -> Result<Option<String>, NativeFileError> {
        Ok(required(self, field)?.0)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlChoices {
    #[serde(default, rename = "choice")]
    items: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlEmoticonOptions {
    #[serde(rename = "option")]
    items: Vec<XmlEmoticonOption>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlEmoticonOption {
    id: String,
    emoticon: String,
    description: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlDatePresentation {
    kind: XmlDatePresentationKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom: Option<String>,
}

impl From<&DatePresentationDocument> for XmlDatePresentation {
    fn from(presentation: &DatePresentationDocument) -> Self {
        match presentation {
            DatePresentationDocument::Short => Self {
                kind: XmlDatePresentationKind::Short,
                custom: None,
            },
            DatePresentationDocument::Medium => Self {
                kind: XmlDatePresentationKind::Medium,
                custom: None,
            },
            DatePresentationDocument::Long => Self {
                kind: XmlDatePresentationKind::Long,
                custom: None,
            },
            DatePresentationDocument::Custom(custom) => Self {
                kind: XmlDatePresentationKind::Custom,
                custom: Some(custom.clone()),
            },
        }
    }
}

impl TryFrom<XmlDatePresentation> for DatePresentationDocument {
    type Error = NativeFileError;

    fn try_from(presentation: XmlDatePresentation) -> Result<Self, Self::Error> {
        match (presentation.kind, presentation.custom) {
            (XmlDatePresentationKind::Short, None) => Ok(Self::Short),
            (XmlDatePresentationKind::Medium, None) => Ok(Self::Medium),
            (XmlDatePresentationKind::Long, None) => Ok(Self::Long),
            (XmlDatePresentationKind::Custom, Some(custom)) => Ok(Self::Custom(custom)),
            (XmlDatePresentationKind::Custom, None) => Err(invalid_structure(
                "custom date presentation requires `custom`",
            )),
            (_, Some(_)) => Err(invalid_structure(
                "only custom date presentation may contain `custom`",
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum XmlDatePresentationKind {
    Short,
    Medium,
    Long,
    Custom,
}

fn required<T>(value: Option<T>, field: &str) -> Result<T, NativeFileError> {
    value.ok_or_else(|| invalid_structure(format!("missing field `{field}`")))
}

fn parse_value<T>(value: String, field: &str) -> Result<T, NativeFileError>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    value
        .parse()
        .map_err(|error| invalid_structure(format!("invalid `{field}`: {error}")))
}
