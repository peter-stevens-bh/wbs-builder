---
name: extend-attribute-persistence
description: Extend native WBS persistence when an AttributeType or its settings change. Use when adding an attribute definition kind, changing persisted settings, or reviewing persistence coverage for an attribute type.
---

# Extend attribute-definition persistence

Use this skill for a new or changed `AttributeType`, including its settings,
validation, and UI-backed configuration. Keep domain behavior independent of
serialization.

1. Read `src/persistence/README.md`, `src/model/attribute_definition.rs`, and
   the relevant modules under `src/persistence/attribute_definition/`.
   Identify the canonical domain `AttributeType` representation, settings
   owner, domain validation, and current schema DTO representation.
2. Establish the wire change before editing:
   - Determine whether the change is compatible with schema version 1.
   - A compatible field/variant addition still requires an explicit wire
     representation and exhaustive mapping.
   - Never silently change meaning, omit an existing field, or add
     compatibility defaults. If compatibility is broken, stop for a
     schema-version and migration decision.
3. Update the domain first. The model owns semantics and validation:
   - canonical settings belong in `src/model`;
   - validation rejects invalid settings/defaults;
   - UI drafts remain distinct from validated domain state;
   - existing WBS values must be preserved or explicitly rejected through the
     model's established replacement behavior.
4. Update the persistence DTO in `src/persistence/document.rs`:
   - add the exact `AttributeKindDocument` variant or fields;
   - keep required nullable values explicitly present;
   - retain strict unknown-field behavior;
   - do not couple the DTO to UI state or domain helper types.
5. Add one mapping module under `src/persistence/attribute_definition/` for
   the kind. Implement the complete bidirectional boundary:
   - domain kind → DTO kind;
   - DTO kind → domain kind;
   - ID and definition-level fields remain owned by
     `attribute_definition/mod.rs`;
   - serializer-specific details remain in JSON/XML/YAML adapters.
6. Update both exhaustive dispatch matches in
   `src/persistence/attribute_definition/mod.rs`:
   - one for `AttributeType`;
   - one for `AttributeKindDocument`.

   Do not add wildcard arms, `..`, ignored fields, runtime registration,
   downcasting, or default conversion. Adding a domain or DTO variant should
   produce a compiler error until both persistence directions exist.
7. Preserve whole-document behavior:
   - `src/persistence/validation.rs` continues to validate IDs, definitions,
     references, values, hierarchy, and atomic candidate construction;
   - format adapters continue to encode/decode the neutral DTO;
   - `ProjectState::replace_native` remains the commit boundary.
8. Add focused tests before or with implementation:
   - update `src/persistence/attribute_definition/tests.rs` for domain → DTO →
     domain equality of every new field and every relevant `None`/`Some` case;
   - add model validation tests for invalid settings/defaults and propagation;
   - update format fixtures when wire output changes;
   - add whole-document round-trip and invalid-value tests when semantics affect
     saved WBS values.
9. If the type is user-configurable, verify its settings dialog and parent
   staging behavior using the relevant Iced dialog architecture and
   `dialog-rules`; persistence work must not bypass UI validation contracts.
10. Run the smallest focused tests first, then:

```powershell
cargo test --locked
cargo check --target wasm32-unknown-unknown
cargo fmt --all -- --check
cargo doc --no-deps --document-private-items
git diff --check
```

11. Review the diff for silent omissions:
    - IDs, names, visibility, defaults, and ordering;
    - Text and numeric bounds, precision, and nullable values;
    - currency, choice, and date-specific nested settings;
    - model → DTO and DTO → model parity;
    - native save, open, and empty-WBS compatibility.

Report the domain, DTO, mapping, UI, and validation files changed; tests added;
checks passed; schema-version decision; and any manual UI/browser verification
still required.
