# Feature 014 Human-Review Handoff

Branch: `014-add-sibling`  
Comparison base: `master`  
Human review is pending. Manual verification is pending.

## Scope basis

The tracked feature scope below is from the current branch diff against `master`. The exact command for the human to inspect it is:

`git --no-pager diff master`

The command lists the 15 tracked files below. `featurespecs/image.png` is untracked, was preserved, and is not included in that diff. This generated handoff is also a current workspace artifact rather than part of the requested comparison.

## Changed files

### Implementation

- [`.github/skills/speckit-specify/scripts/initialize-feature.ps1`](../.github/skills/speckit-specify/scripts/initialize-feature.ps1)
  - Changed: feature-number resolution now considers numbered lightweight inputs in `featurespecs` as well as numbered Spec Kit directories, and generated identities use the resolved number.
  - Preserved: existing provisional versus approved routing, template generation, branch setup, and feature-initialization outputs remain the surrounding workflow.
- [`src/app/project.rs`](../src/app/project.rs)
  - Changed: introduced typed row-insertion relationships and routed parent, first-child, sibling-before, and sibling-after operations through one atomic project insertion path.
  - Preserved: the existing project ownership, candidate-copy transaction, committed cell-edit undo, and native-document state remain in place.
- [`src/app/workspace.rs`](../src/app/workspace.rs)
  - Changed: passed keyboard modifiers into table routing, closed row menus through shared state handling, and routed typed insertion while marking successful insertion dirty.
  - Preserved: import reset behavior, editor lifecycle, modal handling, definition application, and existing persistence flows remain.
- [`src/app/workspace/definitions_editor.rs`](../src/app/workspace/definitions_editor.rs)
  - Changed: definition-editor opening now clears row-menu state through the table close operation.
  - Preserved: definition drafting, validation, modal opening, and table resizing behavior remain otherwise unchanged.
- [`src/app/workspace/table/actions.rs`](../src/app/workspace/table/actions.rs)
  - Changed: added selected-row menu opening, grid/modal guards, root detection, and typed mapping for all four row actions.
  - Preserved: pointer-driven row-menu opening, table task handling, error reporting, and existing New parent/Add child capabilities remain.
- [`src/app/workspace/table/events.rs`](../src/app/workspace/table/events.rs)
  - Changed: translated explicit row-menu actions to insertion types, routed keyboard menu opening, ignored stale insertion when selection is absent, and sent Enter to final-row submission handling.
  - Preserved: resizing, attribute editing, cell updates, and existing table-to-workspace task propagation remain.
- [`src/app/workspace/value_editor.rs`](../src/app/workspace/value_editor.rs)
  - Changed: added Enter-specific handling that atomically inserts a sibling after a valid final displayed non-root inline edit, while retaining the draft on insertion failure.
  - Preserved: ordinary save, validation, cancellation, modal editing, Tab routing, and package-editor behavior remain for other submissions.
- [`src/model/mod.rs`](../src/model/mod.rs)
  - Changed: re-exported `SiblingPosition` with the WBS insertion API.
  - Preserved: the existing model module surface and other insertion exports remain.
- [`src/model/work_breakdown_structure.rs`](../src/model/work_breakdown_structure.rs)
  - Changed: added before/after sibling insertion, sparse-gap placement, successor/subtree code remapping, default-valued package creation, root rejection, and atomic overflow handling, with focused model tests.
  - Preserved: existing New parent/first-child insertion, package identities and values, attribute defaults, tree restoration, and insertion-result mapping patterns remain.
- [`src/ui/components/stdwidget_wbs_table.rs`](../src/ui/components/stdwidget_wbs_table.rs)
  - Changed: expanded row-menu state and rendering to four actions, root-disabled sibling actions, keyboard open/navigation/activation/dismissal, active styling, and event capture, with table-level tests.
  - Preserved: table selection, column resizing, inline editing, hierarchy layout, pointer dismissal, and the existing overlay structure remain.
