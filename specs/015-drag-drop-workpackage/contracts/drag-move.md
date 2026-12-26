# Contract: drag/drop move

## Table events

- `MoveGripPressed(source_id)`
- `MoveTargetEntered { session, target_id }`
- `MoveTargetExited { session, target_id }`
- `KeyboardMoveGripPressed(source_id)`
- `KeyboardMoveTargetMoved { session, target_id }`
- `CommitMove { session }`
- `CancelMove { session }`
- keyboard pickup/target/drop events using the same source/target contract

## Outcomes

- `StartMove(source_id)`
- `MoveCommitted { source, target }`
- `MoveCancelled`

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
