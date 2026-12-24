# Contract: File > New

## Events

- `New`
- `SaveBeforeNew`
- `DoNotSaveBeforeNew`
- `CancelNew`
- `ConfirmDiscardNew`
- `CancelDiscardNew`

The exact internal event grouping may reuse shared Close-protection transitions,
but the pending replacement outcome must remain typed as `New`.

## Save completion

- `Verified`: install the fresh project.
- `Cancelled` / `Failed` / `HandedOff`: preserve the old project and stop New.
- Stale request: no state change.

## Installation

Fresh project installation is atomic:

- one root package at hierarchy `1`;
- no definitions;
- no file association/name/format;
- dirty state true;
- old editors, errors, undo, selection, and table state reset;
- view mode and application display preferences retained.

## Focus

- First prompt initial focus: Save.
- Discard confirmation initial focus: Yes.
- Cancellation/failure/No: File menu.
- Successful New: Add attribute.
