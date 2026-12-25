# 014 Add sibling

## Approved scope

Add **sibling before** and **sibling after** to a non-root work package's row
menu. A sibling shares the target's parent and is placed immediately before
the target or after its complete subtree. Existing descendants remain attached.

## Acceptance criteria

1. Right-clicking a non-root row selects it and shows sibling-before,
   sibling-after, New parent, and Add child.
2. Sibling before/after inserts one package, applies attribute defaults,
   preserves values/order/relationships, remaps hierarchy codes, and selects
   the inserted package. Focus moves to the first displayed attribute cell of
   the inserted package without opening edit mode or changing its default
   value. If no displayed attributes exist, the inserted row remains selected.

Approval: focus-only refinement approved by user on 2026-12-25.
3. Root sibling actions are unavailable; no second root can be created.
4. Enter on a valid inline edit in the final displayed non-root row saves the
   edit and inserts an after-sibling. Invalid drafts remain open and block
   insertion; root/non-final rows retain save-only Enter behavior.
5. A valid inline draft is committed atomically with insertion. Failure changes
   neither the draft nor hierarchy and reports an actionable error.
6. Shift+F10/Context Menu opens the row menu for an already-selected row;
   Up/Down navigates, Enter activates, Escape closes without mutation.
7. Structural insertion is not undoable. A committed cell edit remains
   undoable using remapped hierarchy codes, while the inserted sibling remains.
8. Successful insertion marks the WBS dirty and existing persistence behavior
   includes it.

## Route

Lightweight. Reuses existing `WorkBreakdownStructure` insertion, workspace
transaction, row menu, focus, validation, and persistence patterns. No Spec Kit
artifacts are required.

Approval: user approved proposed AC-1 through AC-8 on 2026-12-24.

## Completion

Automated evidence completed on 2026-12-24:

| Scenario | Status | Observable evidence |
| --- | --- | --- |
| AC-1/AC-6 existing row menu and keyboard routing | pass | The menu retains Add sibling before, Add sibling after, New parent, and Add child in that order; Shift+F10/Context Menu opens the selected row menu, arrows navigate, Enter activates, and Escape closes without mutation. |
| AC-2/AC-3 before/after placement and root exclusion | pass | Domain and application routing place a sibling before the target or after its complete subtree, preserve existing identities/values/defaults/relationships, remap colliding codes, select the inserted row, reject a root sibling, and leave disabled root actions non-mutating. |
| Sibling focus after insertion | pass | A successful sibling insertion focuses the first displayed attribute cell of the inserted row without opening edit mode or changing its value. When no displayed attribute exists, the inserted row remains selected. |
| AC-4/AC-5 final-row Enter and atomic failure | pass | A valid final non-root inline draft saves and inserts an after-sibling in one transaction; invalid, root, and non-final behavior remains draft-preserving or save-only. Overflow failure preserves both hierarchy and draft and reports an actionable error. |
| AC-7 remapped undo | pass | Structural insertion alone is not undoable. A pending committed cell edit remains undoable after hierarchy remapping while the inserted sibling remains. |
| AC-8 dirty state and persistence | pass | Sibling routing marks the native document dirty; a new focused regression round-trips the inserted sibling through JSON, XML, and YAML snapshots. |
| Imports, modal isolation, stale actions, and existing menu behavior | pass | Existing full-suite coverage confirms import resets the row menu/selection, modal background events remain blocked, stale actions are no-ops, and the New parent/Add child actions remain available. |

Focused and full checks:

- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder sibling -- --nocapture`:
  passed 5 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder row_menu -- --nocapture`:
  passed 7 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder final_ -- --nocapture`:
  passed 6 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder remaps_undo -- --nocapture`:
  passed 1 test.
- `$env:CARGO_INCREMENTAL='0'; cargo test --lib sibling_ -- --nocapture`:
  passed 7 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder sibling_insertion_round_trips_through_native_persistence -- --nocapture`:
  passed the added persistence regression.
- `$env:CARGO_INCREMENTAL='0'; cargo test`: passed 131 library, 285 binary,
  and 2 integration tests, with no failures; doctests passed.
- `$env:CARGO_INCREMENTAL='0'; cargo check --bin wbs-builder`: passed with 4
  unrelated dead-code warnings.
- `$env:CARGO_INCREMENTAL='0'; cargo check --target wasm32-unknown-unknown --bin wbs-builder`:
  passed with 2 unrelated dead-code warnings.
- `$env:CARGO_INCREMENTAL='0'; cargo doc --no-deps --document-private-items`:
  passed.
- `$env:CARGO_INCREMENTAL='0'; cargo fmt --all -- --check`: passed.
- `git diff --check`, `git diff --cached --check`, and
  `git diff master...HEAD --check`: passed.

Strict Clippy baseline:

- `$env:CARGO_INCREMENTAL='0'; cargo clippy --bin wbs-builder --tests -- -D warnings`
  reports 9 pre-existing diagnostics and stops before the final gate:
  `needless_return` in `src/model/attribute_definition.rs`, plus
  `single_element_loop` and `needless_update` in
  `src/model/attribute_definition/text.rs`. None of these files is changed by
  feature 014. No behavior fix was made.

## Manual residual

Manual native/browser verification is still required for right-click hit areas,
actual menu placement and disabled styling, focus/highlight and accessibility
navigation, real keyboard shortcuts, and visible Save/Open/reload behavior.
Manual UI and accessibility completion is intentionally not claimed here.

Integration scenario evidence is complete, but the strict Clippy baseline remains
red and manual verification is pending.
