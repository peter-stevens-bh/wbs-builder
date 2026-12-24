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
