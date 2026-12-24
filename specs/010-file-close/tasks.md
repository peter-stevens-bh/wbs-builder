---
description: "Task list for File Close"
---

# Tasks: File Close

**Input**: Design documents from `specs/010-file-close/`

**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`,
`contracts/close-workflow.md`, and `quickstart.md`

**Tests**: Required. Write each focused failing test before its implementation.

## Phase 1: Foundational State (Blocking)

**Purpose**: Add pure Close transitions without UI or reset side effects.

- [x] T001 [US1] Add failing tests for empty, clean, dirty, Cancel, and
  Don't Save Close transitions in `src/app/workspace/native_file.rs`
- [x] T002 [US1] Add failing tests for pending-close verified, cancelled,
  failed, handed-off, and stale save completions in
  `src/app/workspace/native_file.rs`
- [x] T003 [US1] Add `ClosePrompt`, close events, pending-close state, and pure
  Close transition methods in `src/app/workspace/native_file.rs`, resolving
  `data-model.md` `ClosePrompt` and `Pending Close.close_pending_after_save`
- [x] T004 [US1] Make accepted verified Save consume pending Close and prevent
  nonverified or stale completion from clearing state in
  `src/app/workspace/native_file.rs`

**Checkpoint**: The native-file state machine has an observable Close contract
and Save completion cannot close on unverified/stale results.

---

## Phase 2: User Story 1 - Close the current WBS (Priority: P1)

**Goal**: File > Close protects unsaved work, optionally saves, confirms discard,
and atomically leaves an empty application project.

**Independent Test**: A populated project can close after verified Save or
confirmed discard; every Cancel/failure/handoff path preserves the original
project. Empty Close is a complete no-op.

### Tests

- [x] T005 [P] [US1] Add failing `ProjectState::has_content` tests for
  populated, definition-only, package-only, and empty state in
  `src/app/project.rs`
- [x] T006 [P] [US1] Add failing complete-reset tests covering project,
  association, dirty state, editors, selection, table, import, prompts, and
  undo in `src/app/tests.rs`
- [x] T007 [P] [US1] Add failing File-menu and keyboard/focus routing tests for
  Save / Don't Save / Cancel and Yes / No in `src/app/tests.rs`
- [x] T008 [P] [US1] Add failing invalid-draft and modal-isolation Close tests in
  `src/app/tests.rs`

### Implementation

- [x] T009 [US1] Add `ProjectState::has_content()` and a complete default/reset
  helper contract in `src/app/project.rs`
- [x] T010 [US1] Add `CommandId::Close` label, enabled state, File menu order,
  and command reducer support in `src/ui/mod.rs` and
  `src/ui/components/stdwidget_menu_bar/update.rs`
- [x] T011 [US1] Route File > Close through `src/app/workspace.rs`, committing
  a valid inline draft first and preserving an invalid draft
- [x] T012 [US1] Add one atomic workspace Close reset method in
  `src/app/workspace.rs`, clearing project, file state, editors, selection,
  table, import, modal feedback, and undo while preserving request generation
  and global preferences
- [x] T013 [US1] Connect accepted clean close, confirmed discard, and verified
  pending-close Save completion to the reset method in
  `src/app/workspace.rs`
- [x] T014 [US1] Add Close prompt scopes, initial focus, cyclic keyboard
  navigation, Escape behavior, and File-menu focus restoration in
  `src/ui/components/stdwidget_dialog.rs` and `src/app/workspace.rs`
- [x] T015 [US1] Render the Save / Don't Save / Cancel dialog and the
  “Are you sure you want to close the WBS without saving?” Yes / No dialog in
  `src/view.rs`
- [x] T016 [US1] Block Close under active file, picker, import, editor, and
  modal operations through the existing workspace guards in
  `src/app/workspace.rs`

**Checkpoint**: File > Close is independently functional for clean, dirty,
discarded, saved, cancelled, failed, and handoff paths.

---

## Phase 3: Integration and Verification

**Purpose**: Prove no existing file workflow changed.

- [x] T017 [US1] Add integration coverage proving Open, Save, Save As, Import,
  and window-command behavior are unchanged after Close routing in
  `src/app/tests.rs`
- [x] T018 [US1] Run focused Close state and workspace tests in
  `src/app/workspace/native_file.rs` and `src/app/tests.rs`
- [x] T019 [US1] Run `cargo test --bin wbs-builder`
- [x] T020 [US1] Run `cargo check --target wasm32-unknown-unknown --bin wbs-builder`
- [x] T021 [US1] Run `cargo doc --no-deps --document-private-items`
- [x] T022 [US1] Run `cargo fmt --all -- --check` and `git diff --check`
- [x] T023 [US1] Record automated results and manual native/browser scenarios in
  `specs/010-file-close/abstract.md`

## Dependencies & Execution Order

- T001-T002 define the failing state contract before T003-T004.
- T005-T008 can be authored in parallel after the state contract is known.
- T003-T004 must complete before UI/workspace routing T011-T016.
- T009-T010 can proceed in parallel after focused tests exist.
- T011 depends on T003-T004 and T009-T010.
- T012-T016 depend on the Close state and content predicate.
- T017-T023 run only after File > Close is functional.

## Parallel Opportunities

- T005, T006, T007, and T008 cover separate tests in `src/app/project.rs` and
  `src/app/tests.rs`; coordination is required because most workspace tests
  share `src/app/tests.rs`.
- T009 and T010 modify separate files and can proceed independently.
- Formatting, documentation, and status evidence run after implementation.

## Implementation Strategy

### MVP

1. Complete T001-T004.
2. Add Close command, prompts, and verified/discard reset through T016.
3. Stop and validate the independently testable File > Close flow.

### Delivery

1. State-machine contract.
2. Atomic project reset and menu routing.
3. Keyboard/focus integration.
4. Regression, WASM, rustdoc, and manual verification evidence.
