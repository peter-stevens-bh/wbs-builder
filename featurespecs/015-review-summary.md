# Feature 015 Human-Review Handoff

## Status

**Feature 015 is Complete, with human review pending.**

The feature artifacts record completed implementation, automated integration
checks, and native/browser manual verification. The strict Clippy baseline
remains a documented, unrelated failure; it is not changed by this handoff.

## Diff scope

The feature was merged by commit
`2c27993439861afa9333d44e85a9e060df9596fa` (`Merge workpackage drag drop feature`).
Its first parent is the merge base at
`39815610736fc5b03ede2323efc98378c98512d3`, and its feature parent is branch
`015-drag-drop-workpackage` at `7858fa160389735b69f4cb8ce243ee7b621dda1d`.
The comparison below contains 21 changed files.

Exact local feature-diff command:

```powershell
git diff 39815610736fc5b03ede2323efc98378c98512d3 2c27993439861afa9333d44e85a9e060df9596fa
```

## Implementation

- [src/model/mod.rs](../src/model/mod.rs)
  - **Changed:** Re-exported `ReparentError` and `ReparentResult` with the
    existing model API.
  - **Preserved / unchanged behavior:** Existing attribute, insertion,
    hierarchy, and work-package exports remain available.
- [src/model/work_breakdown_structure.rs](../src/model/work_breakdown_structure.rs)
  - **Changed:** Added stable-ID reparent validation, clone-atomic complete-
    subtree movement, code remapping, result/error types, helper operations,
    and focused model tests.
  - **Preserved / unchanged behavior:** Existing attribute editing, hierarchy
    validation, insertion, package identity, values, and persistence-facing WBS
    APIs remain in place.
- [src/app/project.rs](../src/app/project.rs)
  - **Changed:** Added the project-level reparent transaction for an optional
    pending edit, WBS movement, edit-history recording, and hierarchy-code
    remapping, with focused transaction tests.
  - **Preserved / unchanged behavior:** Existing edit, save, undo, insertion,
    and project access paths remain available; structural movement does not
    create an undo entry.
- [src/app/workspace/table/actions.rs](../src/app/workspace/table/actions.rs)
  - **Changed:** Added drag start/commit/cancel coordination, atomic-draft
    handling, selection and focus restoration, drag guards, dirty marking,
    and drag-aware resize/row action checks.
  - **Preserved / unchanged behavior:** Existing row insertion, menu,
    selection, editor, and column-resize behavior remains outside an active
    drag session.
- [src/app/workspace/table/events.rs](../src/app/workspace/table/events.rs)
  - **Changed:** Added routing from table drag outcomes to workspace begin,
    commit, and cancellation handlers, and suppressed non-drag table events
    during a move.
  - **Preserved / unchanged behavior:** Existing edit, save, menu, row-
    insertion, and focus outcomes continue through the same event mapping.
- [src/app/workspace.rs](../src/app/workspace.rs)
  - **Changed:** Added `CursorLeft`, active-drag message isolation, pointer
    release drop routing, cancellation on cursor/focus loss, drag-aware file
    guards, project reset handling, and window-message suppression during a
    move.
  - **Preserved / unchanged behavior:** Native-file, import, modal, resize,
    editor, command, and focus handling remain available outside an active drag;
    the existing window and project-reset flows are retained.
- [src/app.rs](../src/app.rs)
  - **Changed:** Separated left-button release from cursor-leave handling so
    release can complete a drop while cursor leave cancels the active move.
  - **Preserved / unchanged behavior:** Other application event routing,
    including pointer movement and window handling, remains unchanged.
- [src/ui/components/stdwidget_wbs_table.rs](../src/ui/components/stdwidget_wbs_table.rs)
  - **Changed:** Added table-owned drag state and session tokens; typed pointer
    and keyboard events/outcomes; grip pickup, target hover, release, keyboard
    navigation/drop/cancel; custom focusable grip behavior; project reset;
    source/target presentation; and drag lifecycle tests.
  - **Preserved / unchanged behavior:** Existing table editing, row menus,
    column resizing, selection, rendering, and keyboard shortcuts remain for
    normal non-drag interaction.
- [src/ui/components/stdwidget_wbs_table/model.rs](../src/ui/components/stdwidget_wbs_table/model.rs)
  - **Changed:** Added per-row movable and drag presentation state, explicit
    source/valid/invalid target feedback, keyboard target navigation, drag-
    aware model construction, and focused model tests.
  - **Preserved / unchanged behavior:** Existing row order, hierarchy depth
    and indentation, columns, editor derivation, and ordinary table-model
    construction remain available.
- [src/view/mod.rs](../src/view/mod.rs)
  - **Changed:** Passed active drag presentation into the table model, added
    pointer/keyboard status hints, and disabled edit/resize affordances while
    dragging.
  - **Preserved / unchanged behavior:** Existing shell layout, Grid/Tree
    selection, editor presentation, and normal view hints remain outside an
    active move.

## Tests

