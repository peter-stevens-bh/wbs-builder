# Tasks: VS Code-Style Application Styling

**Input**: Design documents from `/specs/003-vscode-style/`

**Prerequisites**: plan.md (required), spec.md (required), research.md, data-model.md, quickstart.md

**Tests**: No separate test framework is added. Add focused unit coverage where presentation
logic is extracted, and preserve existing Cargo and Node startup behavior tests.

**Organization**: Tasks are grouped by user story so each styling increment can be validated independently.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the existing application layout before presentation changes

- [x] T001 Review the Iced surfaces and static startup markup in src/view.rs, src/main.rs, and index.html
- [x] T002 Review existing behavior coverage in src/app.rs and web/bootstrap.test.js

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish the shared visual foundation required by every story

**CRITICAL**: Complete this phase before story-specific styling changes

- [x] T003 Define named VS Code-inspired palette constants in src/view.rs for surfaces, text,
  borders, selection, focus, disabled text, and modal overlay
- [x] T004 Centralize Iced button/container styling helpers in src/view.rs for consistent reuse
- [x] T005 Add matching dark loading and recovery variables to index.html
- [x] T006 Run the existing behavior tests before styling changes with cargo test --locked and
  node --test web/bootstrap.test.js

**Checkpoint**: Shared palette and baseline tests are ready

---

## Phase 3: User Story 1 - Recognizable VS Code Visual Style (Priority: P1) MVP

**Goal**: Apply a cohesive dark VS Code-inspired theme to the complete application shell

**Independent Test**: Open the app and confirm the menu bar, workspace, menus, About dialog,
loading state, and recovery state use consistent dark surfaces and typography

### Implementation for User Story 1

- [x] T007 [P] [US1] Replace the light Iced application shell theme in src/main.rs and src/view.rs
- [x] T008 [P] [US1] Restyle the menu bar and workspace content in src/view.rs
- [x] T009 [P] [US1] Restyle dropdown surfaces and menu-item commands in src/view.rs
- [x] T010 [P] [US1] Restyle the About dialog and modal overlay in src/view.rs
- [x] T011 [P] [US1] Restyle loading and recovery markup in index.html and web/bootstrap.js

**Checkpoint**: User Story 1 is visually complete and existing behavior remains unchanged

---

## Phase 4: User Story 2 - Clear Interaction Feedback (Priority: P2)

**Goal**: Make idle, hover, open, selected, disabled, and keyboard-focus states clearly distinct

**Independent Test**: Navigate the menu labels and items with pointer and keyboard and verify
every state is distinguishable without changing layout

### Implementation for User Story 2

- [x] T012 [P] [US2] Implement distinct idle, hover, open, focused, and disabled Iced control states
  in src/view.rs
- [x] T013 [P] [US2] Add deterministic unit coverage for presentation state helper behavior in
  src/view.rs
- [x] T014 [US2] Verify menu and About focus treatments preserve src/app.rs state behavior
- [x] T015 [US2] Verify startup recovery status remains visible and announced in index.html

**Checkpoint**: User Stories 1 and 2 provide cohesive appearance and clear feedback

---

## Phase 5: User Story 3 - Responsive Workspace Presentation (Priority: P3)

**Goal**: Keep the styled shell, menus, and dialog usable at supported desktop sizes and zoom

**Independent Test**: Inspect 640x480, 1280x720, 1920x1080, and 200 percent effective zoom with
no clipping or horizontal page scrolling

### Implementation for User Story 3

- [x] T016 [P] [US3] Adjust compact Iced dimensions and spacing in src/view.rs for 640px layouts
- [x] T017 [P] [US3] Constrain dropdown and About-panel positioning in src/view.rs
- [x] T018 [P] [US3] Update static viewport and startup layout rules in index.html
- [x] T019 [US3] Validate keyboard focus and close/dismiss reachability against src/app.rs behavior

**Checkpoint**: All user stories are complete and independently usable

---

## Phase N: Polish & Cross-Cutting Concerns

**Purpose**: Final consistency, documentation, and full validation

- [x] T020 [P] Update README.md browser/setup documentation for the final dark presentation
- [x] T021 [P] Format Rust sources with cargo fmt --all
- [x] T022 Run cargo test --locked
- [x] T023 Run cargo check --locked --target wasm32-unknown-unknown
- [x] T024 Run cargo clippy --locked --all-targets
- [x] T025 Run node --test web/bootstrap.test.js
- [x] T026 Run trunk build --release --locked
- [x] T027 Execute manual checks from specs/003-vscode-style/quickstart.md
- [x] T028 Review the final diff for behavior changes outside presentation scope

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies
- **Foundational (Phase 2)**: Depends on Setup; blocks all user stories
- **User Story 1 (Phase 3)**: Depends on Foundational
- **User Story 2 (Phase 4)**: Depends on Foundational and can integrate with US1
- **User Story 3 (Phase 5)**: Depends on Foundational and may refine US1/US2 surfaces
- **Polish (Phase N)**: Depends on all desired stories completing

### User Story Dependencies

- **US1**: Independent after Foundational
- **US2**: Uses the shared palette and style helpers created for US1
- **US3**: Uses US1/US2 surfaces and layout behavior

### Within Each User Story

- Existing behavior tests precede implementation
- Shared styles precede story-specific surface changes
- Core styling precedes manual browser validation
- Story complete before moving to the next priority

---

## Parallel Opportunities

- T003 and T005 can be developed in parallel because they target separate files
- US1 tasks T007-T010 can run in parallel once T003-T004 define shared styles
- T012-T013 can run in parallel because one changes Iced helpers and one adds unit coverage
- US3 layout tasks T016-T018 can run in parallel in separate Iced and HTML presentation areas
- Documentation and Rust formatting can run in parallel during Polish

---

## Parallel Example: User Story 1

```text
T007 [US1] Replace the Iced application theme in src/main.rs and src/view.rs
T008 [US1] Restyle the menu bar and workspace in src/view.rs
T009 [US1] Restyle dropdown surfaces in src/view.rs
T010 [US1] Restyle the About dialog in src/view.rs
T011 [US1] Restyle startup markup in index.html
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phases 1-2
2. Complete Phase 3
3. Stop and validate US1 independently
4. Demo or continue to interaction and responsive increments

### Incremental Delivery

1. Complete Setup and Foundational work
2. Add US1 dark VS Code-inspired shell
3. Add US2 interaction feedback
4. Add US3 responsive presentation
5. Complete final validation

### Parallel Team Strategy

1. Complete Setup and Foundational together
2. Then implement US1, US2, and US3 in separate work areas
3. Finish with shared validation and diff review

---

## Notes

- [P] tasks = different files or independent work with no incomplete-task dependency
- [Story] labels apply only to user-story phases
- Keep behavior changes in src/app.rs or web/bootstrap.js out of scope unless required to fix
  a styling regression
- Commit after logical groups rather than each small edit
