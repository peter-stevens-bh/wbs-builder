//! Provides native project persistence formats and validation boundaries.

mod document;
mod format;
mod json;
mod xml;
mod yaml;

pub use format::NativeFileFormat;
