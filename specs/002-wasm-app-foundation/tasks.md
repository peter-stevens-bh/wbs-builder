---
description: "Implementation tasks for the WebAssembly application foundation"
---

# Tasks: WebAssembly Application Foundation

**Input**: Design documents in `specs\002-wasm-app-foundation\`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/shell.md](contracts/shell.md), [quickstart.md](quickstart.md).

**Tests**: Required by FR-014 and the constitution. Write focused tests before behavior,
establish that they fail for the intended missing behavior, then implement.

**Organization**: Setup, shared prerequisites, independently verifiable story increments,
and cross-cutting acceptance validation. All tasks start unchecked; no implementation is claimed.

**Execution amendment (2026-12-08)**: The owner explicitly requested skipping browser
validation. Browser checks in T005, T010, T013, T020, T024, and T026-T028 are not execution
gates for the remaining implementation and must be reported as NOT RUN, not checked as
passed. Automated logic tests and native/wasm/release builds remain required.
The owner also approved UUID-backed WorkPackage relationship signatures under constitution 1.1.0.

## Format: `[ID] [P?] [Story] Description`

- `[P]` indicates a parallel opportunity after its stated prerequisites complete.
- `[US1]`, `[US2]`, `[US3]` identify the specification's user stories.
- Paths are repository-relative; commands run from the repository root in PowerShell.
- Dependencies below are authoritative; do not infer independence from adjacent task numbers.

## Path Conventions

Single Rust package: `src\`, `web\`, root build/host files, and `README.md`.
Planning and acceptance notes stay under `specs\002-wasm-app-foundation\`.
Do not change ignored-artifact policy or introduce a backend, domain editor, or new framework.

## Phase 1: Setup

**Purpose**: Establish a trustworthy baseline and reproducible browser build configuration.

- [X] T001 Recheck the dirty worktree and run `cargo test --locked`; inspect the previously undefined `C4Picture` in `src\model.rs` and record the actual baseline in `specs\002-wasm-app-foundation\quickstart.md`; if it still fails, obtain owner resolution or explicit authorization before correcting the user-owned declaration, preserving all other edits and never excluding the model from the build.
- [X] T002 Configure Iced 0.14 WebGL and embedded-font support plus only necessary wasm bridge dependencies in `Cargo.toml`, retaining Rust 2024 and existing dependencies; resolve `Cargo.lock`, inspect wasm UUID/getrandom dependencies, and add browser features only if required by actual compilation.
- [X] T003 Add the minimal Trunk Rust entry in `index.html` and local address/static output configuration in `Trunk.toml`; verify installed prerequisites and install Trunk 0.22.2 or the wasm target only if missing, then establish a successful wasm build.

**Checkpoint**: Existing domain tests and a minimal wasm build can run without hidden errors.
If owner input is required by T001, stop the dependent implementation rather than assuming consent.

## Phase 2: Foundational

**Purpose**: Prove the Iced integration assumptions before implementing user-facing behavior.

- [X] T004 Replace the Hello World composition in `src\main.rs` with minimal crate-private application wiring in `src\app.rs` and `src\view.rs`, preserve the model module, and inject a readiness callback at construction without adding public concrete services or browser globals to pure update logic.
- [ ] T005 Prove actual canvas/widget keyboard entry, visible focus, programmatic focus, and Tab/Shift+Tab exit to browser chrome using the minimal shell in `src\view.rs`; record Edge/Chrome/Firefox versions and observations in `specs\002-wasm-app-foundation\quickstart.md`, adding only narrowly necessary Iced advanced behavior if standard widgets cannot satisfy the contract.

**Checkpoint**: Do not expand menus until real browser focus is proven. A highlighted logical
target alone does not pass T005. No DOM menu substitution or silent requirement relaxation.

## Phase 3: User Story 1 - Open a Usable Application Shell (Priority: P1) - MVP

**Goal**: Load a recognizable, responsive browser shell with reliable loading/error states.

**Independent Test**: Open the local URL with no account or project data, see WBS Builder,
the four top labels and empty workspace, resize it, and deliberately fail startup.

### Tests for User Story 1

- [X] T006 [P] [US1] Add dependency-free tests in `web\bootstrap.test.js` for loading-to-ready, resource/capability/initialization failure, the 15-second deadline, cancellation, repeated notifications, and late readiness after failure; use controllable timers and establish red results before T008.
- [X] T007 [P] [US1] Expand the shell smoke procedure in `specs\002-wasm-app-foundation\quickstart.md` with observable loading, first-frame readiness, resource blocking, required-renderer failure, resizing, and refresh checks from `contracts\shell.md`, without recording unexecuted checks as passed.

### Implementation for User Story 1

- [X] T008 [US1] Implement the tested boot-status controller and early error/rejection/resource listeners in `web\bootstrap.js` according to [data-model.md, Browser Host Status](data-model.md#browser-host-status), including explicit failure logging, user guidance, terminal failure, and watchdog cleanup; make T006 pass.
- [X] T009 [US1] Add the static loading/error presentation, stable host container, and bootstrap asset inclusion before generated wasm startup in `index.html`; size the actual replacement canvas and parent rather than relying on a nested mount selector.
- [ ] T010 [US1] Implement the wasm-only readiness/error bridge in `src\startup.rs`, wire panic and asynchronous startup failures into the host, and notify readiness only after verified first usable frame presentation; record the actual frame signal and browser proof in `specs\002-wasm-app-foundation\quickstart.md`, not canvas allocation or initial update.
- [X] T011 [US1] Build the neutral light shell in `src\view.rs` with WBS Builder identity, File/Edit/View/Help labels, empty-state workspace, embedded font, consistent spacing, and enabled-text contrast of at least 4.5:1; adapt to the viewport without overlapping controls or horizontal page scroll.
- [X] T012 [US1] Integrate the host, injected readiness callback, and responsive shell through `src\main.rs` and `src\app.rs`, keeping platform calls out of pure transitions and preserving all existing domain behavior.
- [ ] T013 [US1] Execute the US1 smoke procedure against `index.html` and the rendered app in every supported browser, checking resize/refresh, genuine readiness, and actionable startup failures; record actual results and remaining blockers in `specs\002-wasm-app-foundation\quickstart.md`.

**Checkpoint**: US1 is a demonstrable shell MVP. Menu labels exist, but command interaction
is delivered by US2; do not claim the entire feature complete at this checkpoint.

## Phase 4: User Story 2 - Navigate Familiar Application Menus (Priority: P1)

**Goal**: Consistent pointer/keyboard menus, disabled unfinished commands, and working About.

**Independent Test**: Exercise every menu and command with pointer and keyboard; dismiss menus,
open/close About, observe focus restoration, and verify no domain data changes.

### Tests for User Story 2

- [X] T014 [US2] Add focused reducer tests in `src\app.rs` for toggle/switch, menu/command wraparound, outside/Escape dismissal, invalid command context, disabled-command no-op, About exclusivity/closure, and focus effects; after T015 makes the state types available, verify behavioral failures before T016.

### Implementation for User Story 2

- [X] T015 [US2] Add crate-private shell value types to `src\model.rs` without changing existing domain types; implement the canonical field constraints from [data-model.md, ShellState](data-model.md#shellstate) for `ShellState.open_menu`, `ShellState.focused_target`, and `ShellState.about_open`, plus `MenuId`, `CommandId`, and `FocusTarget` per their canonical sections; derive command membership/enablement instead of mutable duplicate flags.
- [X] T016 [US2] Implement typed messages, pure transitions, command guards, and focus effects in `src\app.rs` according to [data-model.md, State Transitions](data-model.md#state-transitions); reject disabled or out-of-context execution without fabricated success, preserve domain data, and make T014 pass.
- [X] T017 [US2] Compose dropdowns in `src\view.rs` with the required command order, distinguishable disabled/open/hover states, a consuming outside-click dismiss layer, and input-blocking menu panels; route pointer activation through the shared reducer.
- [X] T018 [US2] Connect the composite focus mechanism and keyboard events in `src\view.rs` to reducer effects in `src\app.rs`, covering Tab/Shift+Tab entry/exit, Left/Right, Up/Down, Enter/Space, Escape restoration, and visible command highlighting; prevent defaults only for handled keys and preserve browser focus exit (browser proof waived by owner).
- [X] T019 [US2] Render modal About information and its close control in `src\view.rs`, show WBS Builder and foundation-stage status, block background input, confine focus while modal, and restore Help focus after button or Escape dismissal.
- [ ] T020 [US2] Run the complete pointer and keyboard contract against `src\view.rs` in each supported browser, including all disabled commands, consumed outside presses, modal focus, and browser exit; record real focus observations and the under-60-second keyboard tour in `specs\002-wasm-app-foundation\quickstart.md`.

**Checkpoint**: All menu behavior works without project creation, editing, persistence,
or other domain features. State tests and actual browser checks both pass.

## Phase 5: User Story 3 - Reproduce the Application Foundation (Priority: P2)

**Goal**: A contributor can build, serve, and validate the application using repository instructions.

**Independent Test**: Follow documented commands in a clean, isolated source checkout,
produce static files, serve them independently, and execute both existing and new checks.

### Implementation and Validation for User Story 3

- [X] T021 [P] [US3] Write prerequisite versions, exact PowerShell setup/build/test/local-serve commands, supported browsers, and baseline caveats in `README.md`; document Rust/wasm/Trunk and Node's test-only role without introducing a JavaScript package manager.
- [X] T022 [P] [US3] Verify release and locked-build settings in `Trunk.toml` and `Cargo.toml`, run `trunk build --release --locked`, and confirm `dist\index.html` and referenced wasm/loader/host assets are self-contained with no remote font or backend dependency; adjust only necessary build configuration.
- [X] T023 [US3] Complete `README.md` with actual keyboard controls, disabled-command scope, recovery guidance, and an exact static-serving command using an available documented tool; ensure independent serving of the existing `dist` does not rebuild or require an application server.
- [ ] T024 [US3] Follow `README.md` from an isolated clean checkout or, for uncommitted implementation, a precisely identified clean source snapshot that leaves the user's worktree untouched; execute setup, tests, wasm/release build, and independent static serving, then record source revision/snapshot and results in `specs\002-wasm-app-foundation\quickstart.md`; report any clean-checkout gate still pending.

**Checkpoint**: No undocumented edits or global state are required. Shut down temporary
servers and remove only specifically identified temporary validation files/directories.

## Phase 6: Polish and Cross-Cutting Acceptance

**Purpose**: Verify the exact measurable requirements, not proxies.

- [X] T025 Run the documented format, native test, wasm check, Clippy, bootstrap test, and locked release commands covering `Cargo.toml`, `src\`, and `web\bootstrap.test.js`; fix only regressions introduced by this feature and record command exits and separate baseline warnings in `specs\002-wasm-app-foundation\quickstart.md`.
- [ ] T026 Measure 10 launches in each supported browser after resources are locally available, using the verified readiness signal from `src\startup.rs`; record time origin, cache conditions, hardware, browser versions, and all 30 measurements in `specs\002-wasm-app-foundation\quickstart.md`, requiring each usable-shell time to be at most 3 seconds.
- [ ] T027 Validate every dropdown and About rendered by `src\view.rs` at all three specified viewport sizes and actual 200% browser zoom with effective viewport at least 640 by 480; measure enabled-text contrast and record absence of clipping/overlap/horizontal scrolling in `specs\002-wasm-app-foundation\quickstart.md`.
- [ ] T028 Repeat blocked-wasm, unsupported-capability/renderer, asynchronous failure, and watchdog/late-readiness checks for `index.html`, `web\bootstrap.js`, and `src\startup.rs` in isolated browser contexts; restore the environment and record actionable failure/recovery outcomes in `specs\002-wasm-app-foundation\quickstart.md`.
- [X] T029 Align final supported versions, commands, limitations, and smoke instructions in `README.md` and `specs\002-wasm-app-foundation\quickstart.md`; verify FR-001 through FR-014 and SC-001 through SC-006 against recorded evidence and explicitly leave any unavailable browser or clean-checkout check unresolved rather than claiming success.
- [X] T030 Review the final diff in `Cargo.toml`, `Cargo.lock`, `Trunk.toml`, `index.html`, `src\`, `web\`, and `README.md` for constitutional compliance and preserved user changes; remove only identified task-created temporary files, stop task-owned validation servers by session or specific PID, and keep planning artifacts' existing ignore policy unchanged.

**Execution result**: 22 tasks completed. T005, T013, T020, T026, T027, T028 were skipped
at the owner's request. T010's bridge and frame-driven callback are implemented, but actual
presentation proof was skipped. T024's isolated source snapshot builds/tests and independent
HTTP serving passed, but browser startup from that snapshot was skipped. These eight
unchecked tasks must not be interpreted as passing browser acceptance.

## Dependencies and Execution Order

### Exact Prerequisites

| Task | Depends on |
|------|------------|
| T001 | None |
| T002 | T001 |
| T003 | T002 |
| T004 | T003 |
| T005 | T004 |
| T006, T007 | T005 |
| T008 | T006 |
| T009 | T008 |
| T010 | T009 |
| T011 | T005 |
| T012 | T010, T011 |
| T013 | T007, T012 |
| T014 | T013 |
| T015 | T014 |
| T016 | T015 and observed red behavioral results from T014 |
| T017 | T016 |
| T018 | T017 |
| T019 | T018 |
| T020 | T019 |
| T021, T022 | T020 |
| T023 | T021, T022 |
| T024 | T023 |
| T025 | T024 |
| T026 | T025 |
| T027 | T026 |
| T028 | T027 |
| T029 | T028 |
| T030 | T029 |

T014 writes tests first; T015 provides types so the tests compile and fail for missing behavior.
T016 must not proceed until that red checkpoint is observed.

### Story Completion Graph

```text
Setup -> Foundational -> US1 (shell MVP) -> US2 (menus) -> US3 (reproducibility)
                                                            |
                                                            v
                                                   Cross-cutting acceptance
