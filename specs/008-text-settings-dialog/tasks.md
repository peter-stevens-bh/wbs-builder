# Tasks: Text settings dialog

**Input**: Design documents from `specs/008-text-settings-dialog/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Focused tests are required by the specification and constitution.

**Organization**: The feature has one independently testable P1 user story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Different files with no dependency on incomplete work
- **[Story]**: `US1` for the approved user story
- Exact repository paths are included in every implementation task

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the existing extension points and module structure needed
for the Text dialog without changing dependencies.

- [X] T001 Confirm the `src/model/attribute_definition/` type-module pattern and current public exports in `src/model/attribute_definition.rs`
- [X] T002 Confirm the Text edit integration points and active child routing in `src/ui/components/stdwidget_attribute_editor/mod.rs` and `src/ui/components/stdwidget_attribute_editor/settings_dialog.rs`
- [X] T003 [P] Review the shared dialog layout, validation, and focus helpers in `src/ui/components/stdwidget_dialog.rs` and `src/ui/style.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Add the UI-independent Text settings model and normalized domain
contract required by the child dialog and parent adapter.

- [X] T004 Create `TextSettings` and `TextSettingsDraft` in `src/model/attribute_definition/text.rs`, using the canonical `TextSettings.min_length` and `TextSettings.max_length` constraints, including the maximum of 160, from [data-model.md](./data-model.md#textsettings)
- [X] T005 Implement parsing and normalization in `src/model/attribute_definition/text.rs`, including blank optional bounds and length constraints from [data-model.md](./data-model.md#textsettings)
- [X] T006 Implement `TextType` and the existing `AttributeDefinitionType` contract in `src/model/attribute_definition/text.rs`, including stable type name `text`, settings retrieval, settings loading, editable draft creation, and value normalization
- [X] T007 Declare and re-export the Text adapter from `src/model/attribute_definition.rs` and update existing Text construction/normalization paths to use it
- [X] T008 Add focused Text model tests for blank bounds, `0`, equal bounds, inverted bounds, invalid numeric input, and Unicode scalar length in `src/model/attribute_definition/text.rs`

**Checkpoint**: Text settings can be represented, edited as raw strings, validated,
normalized, and applied independently of Iced.

---

## Phase 3: User Story 1 - Edit Text settings (Priority: P1) 🎯 MVP

**Goal**: A selected Text definition opens a nested dialog, displays existing
settings, validates edits, and stages a complete updated definition only on
valid Save.

**Independent Test**: Open a Text row by Edit or F3, inspect existing values,
exercise blank/boundary/invalid states, verify valid Save stages one complete
definition, and verify Cancel/Escape stages nothing.

### Child dialog implementation

- [X] T009 [P] [US1] Create the documented local event and field enums plus complete-definition state contract in `src/ui/components/stdwidget_text_settings.rs`
- [X] T010 [US1] Implement `State::new(AttributeDefinition)` and draft initialization for existing Text bounds in `src/ui/components/stdwidget_text_settings.rs`
- [X] T011 [US1] Implement blur and Save validation using `TextSettingsDraft`, preserving raw input and assigning per-field errors in `src/ui/components/stdwidget_text_settings.rs`
- [X] T012 [US1] Implement `DialogHandler::save` to return a cloned complete `AttributeDefinition` with validated Text settings and unchanged ID/name/visibility in `src/ui/components/stdwidget_text_settings.rs`
- [X] T013 [US1] Build the two-field Text settings view with Minimum and Maximum, semantic text/help styles, Save/Cancel, and documented focus scope in `src/ui/components/stdwidget_text_settings.rs`
- [X] T014 [US1] Expose and test focus movement for the Text dialog scope in `src/ui/components/stdwidget_text_settings.rs`
- [X] T015 [US1] Add child-dialog tests for invalid numeric input, inverted bounds, blank/zero/equal boundary values, valid complete-definition Save, and Cancel in `src/ui/components/stdwidget_text_settings.rs`

### Attribute editor integration

- [X] T016 [US1] Register `stdwidget_text_settings` in `src/ui/components/mod.rs`
- [X] T017 [US1] Add `Event::TextSettings(text_settings::Event)` and import the component in `src/ui/components/stdwidget_attribute_editor/mod.rs`
- [X] T018 [US1] Add `SettingsDialog::Text(usize, text_settings::State)` and typed view/key/focus/update routing in `src/ui/components/stdwidget_attribute_editor/settings_dialog.rs`
- [X] T019 [US1] Route Text rows from `update_open_type_settings_handler` to the Text child and preserve the first-field focus contract in `src/ui/components/stdwidget_attribute_editor/mod.rs`
- [X] T020 [US1] Enable the row Edit/settings control for Text definitions in `src/ui/components/stdwidget_attribute_editor/row.rs`
- [X] T021 [US1] Update active-child guards and normalized `DialogOutcome<AttributeDefinition>` dispatch to include Text in `src/ui/components/stdwidget_attribute_editor/mod.rs`
- [X] T022 [US1] Add parent integration tests proving Text settings open from Edit/F3, valid Save stages one complete definition, and Cancel/Escape preserves the pre-open parent row in `src/ui/components/stdwidget_attribute_editor/mod.rs`
- [X] T023 [US1] Add settings-adapter tests for Text key routing, focus movement, and normalized Save/Cancel outcomes in `src/ui/components/stdwidget_attribute_editor/settings_dialog.rs`
- [X] T024 [US1] Add row/view tests proving Text rows expose the Edit control and mount the child in `src/ui/components/stdwidget_attribute_editor/row.rs` and `src/ui/components/stdwidget_attribute_editor/view.rs`

### Compatibility and application behavior

- [X] T025 [US1] Verify parent Save preserves existing work-package values and clears legacy Text definition defaults without child-side work-package checks in `src/ui/components/stdwidget_attribute_editor/mod.rs` and `src/app/workspace/definitions_editor.rs`
- [X] T026 [US1] Add an application-level Save/Cancel routing scenario proving child Save does not persist until parent Save in `src/app/tests.rs`

**Checkpoint**: Text settings work end-to-end: Edit/F3, valid/invalid Save, child
Cancel/Escape, complete-definition staging, and parent persistence behavior.

---

## Phase 4: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, maintainability, and complete repository verification.

- [X] T027 [P] Add rustdoc responsibility and ownership documentation to `src/model/attribute_definition/text.rs` and `src/ui/components/stdwidget_text_settings.rs`
- [X] T028 [P] Update the Text-settings help/inventory and editing documentation to reflect the new nested dialog in `specs/007-external-dialog-help/help-inventory.md` and `README.md`
- [X] T029 Run `cargo fmt --all -- --check` and fix only files changed for this feature
- [X] T030 Run `cargo test --bin wbs-builder` and resolve regressions across dialog, editor, and workspace tests
- [X] T031 Run `cargo check --target wasm32-unknown-unknown` and resolve target-specific issues
- [X] T032 Run `cargo doc --no-deps --document-private-items` and resolve rustdoc warnings/errors for the new contracts
- [X] T033 Execute the scenarios in `specs/008-text-settings-dialog/quickstart.md` and record any manual-only gaps in that file

---

## Phase 5: Remove Text defaults

**Purpose**: Remove the Text-only default setting while preserving non-Text
defaults and existing work-package values.

- [X] T034 Clear Text definition defaults in the model and when saving parent definitions; preserve non-Text defaults and existing work-package values.
- [X] T035 Remove Text default editing and validation from the child dialog and its model contract.
- [X] T036 Update focused tests and feature documentation for Text definitions without defaults.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Phase 1 and blocks all US1 UI work.
- **User Story 1 (Phase 3)**: Depends on T004-T008.
- **Polish (Phase 4)**: Depends on the independently passing US1.
- **Remove Text defaults (Phase 5)**: Follows the original dialog implementation and updates its model, UI, tests, and documentation.

### User Story Dependencies

- **US1 (P1)**: No dependency on another story. This is the complete feature
  and the MVP.

### Within US1

- Domain adapter before child dialog Save behavior.
- Child dialog before parent adapter integration.
- Parent routing before application-level integration.
- Focused tests accompany each implemented layer.
- Integration verification follows child and parent implementation.

### Parallel Opportunities

- T003 can run alongside the review tasks in Setup.
- T009 can begin alongside late presentation-independent model work only after
  the event/state contract is fixed by T004-T006.
- T027 and T028 can run in parallel after implementation behavior is stable.

---

## Parallel Example: User Story 1

```text
Model stream:
T004 -> T005 -> T006 -> T007 -> T008

UI stream after model foundation:
T009 -> T010 -> T011 -> T012 -> T013 -> T014 -> T015

Integration stream after UI:
T016 -> T017/T018 -> T019/T020/T021 -> T022/T023/T024 -> T025/T026
```

---

## Implementation Strategy

### MVP First

1. Complete Phase 1 and Phase 2.
2. Complete T009-T015 for a working child dialog.
3. Complete T016-T021 for editor integration.
4. Stop and validate T022-T026.
5. Finish documentation and repository verification.

### Incremental Delivery

1. Deliver the validated Text model adapter.
2. Deliver an isolated child dialog with complete-definition input/output.
3. Mount it in the Attribute editor and stage complete definitions.
4. Verify application-level parent Save/Cancel behavior.
5. Polish documentation and platform checks.

## Notes

- No task assumes a pre-existing `stdwidget_text_settings.rs`.
- Every constrained field task cites `data-model.md`.
- Child Save returns a complete `AttributeDefinition`; Cancel returns no value.
- Preserve raw invalid draft input after failed Save.
- Do not add parent-level copies of Text settings fields.
