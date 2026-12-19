# Tasks: WBS Import and Hierarchical View

**Input**: Design documents from `/specs/004-wbs-import-view/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: The project constitution requires unit coverage for all logic. Tasks include
test-first coverage for hierarchy codes, workbook parsing, import validation, relationships,
and hierarchy layout helpers.

**Organization**: Tasks are grouped by user story to enable independent implementation and
validation of import and hierarchical viewing.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Maps the task to the user story from spec.md
- Every task includes an exact repository path

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare the project and dependency baseline

- [x] T001 Add calamine 0.40.0 as a locked dependency in Cargo.toml
- [x] T002 Add browser file API support and required web-sys features in Cargo.toml
- [x] T003 [P] Review the existing Iced view and state boundaries in src/app.rs and src/view.rs
- [x] T004 [P] Review the existing menu commands and WorkPackage contract in src/model.rs

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Add the model and validation foundation required by both stories

**CRITICAL**: No user story work can begin until this phase is complete

### Tests

- [x] T005 Write failing unit tests for positive dot-separated parsing, parent derivation,
  root handling, and ordering of `HierarchyCode` in src/model.rs
- [x] T006 Write failing unit tests for duplicate codes, missing root `1`, missing parents,
  and duplicate work-package relationships in src/model.rs

### Implementation

- [x] T007 Implement `HierarchyCode` as a vector-backed typed value in src/model.rs; implement
  `HierarchyCode.segments`, parent derivation, display, duplicate detection support, and numeric
  ordering (`HierarchyCode` from data-model.md)
- [x] T008 Extend the WorkPackage model in src/model.rs with hierarchy code, abstract, description,
  parent, and ordered child fields: `WorkPackage.id` remains `WorkPackageId`,
  `WorkPackage.hierarchy_code` uses `HierarchyCode`, `WorkPackage.name/abstract` is required
  non-empty text, `WorkPackage.description` preserves multi-line text, `WorkPackage.parent_id`
  is optional, and `WorkPackage.children` is ordered
- [x] T009 Implement a concrete in-memory work-package collection and atomic import result type
  in src/model.rs (`ImportedWorkbook.rows`, `ImportedWorkbook.hierarchy_codes`,
  `ImportedWorkbook.worksheet_count`, and `ImportError` from data-model.md)
- [x] T010 Implement complete hierarchy validation in src/model.rs and unit-test the root,
  parent, duplicate, and relationship rules (`WorkPackage.hierarchy_code`,
  `WorkPackage.parent_id`, `WorkPackage.children`, and `HierarchyCode` from data-model.md)

**Checkpoint**: Hierarchy and model foundations are validated before import or view work

---

## Phase 3: User Story 1 - Import an Excel WBS (Priority: P1) MVP

**Goal**: Let a user select a valid one-sheet `.xls` workbook and atomically replace the
in-memory work-package collection

**Independent Test**: Import a valid workbook and confirm all rows appear once with the correct
hierarchy, abstract, description, and relationships; repeat invalid cases and confirm that no
partial collection replaces the previous state

### Tests for User Story 1

- [x] T011 [US1] Add workbook parser tests using representative BIFF fixtures or generated
  workbook bytes in src/model.rs
- [x] T012 [US1] Add parser tests for exactly one worksheet, header/column order, empty
  required cells, unreadable files, and malformed hierarchy values in src/model.rs
- [x] T013 [P] [US1] Add app-state tests proving successful imports replace atomically and failed
  imports preserve the previous collection in src/app.rs

### Implementation for User Story 1

- [x] T014 [US1] Implement `.xls` parsing from workbook bytes in src/model.rs using calamine,
  returning candidates for `ImportedWorkbook.rows` after excluding the header row
- [x] T015 [US1] Implement worksheet-count and ordered-column validation in src/model.rs
  (`ImportedWorkbook.worksheet_count` must equal exactly one)
- [x] T016 [US1] Implement row-to-work-package conversion in src/model.rs so
  `WorkPackage.hierarchy_code` is parsed, `WorkPackage.name/abstract` is required and non-empty,
  `WorkPackage.description` preserves multi-line text, and parent/child relationships are linked
- [x] T017 [US1] Add import actions and atomic import state transitions to src/app.rs
  (Idle, Reading, Validating, Imported, Error)
- [x] T018 [US1] Add browser file selection and byte-reading support in src/startup.rs and
  index.html, sending a terminal success or read-error result to the app
- [x] T019 [US1] Add an enabled import command and visible import/error controls in src/view.rs
  and src/app.rs according to specs/004-wbs-import-view/contracts/import-ui.md
- [x] T020 [US1] Integrate successful parsed imports into the existing menu/workspace flow without
  changing disabled menu commands or keyboard behavior in src/app.rs and src/view.rs

**Checkpoint**: A valid workbook imports atomically and invalid or unreadable workbooks leave
the existing data unchanged with a corrective error

---

## Phase 4: User Story 2 - View the WBS as a Hierarchy (Priority: P2)

**Goal**: Render imported work packages root-first with hierarchy-code/abstract boxes and
visible parent-child connectors

**Independent Test**: Import or seed a valid hierarchy and verify code `1` is the root,
children are numerically ordered, each box shows code and abstract, and each child is connected
to its direct parent

### Tests for User Story 2

- [x] T021 [P] [US2] Add failing unit tests for root-first ordering and sibling numeric ordering
  in src/model.rs (`HierarchyCode` and `WorkPackage.children` from data-model.md)
- [x] T022 [P] [US2] Add failing unit tests or pure layout helpers for parent-child connector
  geometry in src/view.rs

### Implementation for User Story 2

- [x] T023 [US2] Build an ordered root-first hierarchy view model in src/model.rs using
  `WorkPackage.parent_id` and `WorkPackage.children`; keep code `1` as the root
- [x] T024 [US2] Render each work package as a dark-themed box showing
  `WorkPackage.hierarchy_code` and `WorkPackage.name/abstract` in src/view.rs
- [x] T025 [US2] Render visible connector lines between each package and
  `WorkPackage.parent_id` in src/view.rs
- [x] T026 [US2] Integrate the hierarchy into the existing workspace and preserve the existing
  VS Code-inspired presentation in src/view.rs
- [x] T027 [US2] Make the hierarchy viewport scrollable and keep package focus/reachability usable
  for large collections in src/view.rs

**Checkpoint**: Imported hierarchies are readable, rooted at code `1`, ordered, and connected

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Final documentation, validation, and behavior regression checks

- [x] T028 [P] Add a valid and invalid `.xls` validation procedure to
  specs/004-wbs-import-view/quickstart.md
- [x] T029 [P] Update README.md with `.xls` import support, in-memory scope, and run instructions
- [x] T030 Run cargo fmt --all -- --check
- [x] T031 Run cargo test --locked
- [x] T032 Run cargo check --locked --target wasm32-unknown-unknown
- [x] T033 Run cargo clippy --locked --all-targets
- [x] T034 Run node --test web/bootstrap.test.js
- [x] T035 Run trunk build --release --locked
- [x] T036 Execute browser smoke checks for valid import, invalid import, hierarchy connectors,
  menu behavior, and supported viewports from
  specs/004-wbs-import-view/quickstart.md
- [x] T037 Review the final diff to confirm no editing, saving, exporting, or persistence behavior
  was added outside the specification

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies
- **Foundational (Phase 2)**: Depends on Setup and blocks all user stories
- **User Story 1 (Phase 3)**: Depends on Foundational
- **User Story 2 (Phase 4)**: Depends on Foundational and should integrate after US1 model state
- **Polish (Phase 5)**: Depends on both user stories

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational; it creates validated import state
- **User Story 2 (P2)**: Requires import data types but can be independently tested with seeded
  valid work packages

### Within Each User Story

- Test tasks precede corresponding implementation tasks
- Model and parsing work precedes app integration
- App import state precedes import UI integration
- Ordered hierarchy data precedes rendered connectors
- Each story completes before manual validation

---

## Parallel Opportunities

- T005-T006 run sequentially in `src/model.rs` to avoid conflicting edits
- T011-T012 run sequentially in `src/model.rs`; T013 can run in parallel in `src/app.rs`
- T014-T015 run sequentially in `src/model.rs`
- T024-T025 run sequentially in `src/view.rs`
- T028-T029 can run together for documentation
- T030-T035 validation commands can be sequenced as repository build gates

---

## Parallel Example: User Story 1

```text
T011 [US1] Workbook parser tests
T012 [US1] Worksheet and hierarchy validation tests
T013 [US1] Atomic app import-state tests
T014 [US1] Calamine `.xls` parser
T015 [US1] Worksheet and column validation
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phases 1-2
2. Complete Phase 3
3. Stop and validate valid/invalid import behavior independently
4. Add hierarchy rendering only after import MVP passes

### Incremental Delivery

1. Setup and model foundation
2. Add atomic `.xls` import
3. Add hierarchical view
4. Run complete validation and browser smoke tests

---

## Notes

- [P] tasks are independent files or test/implementation areas
- [US1] and [US2] labels identify story-owned work
- Tasks reference canonical constrained fields from data-model.md
- Editing, saving, exporting, and persistence remain explicitly out of scope