```

US2 depends on US1's real browser shell and proven focus bridge. US3's final reproduction
depends on the integrated shell and menus. Stories remain independently verifiable
increments after prerequisites, not artificially independent implementations of shared files.

### Parallel Opportunities

- US1: T006 in `web\bootstrap.test.js` and T007 in the validation guide can run together
  after T005. T011 shell styling can also proceed separately from boot work until T012.
- US2: Intentionally sequential because reducer, focus adapters, and modal behavior share
  files and invariants. After T019, pointer and keyboard browser observations may be
  gathered independently, then one owner records T020 results; no parallel source edits.
- US3: T021 documentation and T022 build configuration can run together after T020;
  merge results before T023 so instructions match verified configuration.
- Final acceptance is serialized to avoid concurrent editing of the shared evidence guide
  and interference between browser capability experiments and performance measurements.

## Parallel Example: User Story 1

After T005, run T006 bootstrap-test authoring and T007 smoke-procedure authoring in
different files. Keep T008 blocked on red tests; join T010 and T011 at T012.

## Parallel Example: User Story 2

After T019, inspect pointer dismissal and keyboard focus in separate isolated browser
contexts without changing source. Consolidate observations into T020 serially.
Do not split simultaneous edits to `src\view.rs` between workers.

## Parallel Example: User Story 3

After T020, write T021 prerequisite instructions while validating T022 release output.
Finish T023 only after both are complete.

## Implementation Strategy

### MVP First

1. Re-establish the baseline; resolve any owner-controlled compile blocker.
2. Complete Setup and Foundational proof, stopping on renderer/focus incompatibility.
3. Deliver US1 and validate a real usable shell plus startup error behavior.
4. Demonstrate this shell-only MVP without claiming interactive menu completion.

### Incremental Delivery

1. Add US2 as a fully testable menu increment, retaining US1 startup guarantees.
2. Add US3 documentation and reproducibility evidence.
3. Run cross-cutting acceptance; complete only when required outcomes are actually verified.

### Notes

- Prefer direct execution; parallel markers do not require agents.
- Do not overwrite unrelated user changes or silently fix the pre-existing model declaration.
- If commits are requested, keep each coherent commit within the constitution's 200-line
  guidance; do not auto-commit merely because a task completes.
- Record tests as passed only when run. Missing browsers, permissions, or unresolved source
  errors are explicit blockers, not acceptable success-shaped fallbacks.
