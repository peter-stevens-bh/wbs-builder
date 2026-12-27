# 015 Drag/drop of selected workpackage

## Approved scope

Reorganize the WBS by dragging a non-root package onto another package. The
drop target becomes the new parent and the moved package is appended as its
last child. The moved package’s complete descendant subtree moves with it.

## Acceptance criteria

1. Dragging from the agreed hierarchy-cell/grip selects a movable non-root row
   and keeps it visibly identified.
2. A valid drop reparents the package, updates hierarchy codes, and preserves
   package IDs and attribute values.
3. Descendants remain attached to the moved package.
4. Root can receive a drop but cannot be moved. Self, descendant, and other
   invalid/cyclic targets cannot complete a drop.
5. The moved package becomes the target's last child.
6. Cancel, invalid drop, or move failure changes no hierarchy, values,
   selection, or active draft.
7. A valid active inline edit commits atomically with the move; an invalid
   edit blocks the move and remains visible.
8. The moved row remains selected, the document becomes dirty, Save/Open
   persistence includes the result, and the structural move is not undoable;
   earlier cell edits remain undoable with remapped hierarchy codes.
9. After a successful move, the affected parents' children are numbered
   consecutively from 1 in sibling order. Unrelated branches are unchanged.

## UX defaults

- Dedicated drag affordance in the hierarchy-code area.
- Root has no movable drag source.
- Valid/invalid target feedback is visual and non-color-only.
- Escape cancels.
- Existing row selection, menus, resizing, modal isolation, and keyboard
  behavior remain available outside active drag.
- Pointer drag and keyboard grip pickup/drop are both supported.

## Approval

- User approved pointer and keyboard move interactions on 2026-12-25.

Route: full Spec Kit because the feature adds hierarchy mutation, drag state,
cycle prevention, native/browser interaction, and undo/persistence semantics.

Approval: user approved proposed criteria and recommended defaults on
2026-12-25.

## Automated integration evidence

- T020-T027 are recorded as complete in
  [tasks.md](../specs/015-drag-drop-workpackage/tasks.md).
- A moved source subtree was routed through the application pointer-release
  path, then encoded, decoded, validated, and reopened through JSON, XML, and
  YAML with stable IDs and values preserved.
- Focused reparent and drag checks passed; full `cargo test` passed 136 library,
  305 binary, and 2 integration tests. WASM check, private-item rustdoc, final
  rustfmt check, and `git diff --check` passed.
- The requested strict Clippy baseline remains blocked by nine unrelated
  existing lints in untouched attribute-definition files.
- Manual native/browser pointer and keyboard interaction, visual feedback, and
  accessibility verification passed on 2026-12-25; see
  [the review summary](./015-review-summary.md).

Status: Complete.