- [src/app/tests.rs](../src/app/tests.rs)
  - **Changed:** Added a workspace drag helper plus application coverage for
    atomic pending-edit commit, failed and invalid moves, start guards and
    command suppression, cursor/focus/Escape cancellation, keyboard routing,
    and JSON/XML/YAML moved-hierarchy reopen persistence.
  - **Preserved / unchanged behavior:** The existing application regression
    suite remains present, including prior row-menu, insertion, import,
    New/Open, modal-isolation, stale-action, and persistence coverage.

## Documentation and artifacts

- [featurespecs/015-drag-drop-workpackage.md](./015-drag-drop-workpackage.md)
  - **Changed:** Added the approved numbered feature brief, acceptance
    criteria, UX defaults, automated evidence, manual verification record,
    and Complete status.
  - **Preserved / unchanged behavior:** This is a new artifact in the feature
    diff and does not alter executable behavior or existing requirements.
- [featurespecs/015-review-summary.md](./015-review-summary.md)
  - **Changed:** Refreshed the handoff to enumerate the complete merge diff,
    separate implementation/tests/artifacts, record all checks, and mark
    feature completion with human review pending.
  - **Preserved / unchanged behavior:** The handoff remains documentation only;
    the feature implementation and automated evidence are not changed here.
- [specs/015-drag-drop-workpackage/abstract.md](../specs/015-drag-drop-workpackage/abstract.md)
  - **Changed:** Added the feature identity, Complete status, acceptance
    summary, progress, architectural notes, and final automated/manual
    evidence.
  - **Preserved / unchanged behavior:** This is a new artifact in the feature
    diff and does not change runtime behavior.
- [specs/015-drag-drop-workpackage/spec.md](../specs/015-drag-drop-workpackage/spec.md)
  - **Changed:** Added the feature outcome, scope, approved pointer/keyboard
    interaction requirements, acceptance criteria, edge cases, and measurable
    scenarios.
  - **Preserved / unchanged behavior:** Existing application behavior and other
    feature specifications are not modified by this new document.
- [specs/015-drag-drop-workpackage/plan.md](../specs/015-drag-drop-workpackage/plan.md)
  - **Changed:** Added the implementation plan, technical context,
    architecture, phases, and verification approach.
  - **Preserved / unchanged behavior:** The plan documents the existing
    in-memory/persistence architecture and introduces no runtime change by
    itself.
- [specs/015-drag-drop-workpackage/research.md](../specs/015-drag-drop-workpackage/research.md)
  - **Changed:** Recorded decisions for stable identity, atomic subtree
    mutation, parent behavior, sparse old-parent codes, undo, and Iced hit
    testing.
  - **Preserved / unchanged behavior:** The research is new documentation and
    leaves executable behavior unchanged.
- [specs/015-drag-drop-workpackage/data-model.md](../specs/015-drag-drop-workpackage/data-model.md)
  - **Changed:** Documented `DragState`, `ReparentResult`, `ReparentError`, and
    the project transaction sequence.
  - **Preserved / unchanged behavior:** Existing persistence and model data are
    not replaced; this file only records the feature data contract.
- [specs/015-drag-drop-workpackage/contracts/drag-move.md](../specs/015-drag-drop-workpackage/contracts/drag-move.md)
  - **Changed:** Added table event/outcome and project-operation contracts,
    including success, cancellation, and failure state expectations.
  - **Preserved / unchanged behavior:** This is a new contract artifact and does
    not modify the existing event or project APIs by itself.
- [specs/015-drag-drop-workpackage/quickstart.md](../specs/015-drag-drop-workpackage/quickstart.md)
  - **Changed:** Added automated commands, required integration scenarios, and
    native/browser manual verification guidance.
  - **Preserved / unchanged behavior:** Existing test entry points and native
    persistence formats remain unchanged; the file only documents validation.
- [specs/015-drag-drop-workpackage/tasks.md](../specs/015-drag-drop-workpackage/tasks.md)
  - **Changed:** Added 27 dependency-ordered tasks, all marked complete, plus
    integration evidence, command outcomes, and dependency/MVP records.
  - **Preserved / unchanged behavior:** The task file is new; feature source
    behavior is represented by code, not changed by the task list.

## Automated checks completed

Cargo build, test, check, documentation, and Clippy commands used
`CARGO_INCREMENTAL=0` on Windows. Exact commands and recorded outcomes are:

```text
cargo test --bin wbs-builder reparent
  5/5 passed

cargo test --bin wbs-builder drag
  10/10 passed

cargo test --bin wbs-builder moved_hierarchy_round_trips_through_native_persistence
  1/1 passed

cargo test
  136 library + 305 binary + 2 integration passed; 0 doctests

cargo check --bin wbs-builder
  passed with four unrelated dead-code warnings

cargo check --target wasm32-unknown-unknown --bin wbs-builder
  passed with two unrelated dead-code warnings

cargo doc --no-deps --document-private-items
  passed

cargo fmt --all -- --check
  passed after formatting the new test

git diff --check
  passed

cargo clippy --bin wbs-builder --tests -- -D warnings
  baseline failure: seven needless_return, one single_element_loop, and one
  needless_update in untouched attribute-definition files
```

Manual native/browser pointer and keyboard verification is recorded as complete
on 2026-12-25 in the feature artifacts.

**Human review is pending.**