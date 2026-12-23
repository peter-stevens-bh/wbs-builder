---
description: "Task list for native WBS import and save"
---

# Tasks: Native WBS import and export

**Input**: Design documents from `specs/009-import-export/`

**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`,
`contracts/native-file-contract.md`, and `quickstart.md`

**Tests**: Required for every behavior increment. Write each focused test first
and confirm the failure before implementing its production code.

**Organization**: Setup and foundational persistence work precede user-story
phases. User Story 1 delivers Open, User Story 2 delivers Save/Save As, and User
Story 3 delivers protection of unsaved work.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Add only the dependencies and module structure required by the
approved native-file contract.

- [ ] T001 Add `serde` derive support and compatible JSON, XML, and YAML
  dependencies in `Cargo.toml` after verifying native and WASM compatibility
- [ ] T002 [P] Add the public `persistence` module declaration in `src/lib.rs`
- [ ] T003 [P] Create the persistence module shell and declarations in
  `src/persistence/mod.rs`
- [ ] T004 [P] Create focused module test locations in `src/persistence/format.rs`,
  `src/persistence/document.rs`, `src/persistence/json.rs`,
  `src/persistence/xml.rs`, and `src/persistence/yaml.rs`
- [ ] T005 [P] Create the workspace native-file module declaration in
  `src/app/workspace.rs` and the initial `src/app/workspace/native_file.rs`

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish the versioned wire schema, serializers, validated
identity restoration, and atomic candidate boundary required by all stories.

### Foundational tests

- [ ] T006 Add the failing mixed-case native-extension test in
  `src/persistence/format.rs`, including JSON, XML, YAML, YML, missing suffix,
  unsupported suffix, and `.json.bak`
- [ ] T007 Add failing current/missing/malformed/unsupported schema-version tests
  for empty and populated documents in `src/persistence/document.rs`
- [ ] T008 [P] Add a populated JSON golden-fixture round-trip test in
  `src/persistence/json.rs`, covering every definition kind, ordering, IDs,
  defaults, visibility, hierarchy, and values
- [ ] T009 [P] Add a populated XML golden-fixture round-trip test in
  `src/persistence/xml.rs` for the same semantic document
- [ ] T010 [P] Add a populated YAML golden-fixture round-trip test in
  `src/persistence/yaml.rs` for the same semantic document
- [ ] T011 Add the failing empty-document round-trip test across all adapters in
  `src/persistence/tests.rs`
- [ ] T012 Add failing persisted-ID parsing and canonical formatting tests in
  `src/model/attribute_definition.rs` and `src/model/work_package.rs`
- [ ] T013 Add failing candidate-restoration tests for populated, definition-only,
  and empty projects in `src/persistence/validation.rs`
- [ ] T014 Add failing same-kind duplicate and cross-kind equal-ID tests in
  `src/persistence/validation.rs`
- [ ] T015 Add failing hierarchy restoration tests for duplicate, malformed,
  missing-parent, multiple-root, and non-preorder documents in
  `src/persistence/validation.rs`
- [ ] T016 Add failing definition/settings/default validation tests for every
  supported kind in `src/persistence/validation.rs`
- [ ] T017 Add failing unknown-reference, duplicate-value, missing-value, and
  invalid-value tests in `src/persistence/validation.rs`
- [ ] T018 Add failing atomic project replacement tests in `src/app/project.rs`

### Foundational implementation

- [ ] T019 Implement exact case-insensitive extension detection and logical YAML
  mapping in `src/persistence/format.rs`
- [ ] T020 Define tagged DTOs, `CURRENT_SCHEMA_VERSION`, and strict unknown-field
  decoding policy in `src/persistence/document.rs`
- [ ] T021 Implement `NativeFileError`, category messages, and schema-version
  validation in `src/persistence/document.rs`
- [ ] T022 Resolve `data-model.md` `NativeDocument.schema_version`,
  `NativeDocument.attribute_definitions`, and `NativeDocument.work_packages`
  through the required field types and ordered-list serialization in
  `src/persistence/document.rs`
- [ ] T023 Resolve `data-model.md` `AttributeDefinitionDocument.id`,
  `.name`, `.kind`, `.settings`, `.visible`, and `.default_value` through the
  tagged definition DTO and serializer fixtures in `src/persistence/document.rs`
- [ ] T024 Resolve `data-model.md` `WorkPackageDocument.id`,
  `.hierarchy_code`, and `.attributes` through the package DTO in
  `src/persistence/document.rs`
- [ ] T025 Resolve `data-model.md` `AttributeValueDocument.definition_id` and
  `.value` through the list-based value DTO in `src/persistence/document.rs`
- [ ] T026 [P] Implement JSON encode/decode and error mapping in
  `src/persistence/json.rs`
- [ ] T027 [P] Implement XML encode/decode and explicit list/enum representation
  in `src/persistence/xml.rs`
- [ ] T028 [P] Implement YAML encode/decode, including YML dispatch, in
  `src/persistence/yaml.rs`
- [ ] T029 Export serializer-neutral encode/decode entry points in
  `src/persistence/mod.rs`
- [ ] T030 Add validated UUID parsing and canonical display for `AttributeId`
  in `src/model/attribute_definition.rs`
- [ ] T031 Add validated UUID parsing and canonical display for `WorkPackageId`
  in `src/model/work_package.rs`
- [ ] T032 Add a private, validated persisted-definition restoration boundary
  in `src/model/attribute_definition.rs`
- [ ] T033 Add a validated `WorkPackageData` restoration constructor that accepts
  a typed identity in `src/model/work_package.rs`
- [ ] T034 Add a validated persisted-tree constructor for complete typed
  definitions, package identities, preorder hierarchy, and values in
  `src/model/work_breakdown_structure.rs`
- [ ] T035 Define `ProjectCandidate` for populated, definition-only, and empty
  projects in `src/persistence/validation.rs`
- [ ] T036 Validate schema, separate ID sets, names, settings, defaults,
  hierarchy, references, and values in dependency order in
  `src/persistence/validation.rs`
- [ ] T037 Convert the fully validated DTO into `ProjectCandidate` without
  repairing invalid data in `src/persistence/validation.rs`
- [ ] T038 Add `ProjectState::replace_native` to atomically replace definitions,
  optional WBS, and committed undo in `src/app/project.rs`
- [ ] T039 Run the foundational format, restoration, validation, and atomic
  tests with `cargo test --lib persistence` and the targeted binary project tests

**Checkpoint**: A native document can round-trip through each serializer and
either produce a complete validated candidate or a typed error. Valid
`ProjectCandidate` values can replace project state atomically.

## Phase 3: User Story 1 - Open a complete native WBS (Priority: P1)

**Goal**: Open a native file and atomically replace all WBS data only after the
complete document passes validation.

**Independent Test**: A clean workspace opens valid JSON/XML/YAML and replaces
definitions plus packages together; malformed, unsupported, inconsistent, or
cancelled Open operations leave the previous project unchanged.

### Tests for User Story 1

- [ ] T040 [US1] Add a failing valid-open completion test that asserts one
  atomic candidate commit and dependent UI reset in `src/app/tests.rs`
- [ ] T041 [P] [US1] Add failing invalid/read/cancel Open preservation tests in
  `src/app/tests.rs`
- [ ] T042 [P] [US1] Add failing stale picker/decode completion tests in
  `src/app/workspace/native_file.rs`
- [ ] T043 [P] [US1] Add a native temporary-file read-helper test in
  `src/startup.rs`
- [ ] T044 [P] [US1] Add browser native-input acceptance, cancellation, and
  late-event tests in `web/bootstrap.test.js`
- [ ] T045 [US1] Add a full save-document/open-candidate semantic equivalence
  test for each format, including empty and definition-only states, in
  `src/persistence/validation.rs`

### Implementation for User Story 1

- [ ] T046 [US1] Add the Open phase, request ID, picker/read/decode completion
  events, and `ProjectCandidate` outcome to
  `src/app/workspace/native_file.rs`
- [ ] T047 [US1] Add native-file Open initiation and matching-completion
  handling to `src/app/workspace.rs`
- [ ] T048 [US1] Route valid Open outcomes through
  `ProjectState::replace_native` and reset table, selection, editor, menu, and
  undo-dependent UI in `src/app/workspace.rs`
- [ ] T049 [US1] Preserve prior project, definitions, undo, file association,
  and dirty state on every Open cancellation or failure in
  `src/app/workspace/native_file.rs`
- [ ] T050 [P] [US1] Add native `rfd` Open filtering and blocking read helpers
  for JSON, XML, YAML, and YML in `src/startup.rs`
- [ ] T051 [P] [US1] Add the browser-native picker with case-insensitive native
  filtering while keeping workbook Import unchanged in `web/bootstrap.js`
- [ ] T052 [US1] Add browser Open callbacks and tagged result polling in
  `src/startup.rs`
- [ ] T053 [US1] Add Open error feedback through `src/app/workspace.rs` and
  `src/view.rs`, using one Close-only user-readable dialog
- [ ] T054 [US1] Add and enable the File > Open command, route it through
  `native_file::Event`, and keep File > Import Excel-only in `src/app.rs`,
  `src/view.rs`, and `src/ui/components/stdwidget_menu_bar.rs`
- [ ] T055 [US1] Run User Story 1 focused native, browser-script, library, and
  workspace tests and record the AC-1, AC-2, AC-4 through AC-8, and AC-12
  results in `specs/009-import-export/abstract.md`

**Checkpoint**: Clean Open is independently usable. Failures and cancellation
are atomic; Excel Import remains unchanged.

## Phase 4: User Story 2 - Save a complete native WBS (Priority: P1)

**Goal**: Save and Save As serialize all native WBS state with stable identities
and correct destination semantics.

**Independent Test**: A populated, definition-only, or empty project can be
saved through each format and reopened with equivalent public semantics. Native
and FSA save verification clear dirty state; Blob handoff does not.

### Tests for User Story 2

- [ ] T056 [US2] Add a failing Save/Save As state-transition test for existing
  associations, unnamed Save, cancellation, failure, and `HandedOff` in
  `src/app/workspace/native_file.rs`
- [ ] T057 [P] [US2] Add failing save-snapshot and serializer dispatch tests in
  `src/persistence/document.rs`
- [ ] T058 [P] [US2] Add native temporary-file verified-write and I/O-failure
  tests in `src/startup.rs`
- [ ] T059 [P] [US2] Add browser FSA verified-write and Blob handoff JavaScript
  tests in `web/bootstrap.test.js`
- [ ] T060 [US2] Add an application routing test proving `Save` uses an existing
  association, unnamed `Save` invokes Save As, and `Save As` always selects a
  destination in `src/app/tests.rs`

### Implementation for User Story 2

- [ ] T061 [US2] Add native document snapshot creation from `ProjectState` with
  stable IDs, hierarchy preorder, definitions, settings, defaults, visibility,
  and values in `src/persistence/document.rs`
- [ ] T062 [US2] Add Save and Save As intent, destination association, typed
  `Verified` / `HandedOff` / `Cancelled` / `Failed` completion, and filename
  extension normalization in `src/app/workspace/native_file.rs`
- [ ] T063 [US2] Resolve `data-model.md` `NativeFileState.format`,
  `.display_name`, `.dirty`, and platform association through the workspace
  file state in `src/app/workspace/native_file.rs`
- [ ] T064 [US2] Route verified native/FSA Save completion to clear dirty state
  and update association, while preserving both on every other outcome in
  `src/app/workspace.rs`
- [ ] T065 [P] [US2] Add native Save and Save As `rfd` destination selection and
  blocking write helpers in `src/startup.rs`
- [ ] T066 [P] [US2] Add browser File System Access save and Blob handoff
  functions in `web/bootstrap.js`
- [ ] T067 [US2] Add typed FSA/Blob completion polling and request matching in
  `src/startup.rs`
- [ ] T068 [US2] Add the browser fallback filename/format dialog contract with
  JSON, XML, YAML choices and validation in
  `src/app/workspace/native_file.rs` and `src/view.rs`
- [ ] T069 [US2] Add and enable File > Save and File > Save As, with explicit
  message and Task mapping, in `src/app.rs`, `src/view.rs`, and
  `src/ui/components/stdwidget_menu_bar.rs`
- [ ] T070 [US2] Add Save failure feedback while preserving the current project,
  prior association, and dirty state in `src/app/workspace.rs` and `src/view.rs`
- [ ] T071 [US2] Run populated/empty/definition-only round-trip tests for each
  format and record AC-3, AC-5, and Save failure evidence in
  `specs/009-import-export/abstract.md`

**Checkpoint**: Save and Save As are independently usable. A reopen preserves
semantic content and IDs. Browser Blob handoff never claims verified persistence.

## Phase 5: User Story 3 - Protect unsaved work (Priority: P1)

**Goal**: Guard dirty Open with explicit Save / Don't Save / Cancel and
Continue Opening / Stop After Saving decisions.

**Independent Test**: Dirty Open never displays its picker before the first
prompt resolves; only a verified Save can show the continuation prompt; every
cancel, failure, stale result, or Blob handoff preserves the unsaved project.

### Tests for User Story 3

- [ ] T072 [US3] Add failing dirty-Open prompt-before-picker and
  Don't Save/Cancel tests in `src/app/workspace/native_file.rs`
- [ ] T073 [P] [US3] Add failing verified-Save/Continue/Stop transition tests in
  `src/app/workspace/native_file.rs`
- [ ] T074 [P] [US3] Add failing save-cancel/failure/handoff-stops-Open tests in
  `src/app/workspace/native_file.rs`
- [ ] T075 [P] [US3] Add failing dirty-state commit-boundary tests for edit,
  insert, definition save, Excel Import, undo, and native replacement in
  `src/app/tests.rs`
- [ ] T076 [P] [US3] Add failing stale save/open completion tests spanning
  prompt transitions in `src/app/tests.rs`
- [ ] T077 [P] [US3] Add modal action-order, initial-focus, Escape, and focus
  restoration tests in `src/app/tests.rs`

### Implementation for User Story 3

- [ ] T078 [US3] Add dirty-Open `Save` / `Don't Save` / `Cancel` state and the
  pre-picker guard in `src/app/workspace/native_file.rs`
