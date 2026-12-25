---
description: "Task list for drag/drop workpackage reparenting"
---

# Tasks: Drag/drop of selected workpackage

**Input**: Design documents from `specs/015-drag-drop-workpackage/`

**Tests**: Required. Write focused tests before each implementation slice.

## Phase 1: Domain Reparenting

**Purpose**: Provide an atomic stable-ID reparent operation and validation.

- [X] T001 [US1] Add failing model tests for valid root/non-root append,
  subtree movement, code mapping, stable IDs/values, sparse old-parent codes,
  self/current-parent/descendant/root-source/unknown/overflow failures in
  `src/model/work_breakdown_structure.rs`
- [X] T002 [US1] Add `ReparentResult`, `ReparentError`, and
  `validate_reparent` in `src/model/work_breakdown_structure.rs`
- [X] T003 [US1] Implement clone-atomic `reparent` that appends the complete
  source subtree to the target and returns old-to-new hierarchy mappings in
  `src/model/work_breakdown_structure.rs`
- [X] T004 [US1] Export the reparenting contract from `src/model/mod.rs`

**Checkpoint**: Stable-ID reparent is valid and atomic without UI.

## Phase 2: Project Transaction

**Purpose**: Commit a pending cell edit and structural move atomically.

- [X] T005 [US1] Add failing project tests for valid pending edit plus move,
  invalid edit rollback, remapped prior undo, no structural undo entry, and
  unchanged history on failure in `src/app/project.rs`
- [X] T006 [US1] Add `Project::reparent` with cloned-WBS draft commit, move,
  history record, and code remap in `src/app/project.rs`

## Phase 3: Table Drag State

**Purpose**: Own transient drag identity, target, token, selection restoration,
and keyboard state in the WBS table.

- [X] T007 [P] [US1] Add failing table-state tests for begin/cancel/complete,
  stale token, duplicate release, target enter/exit ordering, selection
  snapshot, and project-reset invalidation in
  `src/ui/components/stdwidget_wbs_table.rs`
- [X] T008 [US1] Add private `DragState`, session token, source, target,
  selection snapshot, and lifecycle methods in
  `src/ui/components/stdwidget_wbs_table.rs`
- [X] T009 [US1] Add typed drag events and outcomes for grip press, target
  enter/exit, drop, cancel, and keyboard move in
  `src/ui/components/stdwidget_wbs_table.rs`

## Phase 4: Pointer and Keyboard View

**Purpose**: Render the grip and target feedback and emit layout-safe pointer
events.

- [X] T010 [P] [US1] Add failing view/model tests for root grip absence,
  `::` affordance, source/target feedback, and keyboard move target navigation
  in `src/ui/components/stdwidget_wbs_table.rs` and `model.rs`
- [X] T011 [US1] Add the hierarchy grip and per-row enter/exit/release drop
  events using stable package IDs in
  `src/ui/components/stdwidget_wbs_table.rs`
- [X] T012 [US1] Add keyboard grip pickup, Up/Down target navigation, Enter drop,
  Escape/Tab cancel, and visible/status feedback in
  `src/ui/components/stdwidget_wbs_table.rs`
- [X] T013 [US1] Add valid/invalid root/self/current-parent/descendant visual
  presentation using text/symbol plus non-color feedback in
  `src/ui/components/stdwidget_wbs_table.rs`

## Phase 5: Workspace Routing and Atomic Commit

**Purpose**: Connect table outcomes to the project transaction and preserve
draft, focus, dirty, and modal guarantees.

- [X] T014 [P] [US1] Add failing workspace tests for start guards, valid drop,
  invalid draft, failed move, stale/missing target, selection restoration,
  dirty state, focus, and modal suppression in `src/app/tests.rs`
- [X] T015 [US1] Route drag events/outcomes through
  `src/app/workspace/table/events.rs` and `actions.rs`
- [X] T016 [US1] Add workspace begin-drag and commit-cancel helpers in
  `src/app/workspace.rs`
- [X] T017 [US1] Split button release from cursor leave/focus loss cancellation
  and map drag lifecycle events in `src/app.rs` and
  `src/app/workspace.rs`
- [X] T018 [US1] Atomically commit the pending editor edit and reparent, close
  the editor on success, mark dirty, select the moved row, and restore draft
  focus on failure in `src/app/workspace.rs`
- [X] T019 [US1] Suppress unrelated menus, resize, editor, undo, view-change,
  and file commands while drag is active in
  `src/app/workspace.rs`

## Phase 6: Integration and Persistence

- [ ] T020 [US1] Add moved-hierarchy round-trip tests through JSON, XML, and
  YAML in `src/app/tests.rs`
- [ ] T021 [US1] Add regression tests for existing row menus, import/New/Open,
  modal isolation, and stale actions in `src/app/tests.rs`
- [ ] T022 [US1] Run focused domain/project/table/workspace drag tests.
- [ ] T023 [US1] Run `cargo test`.
- [ ] T024 [US1] Run `cargo check --target wasm32-unknown-unknown`.
- [ ] T025 [US1] Run `cargo doc --no-deps --document-private-items`.
- [ ] T026 [US1] Run `cargo fmt --all -- --check` and `git diff --check`.
- [ ] T027 [US1] Create `featurespecs/015-review-summary.md` after automation
  with changed/preserved file summaries, checks, and pending manual scenarios.

## Dependencies

- T001-T004 → T005-T006 → UI state.
- T007-T013 depends on the domain result types but can proceed in parallel with
  project transaction tests after T004.
- T014-T019 depends on T006 and T008-T013.
- T020-T027 depends on complete implementation.

## MVP

1. Domain reparent and atomic project transaction.
2. Pointer drag with cancel and valid/invalid feedback.
3. Keyboard move, persistence, and integration verification.
