---

description: "Task list for the initial empty attributes draft feature"
---

# Tasks: initial-empty-attributes-draft

**Input**: Design documents from `/specs/006-initial-empty-attributes-draft/`

**Prerequisites**: plan.md, spec.md, architecture.md, ux.md, abstract.md, and `.specify/memory/constitution.md`

**Tests**: Required by the approved architecture, feature verification criteria, and constitution's Test-First Validation principle.

**Organization**: The feature has one independently deliverable P1 user story. Setup and foundational infrastructure already exist; no new project initialization, dependencies, model, or persistence layer is required.

## Format: `- [ ] [ID] [P?] [Story?] Description`

- **[P]**: Can run in parallel when the prerequisite tasks are complete.
- **[Story]**: `[US1]` for the feature's single P1 user story.
- Every task includes an exact file path and an observable implementation or verification outcome.

## Phase 1: Setup (No New Infrastructure)

**Purpose**: Confirm that the existing Rust/Iced project can host this narrow change.

No setup tasks are required: `Cargo.toml` already provides Rust 2024, Iced 0.14, and the existing native/WASM build configuration.

---

## Phase 2: Foundational (No New Blocking Infrastructure)

**Purpose**: Establish only prerequisites that block the feature.

No separate foundational tasks are required. The existing definitions component, workspace coordinator, Task routing, validation, and persistence boundary are the approved foundation.

**Checkpoint**: Foundation already exists; proceed directly to the independently testable P1 slice.

---

## Phase 3: User Story 1 - Start an empty Attributes project with a staged definition (Priority: P1) 🎯 MVP

**Goal**: Opening Attributes for an empty project installs one unsaved, untouched, empty-name Text draft row, focuses its name field, and preserves normal Save, Cancel, Escape, and existing-project behavior.

**Independent Test**: Open through both supported entry paths with zero saved definitions, inspect the single draft row and initial focus decision, exercise invalid/valid Save and Cancel/Escape, and verify that only valid Save changes saved project definitions.

### Tests for User Story 1 (write and run failing tests first) ⚠️

- [X] T001 [P] [US1] Add component tests for empty construction producing exactly one selected, unsaved Text draft row with an empty name, untouched validation, no type-level default, and focus at index 0 in `src\ui\components\stdwidget_attribute_editor.rs`.
- [X] T002 [P] [US1] Add component application-path tests covering both menu and direct Add Attribute opening routes, one-row draft installation, no pre-Save persistence, and the returned initial-focus Task in `src\app\tests.rs`.
- [X] T003 [US1] Add component tests for untouched invalid Save, empty-name blur feedback, valid named Save as Text, Cancel without mutating originals, and fresh-row reopening in `src\ui\components\stdwidget_attribute_editor.rs` (depends on T001).
- [X] T004 [US1] Add a component regression test proving normal `Event::Insert` still adds exactly one row with no type-level default in `src\ui\components\stdwidget_attribute_editor.rs` (depends on T001).
- [X] T005 [US1] Extend component tests to verify a non-empty saved definition snapshot produces exactly its saved row count and no automatic row in `src\ui\components\stdwidget_attribute_editor.rs` (depends on T001).
- [X] T006 [US1] Add application tests for invalid Save retention, valid Save persistence, Cancel and Escape draft disposal, cancellation feedback, and fresh reopening from an empty project in `src\app\tests.rs` (depends on T002).
- [X] T007 [US1] Add application tests for actual task-unit preservation, focus/blur ordering, root `Message::Workspace` mapping, opener focus restoration, modal blocking, and child-dialog Escape isolation in `src\app\tests.rs` (depends on T002 and T006).

### Implementation for User Story 1

- [X] T008 [US1] Factor the existing inserted `DraftRow` initialization into a private `new empty Text` constructor in `src\ui\components\stdwidget_attribute_editor.rs` (depends on T001-T005).
- [X] T009 [US1] Replace the `Event::Insert` row literal with the shared empty-row constructor while preserving selected index and `Outcome::FocusName` behavior in `src\ui\components\stdwidget_attribute_editor.rs` (depends on T008).
- [X] T010 [US1] Update `State::with_locale` so an empty saved snapshot appends exactly one constructor-created row and selects index 0, without mutating its original snapshot in `src\ui\components\stdwidget_attribute_editor.rs` (depends on T008).
- [X] T011 [US1] Add a read-only initial-focus query that returns the automatic row index without exposing private rows to workspace orchestration in `src\ui\components\stdwidget_attribute_editor.rs` (depends on T010).
- [X] T012 [US1] Change invalid-name Save handling to retain the draft, refresh all inline name errors, and return `Outcome::FocusName` for the first invalid row before any other draft validation failure in `src\ui\components\stdwidget_attribute_editor.rs` (depends on T003 and T010).
- [X] T013 [P] [US1] Update the menu-open path to select direct `definition_input_id(0)` focus for the automatic row and preserve the existing `focus_first(DEFINITIONS_SCOPE)` path for saved definitions in `src\app\workspace.rs` (depends on T011).
- [X] T014 [P] [US1] Update the direct Add Attribute path to use the same direct-or-generic opening-focus decision after installing the draft in `src\app\workspace\definitions_editor.rs` (depends on T011).
- [X] T015 [US1] Preserve and chain any pending pre-open Task with the selected definitions-opening focus Task rather than replacing either unit in `src\app\workspace.rs` (depends on T013).
- [X] T016 [P] [US1] Add a stable Iced ID to the Edit menu entry control for actual focus restoration in `src\ui\components\stdwidget_menu_bar\view.rs` (depends on T007).
- [X] T017 [P] [US1] Add stable Iced IDs to the supported Add Attribute entry controls for actual focus restoration in `src\view.rs` (depends on T007).
- [X] T018 [US1] Track the minimal opener/focus-return identity while opening either route, without changing shell or view-model ownership, in `src\app\workspace.rs` (depends on T016 and T017).
- [X] T019 [US1] Return a deliberate Iced focus Task to the recorded opener after Save, Cancel, and parent Escape close and remove the draft in `src\app\workspace\definitions_editor.rs` (depends on T018).
- [X] T020 [US1] Revalidate and preserve child-dialog Escape consumption, parent modal blocking, draft disposal, cancellation/success feedback, and the no-extra-row behavior for existing definitions through the final routed paths in `src\app\workspace\definitions_editor.rs` (depends on T012-T019).

