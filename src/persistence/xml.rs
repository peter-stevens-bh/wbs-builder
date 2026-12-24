//! Adapts native project documents to XML.

mod document;
mod read;
mod settings;

use std::io::Cursor;

use serde::de::IgnoredAny;

use super::{NativeDocument, NativeFileError, NativeSchemaError};
use document::XmlDocument;

/// Decodes a strict native XML document and validates its schema version.
pub fn decode(bytes: &[u8]) -> Result<NativeDocument, NativeFileError> {
    read::validate(bytes)?;
    read::deserialize_syntax::<IgnoredAny>(bytes)?;

    let xml_document: XmlDocument = quick_xml::de::from_reader(Cursor::new(bytes))
        .map_err(read::classify_schema_decode_error)?;
    let document = NativeDocument::try_from(xml_document)?;
    document.validate_schema_version()?;
    Ok(document)
}

/// Encodes a native document as compact XML after validating its schema version.
pub fn encode(document: &NativeDocument) -> Result<Vec<u8>, NativeFileError> {
    document.validate_schema_version()?;
    document::validate_characters(document)?;
    quick_xml::se::to_string(&XmlDocument::from(document))
        .map(String::into_bytes)
        .map_err(read::classify_encode_error)
}

fn invalid_structure(message: impl Into<String>) -> NativeFileError {
    NativeFileError::Schema(NativeSchemaError::InvalidStructure(message.into()))
}

#[cfg(test)]
mod tests;
