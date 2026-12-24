# Contract: File Close workflow

## Events

The native-file component owns:

- `Close`
- `SaveBeforeClose`
- `DoNotSaveBeforeClose`
- `CancelClose`
- `ConfirmDiscardClose`
- `CancelDiscardClose`

## Save completion

File Close does not create a new save Task. It uses the existing Save pipeline.

Only an accepted `SaveCompletion::Verified` for the active request may consume
pending Close and trigger reset.

- `Verified`: clear all project/workspace state.
- `Cancelled`: stop Close and preserve project.
- `Failed`: stop Close and preserve project; show existing save error.
- `HandedOff`: stop Close and preserve dirty project.
- Stale completion: ignore without consuming pending Close.

## Reset

The workspace reset is synchronous and complete. No view may observe old
definitions with a cleared tree or an old file association with a cleared
project.

## Keyboard and focus

- Initial Close prompt focus: Save.
- Escape on Save / Don't Save / Cancel: Cancel.
- Discard confirmation focus: Yes.
- Escape on Yes / No: No.
- Successful, failed, cancelled, or No outcome restores File-menu focus.
