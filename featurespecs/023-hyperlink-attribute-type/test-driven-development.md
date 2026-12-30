# Feature 023 test-driven development

## 2026-12-29 — Tree context-menu link-choice state tests

**Status:** Focused tests added and passing. No implementation changes made.

- Added tests in `src/view/org_chart/context_menu.rs` for selecting successive
  link choices, wrapping navigation in both directions, and rejecting link
  actions from an earlier menu session after close/reopen.
- The implementation was already present in the shared worktree, so a red
  pre-implementation run was not applicable; these tests exercise that existing
  behavior as regression coverage.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder chart_menu_link_choice`
  passed: 2 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder view::org_chart::context_menu::tests`
  passed: 5 tests.
- `git diff --check` passed.
- `cargo fmt --all -- --check` did not pass because an unrelated pre-existing
  change in `src/app/tests.rs` is not rustfmt-formatted. A direct rustfmt check
  of `context_menu.rs` also reports import-order changes in the pre-existing
  worktree diff; those imports were left untouched to preserve unrelated edits.
- No tests were removed or changed.

**Outstanding:** Application integration and manual interaction checks are
outside this test-only slice. Re-run formatting after the unrelated worktree
changes are resolved.

## 2026-12-30 — Native Ctrl+K request/completion routing

**Status:** Focused direct and nested app-routing regression tests pass. No
production behavior was changed.

- Added application tests for Ctrl+K clipboard request delivery through the
  view/app root into the hyperlink child, and completion delivery through the
  app root/workspace back to that child. Both direct cell editing and a
  hyperlink child nested inside the package editor are covered.
- Each test closes and reopens the editor before delivering the old result,
  verifies that the stale URL is ignored, then verifies that the active
  session's result is accepted once without mutating the project before Save.
- Added only `cfg(test)` accessors for the active child clipboard session,
  request, and URL. No tests were removed or weakened.
- The feature implementation was already present in the uncommitted worktree;
  no pre-implementation red run was available without altering existing
  changes. The widget's existing focused Ctrl+K capture test also passes.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder hyperlink_clipboard_completion`
  passed: 2 tests.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder hyperlink_`
  passed: 27 tests.
- `cargo fmt --all -- --check` and `git diff --check` passed.

**Outstanding:** The asynchronous native clipboard Task was not executed in a
headless test; its typed completion mapping was inspected but runtime Task
delivery remains unverified. Native physical-keyboard verification remains
outstanding. Browser Ctrl+K remains blocked and was not implemented.

## 2026-12-30 — Ctrl+K modifier parity

**Status:** Focused native shortcut regression coverage passes. No production
behavior was changed.

- Extended the existing native widget shortcut test with Ctrl+Shift+K and
  Ctrl+Logo+K rejection cases. This is consistent with the browser key adapter,
  which also excludes Shift and Logo modifiers.
- No browser timing behavior or feature scope was changed.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder clipboard_shortcut_is_captured_once_before_the_focused_input`
  passed: 1 test.
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder hyperlink_`
  passed: 29 tests.
- `node --test web/bootstrap.test.js` passed: 18 tests.
- `git diff --check` passed.
