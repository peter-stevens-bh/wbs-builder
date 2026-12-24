use std::path::Path;

use super::{CURRENT_SCHEMA_VERSION, NativeDocument, NativeFileFormat, decode, encode};

#[test]
fn empty_current_document_round_trips_through_every_native_format() {
    let document = NativeDocument {
        schema_version: CURRENT_SCHEMA_VERSION,
        attribute_definitions: Vec::new(),
        work_packages: Vec::new(),
    };
    let cases = [
        ("empty.json", NativeFileFormat::Json),
        ("empty.xml", NativeFileFormat::Xml),
        ("empty.yaml", NativeFileFormat::Yaml),
        ("empty.yml", NativeFileFormat::Yaml),
    ];

    for (path, expected_format) in cases {
        let format = NativeFileFormat::from_path(Path::new(path)).unwrap();
        assert_eq!(format, expected_format, "{path}");

        let encoded = encode(format, &document).unwrap();
        let decoded = decode(format, &encoded).unwrap();

        assert_eq!(decoded, document, "{path}");
        assert!(decoded.attribute_definitions.is_empty(), "{path}");
        assert!(decoded.work_packages.is_empty(), "{path}");
    }
}
