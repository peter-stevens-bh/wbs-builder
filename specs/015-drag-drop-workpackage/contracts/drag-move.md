# Contract: drag/drop move

## Table events

- `DragHandlePressed(source_id)`
- `DragTargetEntered { session, target_id }`
- `DragTargetExited { session, target_id }`
- `DropDrag { session }`
- `CancelDrag`
- keyboard pickup/target/drop events using the same source/target contract

## Outcomes

- `BeginDrag(source_id)`
- `CommitDrag { source, target }`
- `DragCancelled`

## Project operation

```text
reparent(source, target, pending_edit)
  -> Result<ReparentResult, error>
```

Rules:

- Root source rejected.
- Self, descendant, and current parent rejected.
- Root and valid package targets accepted.
- Moved subtree appended as target's last child.
- IDs and values preserved.
- Candidate failure changes no state.

## Completion

Success selects `moved_code`, marks dirty, closes committed editor, and may
focus the moved row.

Cancellation/failure restores pre-drag selection and draft focus; it changes no
WBS, values, dirty state, or history.