- [ ] T079 [US3] Add verified-save `Continue Opening` / `Stop After Saving` state
  and transitions in `src/app/workspace/native_file.rs`
- [ ] T080 [US3] Map Escape to Cancel for the dirty prompt and Stop After Saving
  for the continuation prompt in `src/app/workspace.rs`
- [ ] T081 [US3] Mark dirty only after successful committed edits, insertions,
  definition saves, workbook Import, and undo transactions in
  `src/app/workspace.rs` and its handler modules
- [ ] T082 [US3] Clear dirty state only after successful native Open or verified
  Save/FSA write; clear native association after workbook Import in
  `src/app/workspace.rs`
- [ ] T083 [US3] Commit a valid active inline draft before Open/Save; retain it
  and stop the file operation when draft validation fails in
  `src/app/workspace.rs`
- [ ] T084 [US3] Block competing menu, table, edit, undo, window, and import
  events while a native-file prompt or request is active in
  `src/app/workspace.rs`
- [ ] T085 [US3] Render Save / Don't Save / Cancel and Continue Opening / Stop
  After Saving dialogs with the approved order and initial focus in
  `src/view.rs`
- [ ] T086 [US3] Add focus cycling, Space activation, Escape behavior, and
  File-menu focus restoration through existing scoped dialog operations in
  `src/view.rs` and `src/startup.rs`
