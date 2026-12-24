# Data Model: File Close

## ClosePrompt

Owned by `native_file::State`:

| Value | Meaning |
|---|---|
| `SaveBeforeClose` | Save / Don't Save / Cancel |
| `ConfirmDiscard` | “close without saving?” Yes / No |

## Pending Close

| Field | Type | Rule |
|---|---|---|
| `close_pending_after_save` | bool | Set only by Save from the Close prompt; consumed only by an accepted completion |

## CloseStart outcome

| Value | Rule |
|---|---|
| `NoContent` | Complete no-op |
| `PromptSave` | Show Save / Don't Save / Cancel |
| `ClearNow` | Perform atomic empty reset |

## Content predicate

`ProjectState::has_content()` is true when:

- work packages exist, or
- attribute definitions are nonempty.

An empty `ProjectState` has neither.

## Atomic reset state

A successful Close resets:

- `ProjectState` WBS, definitions, and undo;
- native path/browser handle, format, display name, and dirty state;
- value/definitions drafts, selection, table, import status, menus, errors,
  feedback, and active file prompts.

It preserves application-level preferences such as view mode and expanded
window state. `next_request` is retained to reject stale asynchronous
completions.