**Checkpoint**: User Story 1 is complete only when the initial row is visible and focused, remains unsaved until valid Save, is discarded on Cancel/Escape, and existing saved projects receive no extra row.

---

## Phase 4: Polish & Cross-Cutting Verification

**Purpose**: Verify the complete P1 slice across automated checks and supported platforms without broad refactoring.

- [X] T021 Run the focused component and application tests added in `src\ui\components\stdwidget_attribute_editor.rs` and `src\app\tests.rs`, confirming all failure-first cases pass after implementation (depends on T020).
- [X] T022 Run `cargo fmt --check` and `cargo check` for the workspace defined by `Cargo.toml` (depends on T020).
- [X] T023 Run the full `cargo test` suite for `Cargo.toml` and resolve regressions caused by the feature's change to empty-draft row counts (depends on T021 and T022).
- [X] T024 Run supported native and WebAssembly checks using `Cargo.toml` and `Trunk.toml`, including the repository's target/build commands for browser compatibility (depends on T022).
- [X] T025 Perform the native, browser, keyboard-only, scrolling/resizing, and supported screen-reader scenarios documented in `specs\006-initial-empty-attributes-draft\ux.md`; record any unmet accessibility or platform verification explicitly (depends on T023 and T024). **User verification 2026-12-19: previously blocked native, browser, keyboard-only, resize/zoom, existing-definition, pointer/parity, and screen-reader scenarios pass. Touch behavior remains untested; no product defect was observed.**

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No tasks; existing project infrastructure is sufficient.
- **Foundational (Phase 2)**: No tasks; the approved architecture reuses existing infrastructure.
- **User Story 1 (Phase 3)**: Starts with failure-first tests T001 and T002.
- **Polish (Phase 4)**: Depends on completion of T020.

### User Story Dependencies

- **US1 (P1)**: Has no dependency on another story and is independently implementable and testable.
- Component construction and empty Text defaults: T001-T005 → T008-T012.
- Open-time focus routing: T002 and T011 → T013-T015.
- Close-time focus restoration: T007 and T016-T018 → T019.
- Integrated behavior: T003-T007 and T012-T019 → T020.
- Verification: T020 → T021-T025.

### Parallel Opportunities

- T001 and T002 can run in parallel because they modify different test files.
- T013 and T014 can run in parallel because the menu and direct routes are in different coordinator modules.
- T016 and T017 can run in parallel because they add stable IDs in different view modules.
- T024 can follow automated checks while manual T025 waits for the supported builds.

### Parallel Example: User Story 1

```text
Task: T001 - Component construction, defaults, validation, and focus-decision tests
Task: T002 - Application opening-route and Task-preservation tests
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete T001-T007 and confirm the new tests fail for the missing behavior.
2. Complete T008-T012 to establish the automatic row, validation focus, and constructor invariant.
3. Complete T013-T020 to route opening and closing focus without losing Tasks or changing persistence.
4. Stop and validate the full independent user journey with T021-T024.
5. Perform platform/manual verification with T025 before claiming accessibility or browser/native completion.

### Incremental Delivery

1. Establish the component-owned constructor and staged-row invariant.
2. Route direct initial focus through both opening paths.
3. Preserve invalid-Save focus and all existing modal outcomes.
4. Add actual opener focus restoration.
5. Validate automated and manual behavior increment by increment.

---

## Independent Test Criteria

- **US1**: From zero saved definitions, every permitted opening shows exactly one untouched Text draft with empty name and focus at that name; invalid Save leaves the draft and project state intact, valid Save persists exactly one Text definition, Cancel/Escape discard it, reopening repeats the behavior, and saved projects receive no extra row.

## Notes

- Write test tasks before implementation and verify that they fail for the intended missing behavior.
- Keep automatic row state `id: None` and never mutate `ProjectState::definitions` during open or Cancel.
- Preserve typed `Element::map`, explicit `Task::chain`, local editor ownership, stable row `name_key` blur identity, and the existing Save/Cancel feedback.
- Do not introduce dependencies, model fields, subscriptions, timers, asynchronous services, or a new component tree.