- [ ] T087 [US3] Make native-file prompts and attribute, package, confirmation,
  and about dialogs mutually exclusive in `src/app/workspace.rs`
- [ ] T088 [US3] Route browser/keyboard prompts and completion events through
  explicit App and Workspace message mappings without dropping Tasks in
  `src/app.rs` and `src/app/workspace.rs`
- [ ] T089 [US3] Run the complete unsaved-work, stale-result, and modal-routing
  tests and record AC-9 through AC-12 evidence in
  `specs/009-import-export/abstract.md`

**Checkpoint**: All three stories are functional. The application cannot Open
over unsaved data without an explicit approved path.

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Complete cross-format integration, documentation, review, and
platform verification.

- [ ] T090 [P] Document the finalized wire schema and serializer representation
  with concise JSON, XML, and YAML examples in
  `specs/009-import-export/contracts/native-file-contract.md`
- [ ] T091 [P] Update the help/menu inventory for Open, Save, Save As, Excel
  Import, and supported formats in `README.md` and the files under `src/ui/help/`
- [ ] T092 Add full native/browser round-trip and failure integration coverage in
  `src/app/tests.rs` and `web/bootstrap.test.js`
- [ ] T093 Run `cargo fmt --all` and resolve only feature-related formatting
  changes
- [ ] T094 Run `cargo test`
- [ ] T095 Run `cargo clippy --bin wbs-builder --tests -- -D warnings`
- [ ] T096 Run `cargo check --target wasm32-unknown-unknown --bin wbs-builder`
- [ ] T097 Run `cargo doc --no-deps --document-private-items`
- [ ] T098 Run `node --test web/bootstrap.test.js`
- [ ] T099 Run `git diff --check`
- [ ] T100 Perform native manual verification from
  `specs/009-import-export/quickstart.md`: Open, Save, Save As, overwrite,
  unreadable/write failure, cancellation, focus, and accessibility
