# Feature 015 Integration Review Summary

## Status

Implementation and T020-T027 automation evidence are complete. Feature
integration scenarios pass, but **Integration verified remains unchecked**
because the requested strict Clippy baseline reports unrelated pre-existing
lints. Manual native/browser verification is still pending.

## Changed relative links

- [Application integration coverage](../src/app/tests.rs): added
  `moved_hierarchy_round_trips_through_native_persistence` only.
- [Task evidence](../specs/015-drag-drop-workpackage/tasks.md): completed
  T020-T027 and recorded commands/outcomes.
- [Feature abstract](../specs/015-drag-drop-workpackage/abstract.md): records
  implementation, automated evidence, the Clippy baseline, and pending manual
  verification.
- [Approved feature brief](./015-drag-drop-workpackage.md): records the
  completed automation gate and remaining manual work.
- This review handoff is the only new top-level artifact.

No production source, persistence schema, dependency, contract, or serializer
was changed.

## Preserved relative links and behavior

- [Feature specification](../specs/015-drag-drop-workpackage/spec.md)
- [Implementation plan](../specs/015-drag-drop-workpackage/plan.md)
- [Drag/move contract](../specs/015-drag-drop-workpackage/contracts/drag-move.md)
- [Manual quickstart](../specs/015-drag-drop-workpackage/quickstart.md)
- Existing implementation remains in
  [WBS reparenting](../src/model/work_breakdown_structure.rs),
  [project transaction](../src/app/project.rs),
  [workspace coordination](../src/app/workspace.rs), and
  [table drag state/view](../src/ui/components/stdwidget_wbs_table.rs).
- Existing row-menu, import/New/Open, modal-isolation, and stale-action
  regressions were retained; no duplicate coverage was added.

## Scenario evidence

| Scenario | Result | Evidence/reason |
|---|---|---|
| AC-1 drag start and visible moving state | pass | Existing table-state/model tests and workspace pointer/keyboard routing select the source and retain drag presentation; visual behavior remains for manual. |
| AC-2 valid append, codes, IDs, values | pass | Domain/project/workspace tests plus the new moved-hierarchy native round trip. |
| AC-3 complete subtree | pass | The new test moves a source with a descendant, verifies contiguous rebased codes, stable IDs, and values through all formats. |
| AC-4 invalid/stale/cancel/outside | pass | Focused reparent, table stale-token/reset, failed workspace drag, cancel, focus-loss, and target validation tests pass. |
| AC-5 atomic inline edit | pass | Project transaction and workspace tests prove success commits together and invalid/failing moves preserve draft/project/history. |
| AC-6 selection, focus, feedback | pass (automated portion) | Selection restoration, moved selection, focus tasks, and cancellation are covered; native/browser visual feedback remains manual. |
| AC-7 keyboard move | pass (automated portion) | Keyboard pickup, target navigation, drop, Escape/focus-loss, and app routing pass; real focus/announcement behavior remains manual. |
| AC-8 dirty/undo/persistence | pass | Dirty state and remapped prior undo are covered; JSON/XML/YAML save encoding and Open completion preserve the exact moved document. |
| Existing menus/import/New/Open/modals/stale actions | pass | Existing focused application regressions remain passing in the full suite. |

## Checks

```text
cargo test --bin wbs-builder reparent
  pass: 5/5
cargo test --bin wbs-builder drag
  pass: 10/10
cargo test --bin wbs-builder moved_hierarchy_round_trips_through_native_persistence
  pass: 1/1
cargo test
  pass: 136 library + 305 binary + 2 integration; 0 doctests
cargo check --bin wbs-builder
  pass with four unrelated dead-code warnings
cargo check --target wasm32-unknown-unknown --bin wbs-builder
  pass with two unrelated dead-code warnings
cargo doc --no-deps --document-private-items
  pass
cargo fmt --all -- --check
  pass after formatting the new test
git diff --check
  pass
cargo clippy --bin wbs-builder --tests -- -D warnings
  baseline failure: seven needless_return, one single_element_loop, and one
  needless_update in untouched attribute-definition files
```

Cargo build, test, check, doc, and Clippy commands used
`CARGO_INCREMENTAL=0` on Windows.

## Pending manual scenarios

Verify on native and one representative browser at 1280 x 720 or larger:

- pointer grip hit area, cursor state, source/subtree treatment, and
  non-color-only valid/invalid target feedback;
- keyboard grip focus, labels/announcements, target navigation, and drop/cancel
  feedback;
- scrolling near table edges;
- menu/modal isolation during actual input;
- Save/Open UX and runtime-console errors.

Do not mark manual verification complete from automated results.
