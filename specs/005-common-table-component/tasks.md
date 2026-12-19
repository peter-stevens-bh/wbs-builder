# Tasks: Common Table Component

**Input**: Design documents from `/specs/005-common-table-component/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/common-table.md

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel
- **[Story]**: Which user story this task belongs to
- Include exact file paths

## Phase 1: Setup (Shared Infrastructure)

- [X] T001 Create `src/ui/components/mod.rs` and `src/ui/components/stdwidget_table.rs` component modules and register them in `src/ui/mod.rs`
- [X] T002 [P] Review existing WBS table assembly and preserve its public behavior in `src/view/wbs_table.rs`

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish the reusable Iced table boundary before migrating the WBS adapter.

- [X] T003 Move shared table constants and border/presentation helpers from `src/view/wbs_table.rs` into `src/ui/components/stdwidget_table.rs`
- [X] T004 Implement generic `TableColumn<Row, Message>`, `TableOptions<Message>`, separator hit-testing, and the resizable Iced widget wrapper in `src/ui/components/stdwidget_table.rs`
- [X] T005 Export centralized `src/ui/components::stdwidget_table` APIs from `src/ui/components/mod.rs`
- [X] T006 [P] Add component tests for border thickness/color, separator hit-testing, viewport bounds, and empty generic table assembly in `src/ui/components/stdwidget_table.rs`

**Checkpoint**: The reusable component foundation is ready and independently testable.

## Phase 3: User Story 1 - Centralized Table Presentation (Priority: P1) MVP

**Goal**: Application code can assemble a table through one reusable component without local presentation boilerplate.

**Independent Test**: Build a generic table through `IcedTable` and verify centralized border, separator, header, sizing, and cursor behavior with no WBS types.

- [X] T007 [P] [US1] Add centralized generic table assembly and header presentation APIs in `src/ui/components/stdwidget_table.rs`
- [X] T008 [P] [US1] Add generic column/row assembly tests that prove WBS-independent usage in `src/ui/components/stdwidget_table.rs`
- [X] T009 [US1] Replace direct `iced::widget::table` assembly in `src/view/wbs_table.rs` with the reusable component adapter
- [X] T010 [US1] Remove WBS-local border, separator, and `ResizableTable` implementation from `src/view/wbs_table.rs`
- [X] T011 [US1] Centralize table header styling and expose an adapter-friendly header function in `src/ui/components/stdwidget_table.rs`

**Checkpoint**: User Story 1 is complete and a generic table is usable without feature styling.

## Phase 4: User Story 2 - Preserve Existing Table Workflows (Priority: P1)

**Goal**: The WBS table keeps editing, undo, selection, resizing, scrolling, and row context behavior unchanged.

**Independent Test**: Run all existing table/application tests and smoke-check native/browser workflows after migration.

- [X] T012 [P] [US2] Preserve WBS row and column mapping through an adapter in `src/view/wbs_table.rs`
- [X] T013 [P] [US2] Adapt separator start and cursor resize messages to existing `Message::StartColumnResize` behavior in `src/view/wbs_table.rs`
- [X] T014 [US2] Re-map existing separator and border tests to the reusable component and retain WBS workflow tests in `src/view/wbs_table.rs`
- [X] T015 [US2] Verify horizontal scrolling and separator hit-testing remain correct through `src/ui/components/stdwidget_table.rs`
- [X] T016 [US2] Run `cargo test --locked` and correct observable table regressions
- [X] T017 [US2] Run `cargo check --locked --target wasm32-unknown-unknown` and `trunk build --locked`

**Checkpoint**: Existing WBS table behavior is preserved on native and WASM builds.

## Phase 5: User Story 3 - Reusable Component Extension (Priority: P2)

**Goal**: Future Iced widgets follow the common component module and extension conventions.

**Independent Test**: Review the component API and confirm a future table or widget can customize presentation through options/hooks without modifying component internals or importing WBS types.

- [X] T018 [P] [US3] Document generic presentation and lifecycle extension hooks in `src/ui/components/stdwidget_table.rs`
- [X] T019 [P] [US3] Ensure no WBS model types or app messages are referenced by `src/ui/components/stdwidget_table.rs`
- [X] T020 [US3] Add a reusable component usage example or contract validation for a non-WBS table in `specs/005-common-table-component/contracts/common-table.md`

**Checkpoint**: The common component boundary is reusable and extension-friendly.

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T021 [P] Run `cargo fmt --all -- --check`
- [X] T022 [P] Run `cargo clippy --locked --all-targets -- -D warnings`
- [X] T023 Update componentization documentation in `README.md`
- [X] T024 Run the browser smoke workflow from `specs/005-common-table-component/quickstart.md`
- [X] T025 Review the final diff for domain leakage, duplicate table styling, and unrelated changes

## Dependencies & Execution Order

- **Setup (Phase 1)**: starts immediately.
- **Foundational (Phase 2)**: blocks all user stories.
- **User Story 1**: starts after Phase 2.
- **User Story 2**: starts after Phase 3 for adapter integration.
- **User Story 3**: starts after Phase 2 and can proceed alongside User Story 2.
- **Polish**: starts after all user stories are complete.

## Parallel Opportunities

- T002 can run with T001.
- T006 can run after component APIs are added.
- T007 and T008 can proceed together.
- T012 and T013 can proceed together.
- T018 and T019 can proceed together.
- T021 and T022 can run together after implementation.

## Implementation Strategy

### MVP First

1. Complete Setup and Foundational phases.
2. Complete User Story 1.
3. Validate generic table assembly.
4. Complete User Story 2 before polish.

### Incremental Delivery

1. Add the common component module.
2. Migrate the WBS adapter.
3. Run full native/WASM validation.
4. Document the reusable boundary.

## Notes

- Each phase should preserve existing behavior.
- Test tasks precede implementation where practical.
- Mark each completed task with `[X]`.