- [`src/ui/components/stdwidget_wbs_table/model.rs`](../src/ui/components/stdwidget_wbs_table/model.rs)
  - Changed: added sibling menu actions, exact menu order, enabled-state calculation, and cyclic navigation that skips unavailable actions, with tests.
  - Preserved: New parent and Add child actions and the existing table-row model remain.
- [`src/view/mod.rs`](../src/view/mod.rs)
  - Changed: supplied root status and active action to the row-menu overlay.
  - Preserved: shell composition, menu/event mapping, and the existing overlay placement path remain.

### Tests

- [`.github/skills/speckit-specify/scripts/initialize-feature.tests.ps1`](../.github/skills/speckit-specify/scripts/initialize-feature.tests.ps1)
  - Changed: replaced the lightweight-input collision expectation with coverage that an existing `013` lightweight feature advances a provisional feature to `014`.
  - Preserved: the initializer's other scenario coverage and temporary-repository harness remain.
- [`src/app/tests.rs`](../src/app/tests.rs)
  - Changed: added application-level coverage for final-row Enter insertion, invalid/root/non-final behavior, keyboard and context-menu routing, root action availability, stale/no-selection actions, remapped undo, dirty state, and JSON/XML/YAML round trips.
  - Preserved: existing tests and scenarios remain, with prior parent/child context-menu events updated to use the explicit action enum.

### Documentation/artifacts

- [`014-add-sibling.md`](014-add-sibling.md)
  - Changed: added the approved lightweight feature scope, acceptance criteria, completion evidence, automated-check record, Clippy baseline, and manual-verification residual.
  - Preserved: the document is limited to feature 014 and records existing integration behavior without claiming manual UI/accessibility completion.
- [`image.png`](image.png)
  - Changed: no content change was made during handoff preparation.
  - Preserved: the pre-existing untracked file remains untracked and untouched.
- [`review-summary.md`](review-summary.md)
  - Changed: created this persistent human-review handoff.
  - Preserved: it does not modify implementation, test, feature-spec, or image contents.

## Automated checks completed

All results below are recorded in [`014-add-sibling.md`](014-add-sibling.md).

- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder sibling -- --nocapture` — passed 5 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder row_menu -- --nocapture` — passed 7 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder final_ -- --nocapture` — passed 6 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder remaps_undo -- --nocapture` — passed 1 test.
- `$env:CARGO_INCREMENTAL='0'; cargo test --lib sibling_ -- --nocapture` — passed 7 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder sibling_insertion_round_trips_through_native_persistence -- --nocapture` — passed the added persistence regression.
- `$env:CARGO_INCREMENTAL='0'; cargo test` — passed 131 library, 285 binary, and 2 integration tests with no failures; doctests passed.
- `$env:CARGO_INCREMENTAL='0'; cargo check --bin wbs-builder` — passed with 4 unrelated dead-code warnings.
- `$env:CARGO_INCREMENTAL='0'; cargo check --target wasm32-unknown-unknown --bin wbs-builder` — passed with 2 unrelated dead-code warnings.
- `$env:CARGO_INCREMENTAL='0'; cargo doc --no-deps --document-private-items` — passed.
- `$env:CARGO_INCREMENTAL='0'; cargo fmt --all -- --check` — passed.
- `git diff --check`, `git diff --cached --check`, and `git diff master...HEAD --check` — passed.
- `$env:CARGO_INCREMENTAL='0'; cargo clippy --bin wbs-builder --tests -- -D warnings` — completed to the strict baseline and reported 9 pre-existing diagnostics, stopping before the final gate in unchanged `src/model/attribute_definition.rs` and `src/model/attribute_definition/text.rs`.

## Pending human work

- Manual native/browser verification is pending for right-click hit areas, menu placement and disabled styling, focus/highlight and accessibility navigation, real keyboard shortcuts, and visible Save/Open/reload behavior.
- Human review is pending; no further review stage was started.
