//! Detects supported native project persistence formats.

use std::path::Path;

/// A supported native project persistence format.
///
/// YAML and YML files use the same logical format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeFileFormat {
    /// JSON persistence.
    Json,
    /// XML persistence.
    Xml,
    /// YAML persistence, including files with a YML extension.
    Yaml,
}

impl NativeFileFormat {
    /// Detects a supported format from the path's final extension.
    ///
    /// Extension matching is ASCII case-insensitive. Paths with no extension
    /// or an unsupported final extension return `None`.
    #[must_use]
    pub fn from_path(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?;

        if extension.eq_ignore_ascii_case("json") {
            Some(Self::Json)
        } else if extension.eq_ignore_ascii_case("xml") {
            Some(Self::Xml)
        } else if extension.eq_ignore_ascii_case("yaml") || extension.eq_ignore_ascii_case("yml") {
            Some(Self::Yaml)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::NativeFileFormat;

    #[test]
    fn detects_supported_native_file_extensions_exactly() {
        assert_eq!(
            NativeFileFormat::from_path(Path::new("file.JSON")),
            Some(NativeFileFormat::Json)
        );
        assert_eq!(
            NativeFileFormat::from_path(Path::new("file.XML")),
            Some(NativeFileFormat::Xml)
        );
        assert_eq!(
            NativeFileFormat::from_path(Path::new("file.YAML")),
            Some(NativeFileFormat::Yaml)
        );
        assert_eq!(
            NativeFileFormat::from_path(Path::new("FILE.YML")),
            Some(NativeFileFormat::Yaml)
        );

        assert_eq!(NativeFileFormat::from_path(Path::new("file.xls")), None);
        assert_eq!(NativeFileFormat::from_path(Path::new("file")), None);
        assert_eq!(
            NativeFileFormat::from_path(Path::new("file.json.bak")),
            None
        );
    }
}
