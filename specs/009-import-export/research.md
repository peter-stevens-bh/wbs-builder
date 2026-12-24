# Research: native WBS import and export

## Shared logical schema

**Decision**: JSON, XML, and YAML serialize one versioned DTO graph, not three
independent schema implementations.

**Rationale**: Equivalent semantics across formats and one validation path
reduce drift and make atomic replacement testable.

**Alternatives considered**: direct domain struct serialization was rejected
because private tree structures, typed UUID wrappers, enum maps, and XML/YAML
mapping constraints would leak infrastructure details into the domain.

## Format dependencies

**Decision**: Use `serde` for the shared DTO, `serde_json` for JSON, a
Serde-compatible YAML serializer for YAML, and a Serde-compatible XML adapter.

**Rationale**: all formats can use the same document type and tagged enums. Exact
crate versions are selected during implementation from compatible releases.

## Identifier representation

**Decision**: persist UUIDs as canonical strings in the DTO, then parse them into
`WorkPackageId` and `AttributeId`.

**Rationale**: strings are portable across formats and stable for external
inspection while the domain remains strongly typed.

## Package ordering and hierarchy

**Decision**: persist packages in preorder with explicit `hierarchy_code` and
values; reconstruct the tree only after complete hierarchy validation.

**Rationale**: preorder preserves sibling order and hierarchy codes provide a
portable parent relationship without exposing `tree_struct` internals.

## Attribute values

**Decision**: persist values as `{ definition_id, value }` list entries.

**Rationale**: lists serialize consistently and allow duplicate/missing-reference
validation in all formats.

## Error handling

**Decision**: separate parse/format errors from schema consistency errors.

**Rationale**: user errors can identify malformed format, unsupported schema,
invalid UUIDs, hierarchy problems, missing definitions, or invalid values
without changing current state.

## Native file access

**Decision**: native Open and Save/Save As use `rfd` plus explicit read/write
Tasks on a worker thread.

**Rationale**: this matches workbook import and avoids blocking the Iced UI.

## Browser file access

**Decision**: extend the JS/WASM bridge:

- Open uses a hidden native file input.
- Save uses File System Access API when available, otherwise a Blob download.
- Retain a writable handle/name when the browser exposes one.
- When Blob fallback is used, Save As (including unnamed Save) opens an
  application dialog for filename and JSON/XML/YAML selection.

**Rationale**: browsers cannot silently overwrite arbitrary paths. The adapter
preserves the same product flow while recording the fallback limitation. A
Blob download is only a handoff to the browser: it cannot clear dirty state or
authorize the post-save Continue Opening flow because completion is not
verifiable.

## Dirty state

**Decision**: Workspace owns current native format/name, optional platform
handle/path, and a dirty flag updated by successful domain mutations.

**Rationale**: Save-before-Open and Save versus Save As belong to project
orchestration, not serializers. Save without an association routes through
Save As.

## Prompt sequence

**Decision**: on dirty Open, show Save / Don't Save / Cancel before opening the
file picker. A verified Save then shows Continue Opening / Stop After Saving.

**Rationale**: this applies the approved product flow without holding a
prematurely selected Open destination through a Save transaction. The prompt
uses initial focus on its non-destructive progress action; Escape maps to the
cancel/stop action.

## Atomic replacement

**Decision**: decode and validate into a candidate `WorkBreakdownStructure`;
replace `ProjectState` only after all checks succeed.

**Rationale**: preserves current state on every failure and matches the existing
workbook-import transaction pattern.

## Save-before-Open flow

**Decision**: model Save, Don't Save, Cancel, Continue Opening, and Stop After
Saving as explicit workspace events and completions.

**Rationale**: callbacks alone cannot safely preserve cancellation and Save
failure semantics across native and browser Tasks.
