# 016 Clicking any cell selects its row

## Approved scope

In Grid view, a left click on any visible WBS table cell selects that row while
preserving the clicked control's ordinary behavior. If the clicked area is
hierarchy/read-only/date, the nearest visible editable cell to the right receives
focus without changing a value. Date remains read-only.

## Acceptance criteria

1. Hierarchy/read-only/Date click selects the row and focuses the first visible
   editable cell to the right; no value changes.
2. Text, integer, number, and currency click selects the row and starts existing
   inline editing with normal caret behavior.
3. Choice click selects the row before opening; Yes/No click selects and commits
   the toggle normally.
4. A valid active draft commits before switching to another row/cell.
5. An invalid active draft remains selected, open, and focused; the attempted
   click does not change the target row/control.
6. Right-click and keyboard context-menu behavior remains unchanged.
7. Drag grip and column separator preserve existing drag/resize behavior.
8. Clicking alone never inserts a row; final-row Enter behavior remains.
9. Modal, file-operation, and active-drag guards continue to block table clicks.
10. Native and browser behavior remains equivalent.

## Route

Lightweight. No Spec Kit artifacts. Reuse existing table events, selection,
inline editor, focus helpers, and validation.

Approval: user approved proposed AC-1 through AC-10 on 2026-12-25.

## Completion evidence

Status: Complete.

- Manual verification: pass (user-reported). On 2026-12-25, the user
  confirmed manual testing passed on all platforms. Individual scenarios and
  platform names were not specified.
- Automated verification: the existing [review handoff](016-review-summary.md)
  records 312 passing tests, successful WASM check, formatting, and diff checks.
  Strict Clippy failed on 2026-12-25 with diagnostics in unrelated model files;
  the user explicitly approved this exception for feature completion on
  2026-12-25. Clippy is not recorded as passing.
- Human review: the user explicitly approved the code review on 2026-12-25.
- Completion and merge: explicitly approved by the user on 2026-12-25.
