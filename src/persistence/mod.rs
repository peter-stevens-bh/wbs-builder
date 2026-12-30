//! Provides native project persistence formats and validation boundaries.

mod attribute_definition;
mod document;
mod format;
mod json;
mod validation;
mod xml;
mod yaml;

pub use document::{
    AttributeDefinitionDocument, AttributeKindDocument, AttributeValueDocument,
    CURRENT_SCHEMA_VERSION, CurrencyFormatDocument, DatePresentationDocument,
    EmoticonOptionDocument, HYPERLINK_SCHEMA_VERSION, NativeDocument, NativeFileError,
    NativeSchemaError, WorkPackageDocument,
};
pub use format::NativeFileFormat;
pub use json::{decode as decode_json, encode as encode_json};
pub use validation::{ProjectCandidate, validate, validate_document};
pub use xml::{decode as decode_xml, encode as encode_xml};
pub use yaml::{decode as decode_yaml, encode as encode_yaml};

/// Decodes native project bytes using the selected serializer.
pub fn decode(format: NativeFileFormat, bytes: &[u8]) -> Result<NativeDocument, NativeFileError> {
    match format {
        NativeFileFormat::Json => decode_json(bytes),
        NativeFileFormat::Xml => decode_xml(bytes),
        NativeFileFormat::Yaml => decode_yaml(bytes),
    }
}

/// Encodes a native project document using the selected serializer.
pub fn encode(
    format: NativeFileFormat,
    document: &NativeDocument,
) -> Result<Vec<u8>, NativeFileError> {
    match format {
        NativeFileFormat::Json => encode_json(document),
        NativeFileFormat::Xml => encode_xml(document),
        NativeFileFormat::Yaml => encode_yaml(document),
    }
}

#[cfg(test)]
mod tests;
