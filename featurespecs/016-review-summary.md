# Feature 016 Human-Review Handoff

## Status

Feature 016 implementation includes the merged feature 017 row-click coordination refactor.
**Human review is pending. Strict Clippy failed.**

On 2026-12-25, the user reported that manual testing passed on all platforms.
The user did not specify individual scenarios or platform names; this report
was not independently witnessed.

The handoff is based on the current `016-click-row-selects` branch diff against `master`.
The completion evidence update is documentation-only.

## Diff scope

The implementation handoff comparison spanned from `master` at
`5867b01ce19a5ab56135811e0128e4f437a284ef` to branch HEAD at
`2420ef9e96e943e1f98358a824f21aad784a9969` and contained nine tracked files.
No PR was used for this handoff. Inspect the branch diff with:

```powershell
git --no-pager diff master...HEAD
```

To inspect all branch changes against master, use:

```powershell
git --no-pager diff master
```

## Implementation

- [src/app/workspace/table/events.rs](../src/app/workspace/table/events.rs)
  - **Changed:** Added an active workbook-import guard for table events and routed typed `SelectRow` outcomes through workspace coordination. The coordinator carries the clicked attribute identifier, validates and commits an active draft before changing row or cell context, keeps an invalid draft selected and focused, and resolves focus-only targets from the clicked column to the first visible non-Date attribute to the right. Focus-only hierarchy, read-only, and Date clicks focus a table cell scope without opening an inline edit.
  - **Preserved:** Existing insertion, menu, resize, direct edit, save, toggle, choice-commit, drag, and modal routing remain available through their prior outcomes.
- [src/ui/components/stdwidget_choice.rs](../src/ui/components/stdwidget_choice.rs)
  - **Changed:** Added an `Opened` choice event and a `view_with_open` construction path that emits it through the pick-list open callback.
  - **Preserved:** Existing choice values, empty/default option behavior, selected-option mapping, placeholder text, width, and padding remain in the shared choice control.
- [src/ui/components/stdwidget_choice_settings.rs](../src/ui/components/stdwidget_choice_settings.rs)
  - **Changed:** Added a no-op mapping for the shared choice `Opened` event when the settings editor renders its default-value selector.
  - **Preserved:** Choice-list drafting, default selection, validation, blur handling, save, cancel, and field presentation remain unchanged.
- [src/ui/components/stdwidget_value_editor.rs](../src/ui/components/stdwidget_value_editor.rs)
  - **Changed:** Added a `ChoiceOpened` no-op event and mapped shared choice-open notifications in package attribute editors without treating an open as a value change.
  - **Preserved:** Existing package-input updates, selected-value commits, validation, focus observation, and inline editor state remain in place.
- [src/ui/components/stdwidget_wbs_table.rs](../src/ui/components/stdwidget_wbs_table.rs)
  - **Changed:** Added typed selection events and outcomes carrying package, clicked-column context, and focus intent. Hierarchy and Date/read-only presses use that path; hierarchy starts at the first editable attribute, while a Date click searches after the Date column. Choice open emits through the same path before option selection, and choice/Yes-No presses request selection without requesting a focus-only edit.
  - **Preserved:** Existing text/number/currency click editing, selected-value commits, Yes/No toggle behavior, row menus, drag grips, resize separators, rendering, and final-row Enter routing remain present. Focus-only selection does not open an inline editor.

## Tests

- [src/app/tests.rs](../src/app/tests.rs)
  - **Changed:** Added coverage for hierarchy/read-only focus selection, control click without another editor, choice-open coordination, invalid-draft blocking across rows and between cells on the same row, no-visible-attribute selection, and the active-import guard.
  - **Preserved:** The existing application regression suite and its table, editing, row-menu, insertion, guard, and persistence scenarios remain present.

## Documentation and artifacts

- [featurespecs/016-click-row-selects.md](./016-click-row-selects.md)
  - **Changed:** Added the approved feature 016 brief with scope, ten acceptance criteria, reuse route, and approval record.
  - **Preserved:** The artifact records existing table, selection, editor, focus, validation, menu, drag, and guard behavior without changing runtime code.
- [featurespecs/017-row-click-coordination.md](./017-row-click-coordination.md)
  - **Changed:** Added the merged refactor brief documenting clicked-column context, atomic draft coordination for same-row and cross-row clicks, choice-open routing, active-import guarding, and completion checks.
  - **Preserved:** The brief explicitly retains text/number/currency editing, toggles, committed choices, menus, drag, resize, modal behavior, final-row Enter, and invalid-draft focus behavior as surrounding scope.
- [featurespecs/016-review-summary.md](./016-review-summary.md)
  - **Changed:** Updated this human-review handoff for the completed feature 016 branch plus merged refactor 017, grouped all changed files with relative links, and recorded the current diff and checks.
  - **Preserved:** This file remains documentation only and does not alter implementation or test behavior.

## Automated checks completed

- `cargo test --bin wbs-builder` — 312 tests passed, 0 failed.
- `cargo check --target wasm32-unknown-unknown --bin wbs-builder` — passed for WASM.
- `cargo fmt --all -- --check` — passed.
- `git diff master...HEAD --check` — passed.

## Additional readiness check

- `CARGO_INCREMENTAL=0 cargo clippy --bin wbs-builder --tests -- -D warnings`
  — failed on 2026-12-25: seven `needless_return` diagnostics in
  `src/model/attribute_definition.rs` and `single_element_loop` and
  `needless_update` diagnostics in `src/model/attribute_definition/text.rs`.
  These files are outside the feature diff.

## Pending human work

- **Human review is pending.**
- Strict Clippy must pass, or its failure must be explicitly resolved through
  the applicable workflow before completion.