- [ ] T101 Perform browser manual verification from
  `specs/009-import-export/quickstart.md`: native Open, FSA save, Blob handoff,
  permission/cancellation, focus, accessibility, and console errors
- [ ] T102 Update `specs/009-import-export/abstract.md` with pass, fail, blocked,
  untested, or not-applicable evidence for every scoped criterion and required
  verification item

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No prerequisites.
- **Foundational (Phase 2)**: Depends on Setup and blocks all user stories.
- **User Story 1 (Phase 3)**: Depends on Foundational.
- **User Story 2 (Phase 4)**: Depends on Foundational; save evidence includes the
  Open validation boundary from User Story 1.
- **User Story 3 (Phase 5)**: Depends on Open and Save transitions from User
  Stories 1 and 2.
- **Polish (Phase 6)**: Depends on all user stories.

### User Story Dependency Graph

```text
Setup
  -> Foundational persistence
       -> US1 Open
       -> US2 Save (depends on Open boundary for reopen integration)
            -> US3 Unsaved protection (combines Open + Save)
  -> Polish and platform verification
```

### Within Each User Story

1. Write the smallest focused tests.
2. Confirm each test fails for the intended missing behavior.
3. Implement the narrow production increment.
4. Run focused tests and relevant existing regression tests.
5. Commit only the completed, independently reviewable step.

