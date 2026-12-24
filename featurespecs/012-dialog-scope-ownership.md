# 012-dialog-scope-ownership

## Outcome

Refactor Iced dialog focus-scope ownership so `stdwidget_dialog.rs` contains
only shared dialog layout, focus algorithms, and action behavior. Dialog-specific
scope names move to the modules that own those dialogs.

## Acceptance criteria

- No dialog-specific scope constants remain in `stdwidget_dialog.rs`.
- About, file-workflow, definitions, package, browser Save As, and related
  dialogs own their scope identifiers.
- Shared `focus_first` and `move_focus` behavior is unchanged.
- Existing dialog focus, modal isolation, keyboard navigation, and accessibility
  behavior is preserved.
- No public product behavior or persistence behavior changes.

## Constraints

- Lightweight refactor feature.
- No Spec Kit planning artifacts.
- Use TDD/regression checks and repository-standard formatting, tests, WASM
  checks, and code review.

## Completion

Automated verification completed:

- 124 library tests, 264 binary tests, and 2 integration tests passed.
- Native and WASM checks passed.
- Rustdoc, formatting, diff checks, and Clippy baseline passed.
- Manual UI verification: not applicable to this identifier-ownership
  refactor because no rendered behavior, literal ID, event, Task, or state
  changed.

Status: Complete.
