# Native persistence

This directory owns the versioned, serializer-neutral native WBS format and
translates it to and from the domain model. Dependencies point toward the
domain:

```text
persistence -> model
```

The model must not import persistence DTOs, serializers, or errors.

## Structure

- `document.rs`: versioned serializer-neutral DTOs.
- `attribute_definition/`: bidirectional mapping for definition kinds.
- `validation.rs`: complete-document consistency validation and candidate creation.
- `json.rs`, `xml.rs`, `yaml.rs`: serializer adapters.
- `format.rs`: native extension detection.

`attribute_definition/mod.rs` is an intentionally small, exhaustive dispatcher.
Each attribute kind owns its persistence mapping in one short module.

## Adding an attribute type

When adding a model `AttributeType` variant or changing its persisted settings:

1. Update the canonical domain type and its domain validation.
2. Add the corresponding DTO variant or fields in `document.rs`.
3. Add a focused snapshot/restore module under `attribute_definition/`.
4. Add both exhaustive match arms in `attribute_definition/mod.rs`.
5. Keep mapping explicit:
   - no wildcard arm;
   - no ignored or `..` fields;
   - preserve every `None` and `Some` value;
   - preserve IDs, ordering, visibility, settings, and defaults exactly.
6. Update JSON, XML, and YAML fixtures or adapters only when the wire shape needs
   format-specific representation.
7. Add a bidirectional domain → DTO → domain test in
   `attribute_definition/tests.rs`, including every new field.
8. Update whole-document, invalid-value, empty, and round-trip tests in
   `validation.rs` and `tests.rs` as applicable.
9. If the wire contract is incompatible, increment the schema version and
   define the migration policy before changing the DTO.
10. Run:

```powershell
cargo test --locked
cargo check --target wasm32-unknown-unknown
cargo fmt --all -- --check
cargo doc --no-deps --document-private-items
git diff --check
```

## Compile-time safeguard

The save and restore matches must remain exhaustive. A new model or DTO variant
should make the project fail to compile until the persistence behavior is
explicitly implemented in both directions. Do not replace this with a runtime
registry, downcasting, wildcard mapping, or a default serializer conversion.

## Hyperlink and schema versions

Schema 1 remains the wire format for documents that do not contain a
Hyperlink definition. Schema 2 adds the strict, setting-free `hyperlink` kind:
JSON/YAML use `settings: {}`, while XML uses `<kind>hyperlink</kind>` and an
empty `<settings/>`. Its `default_value` must be empty. Schema 1 continues to
read and write its original kinds; a Hyperlink in a schema-1 document is a
schema error. Updated readers accept schema 2 with or without Hyperlink
definitions, while older strict readers are not promised compatibility with
schema-2 files.

`NativeDocument::snapshot` chooses schema 2 whenever any definition is
Hyperlink, including definition-only projects with no WBS; it otherwise
retains schema 1. Hyperlink package values remain the existing string field
and are preserved by persistence. Their canonical `H1:<description-bytes>:<url-bytes>:<hex-payload>`
codec and HTTPS/value validation belong to the domain model, which validates
each restored value before a project candidate can be installed. Persistence
does not decode or normalize those strings itself.