## Parallel Opportunities

### Foundational parallel work

- After T020-T025 define the DTO contract, T026-T028 can implement JSON, XML,
  and YAML adapters in parallel.
- After ID DTO decisions exist, T030-T031 can proceed in parallel on the two
  strongly typed ID modules.
- T032-T034 remain ordered by the complete definition/package/tree restoration
  boundary.

### User Story 1

- Native Open adapter T050 and browser picker T051 can proceed in parallel
  after the Open state-machine event contract exists.
- Invalid Open, stale-result, and native/browser adapter tests T041-T044 can be
  authored in parallel.

### User Story 2

- Native write helper T065 and browser FSA/Blob bridge T066 can proceed in
  parallel after Save completion types are fixed.
- DTO snapshot tests T057 and native/browser adapter tests T058-T059 can be
  authored in parallel.

### User Story 3

- State-machine tests T072-T074 and dirty/modal routing tests T075-T077 can be
  authored in parallel.
- UI focus tests and pure workflow implementation remain sequenced because they
  share `src/app/workspace/native_file.rs` and `src/app/tests.rs`.

## Implementation Strategy

### MVP First (User Story 1)

1. Complete Setup and Foundational persistence.
2. Complete User Story 1 Open.
3. Verify valid, empty, definition-only, and invalid native files atomically.
4. Stop and validate Open independently before starting Save.

### Incremental Delivery

1. Add serializers and validated candidate restoration.
2. Add atomic Open and verify Excel Import remains unchanged.
3. Add Save/Save As and exact round-trip verification.
4. Add dirty-state protection and both confirmation flows.
5. Complete native/browser automation, manual verification, and feature status.

## Notes

- `ProjectCandidate` represents populated, definition-only, and empty state;
  it is the only persistence-to-project boundary.
- Strict decoding rejects unknown fields for the current schema rather than
  silently ignoring malformed or future structure.
- Every package contains exactly one valid value entry for every persisted
  definition; absent or extra value references are invalid.
- Persisted hierarchy order is authoritative preorder for a single rooted WBS;
  workbook sorting/reconciliation is not reused.
- Browser Blob completion is `HandedOff`, not a verified save. It preserves dirty
  state and stops a Save-before-Open operation.
- A valid active inline draft is committed before a file command. A draft that
  fails validation remains open and blocks the file command.
- A browser Open without a writable FSA handle routes later Save through Save
  As; this preserves the inability to silently overwrite a browser file.
- Browser Save As replaces a mismatched final extension with the selected
  format extension and preserves `.yaml`/`.yml` as selected by the dialog.
