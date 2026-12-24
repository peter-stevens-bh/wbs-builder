---
description: "Task list for Open a new WBS"
---

# Tasks: Open a new WBS

**Input**: Design documents from `specs/011-open-new-wbs/`

**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`,
`contracts/new-workflow.md`, and `quickstart.md`

**Tests**: Required. Add the focused failing test before its implementation.

## Phase 1: Foundational Domain and State

**Purpose**: Build a valid fresh project and distinguish New from Close in the
existing protection pipeline.

- [x] T001 [P] [US1] Add failing fresh-project construction tests for one
  hierarchy-1 root, generated identity, no definitions, no undo, and dirty
  unassociated file state in `src/app/project.rs` and `src/app/tests.rs`
- [x] T002 [P] [US1] Add failing native-file tests for pending New intent,
  verified Save completion, and preserved state after cancellation, failure,
  handoff, and stale completion in `src/app/workspace/native_file.rs`
- [x] T003 [US1] Implement `ProjectState::new_untitled()` using one
  `WorkPackageSeed` and the existing domain WBS constructor in
  `src/app/project.rs`
- [x] T004 [US1] Replace close-only pending state with typed
  `ReplacementIntent::{Close, New}` while preserving existing Close behavior
  in `src/app/workspace/native_file.rs`

**Checkpoint**: A fresh root candidate exists and verified Save can return a
typed New replacement without conflating it with Close.

---

## Phase 2: User Story 1 - Open a new WBS (Priority: P1)

**Goal**: File > New creates a fresh dirty WBS and protects replaced content
through the existing Save/Don't Save/Cancel workflow.

**Independent Test**: New succeeds from startup and clean projects; from dirty
projects, only verified Save or confirmed discard installs the fresh root while
every cancellation/failure/handoff path preserves the old project.

### Tests

- [x] T005 [P] [US1] Add failing menu and workspace routing tests for
  File > New, including clean, dirty, and empty/startup states in
  `src/app/tests.rs`
- [x] T006 [P] [US1] Add failing valid/invalid inline-draft and modal/import/
  file-operation guard tests for New in `src/app/tests.rs`
- [x] T007 [P] [US1] Add failing complete replacement tests for root
  hierarchy, definitions, association, dirty state, editors, selection, undo,
  table, errors, prompts, and retained display preferences in
  `src/app/tests.rs`
- [x] T008 [P] [US1] Add failing prompt focus, keyboard, Escape, File-menu
  restoration, and post-success Add-attribute focus tests in
  `src/app/tests.rs`

### Implementation

- [x] T009 [US1] Enable `CommandId::New` and route File > New through the
  menu reducer in `src/ui/mod.rs` and
  `src/ui/components/stdwidget_menu_bar/update.rs`
- [x] T010 [US1] Add New, Save-before-New, Don't Save, Cancel, discard
  confirm/cancel events and typed replacement transitions in
  `src/app/workspace/native_file.rs`
- [x] T011 [US1] Add `WorkspaceState::start_new`, valid inline draft commit,
  invalid draft preservation, and blocking-operation guards in
  `src/app/workspace.rs`
- [x] T012 [US1] Connect verified pending-New Save completion and confirmed
  discard to one atomic `install_new` path in `src/app/workspace.rs`
- [x] T013 [US1] Install `ProjectState::new_untitled()`, reset dependent UI
  state, clear native association/name/format, mark dirty, retain request
  identity and display preferences in `src/app/workspace.rs`
- [x] T014 [US1] Render the New-specific Save / Don't Save / Cancel prompt and
  reuse the approved discard confirmation in `src/view.rs`
- [x] T015 [US1] Add New prompt scopes, initial Save/Yes focus, cyclic keyboard
  behavior, Escape mappings, File-menu restoration, and successful
  Add-attribute focus in `src/app/workspace.rs`,
  `src/ui/components/stdwidget_dialog.rs`, and `src/view.rs`

**Checkpoint**: File > New is independently usable and preserves the old
project on every unverified outcome.

---

## Phase 3: Integration and Verification

- [ ] T016 [US1] Add regression coverage proving Open, Close, Save, Save As,
  Import, and window commands retain their existing behavior in
  `src/app/tests.rs`
- [ ] T017 [US1] Run focused New state, project, and workspace tests in
  `src/app/project.rs`, `src/app/workspace/native_file.rs`, and
  `src/app/tests.rs`
- [ ] T018 [US1] Run `cargo test --bin wbs-builder`
- [ ] T019 [US1] Run `cargo check --target wasm32-unknown-unknown --bin wbs-builder`
- [ ] T020 [US1] Run `cargo doc --no-deps --document-private-items`
- [ ] T021 [US1] Run `cargo fmt --all -- --check` and `git diff --check`
- [ ] T022 [US1] Record automated results and remaining manual native/browser
  scenarios in `specs/011-open-new-wbs/abstract.md`

## Dependencies & Execution Order

- T001-T002 establish the failing domain/state contract before T003-T004.
- T003 and T004 unblock T009-T015.
- T005-T008 can be authored after the first state contract, with shared
  `src/app/tests.rs` coordination.
- T009 and T010 must complete before T011-T015.
- T016-T022 run only after File > New is functional.

## Parallel Opportunities

- T001 and T002 cover separate files and can run in parallel.
- T005-T008 share `src/app/tests.rs`; coordinate them even though they test
  independent behavior.
- T009 modifies menu code while T010 modifies native-file state and can run in
  parallel once the test baseline exists.

## Implementation Strategy

1. Construct the fresh domain project and typed replacement intent.
2. Add the menu command and reuse protection prompts.
3. Atomically install New and wire focus.
4. Run regressions, WASM, rustdoc, and manual-verification handoff.
