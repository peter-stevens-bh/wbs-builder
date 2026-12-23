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
