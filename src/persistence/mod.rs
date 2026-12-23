//! Provides native project persistence formats and validation boundaries.

mod document;
mod format;
mod json;
mod xml;
mod yaml;

pub use document::{
    AttributeDefinitionDocument, AttributeKindDocument, AttributeValueDocument,
    CURRENT_SCHEMA_VERSION, CurrencyFormatDocument, DatePresentationDocument, NativeDocument,
    NativeFileError, NativeSchemaError, WorkPackageDocument,
};
pub use format::NativeFileFormat;
pub use json::{decode as decode_json, encode as encode_json};
pub use xml::{decode as decode_xml, encode as encode_xml};
pub use yaml::{decode as decode_yaml, encode as encode_yaml};
