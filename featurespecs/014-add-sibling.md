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
   the inserted package.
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
