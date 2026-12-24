# Feature Abstract: open-new-wbs

**Feature Number**: 011

**Short Name**: open-new-wbs

**Feature Branch**: `011-open-new-wbs`

**Status**: Implemented

**Spec**: [spec.md](./spec.md)

## Abstract

Open a new WBS

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] Plan created
- [x] Tasks created
- [x] Implementation completed
- [x] Integration verified
- [ ] Manual verification completed

## Acceptance Criteria Summary

- File > New creates one untitled hierarchy-1 root work package with no
  definitions or file association.
- Dirty content uses Save / Don't Save / Cancel and the existing discard
  confirmation.
- Only verified Save proceeds; cancellation, failure, stale completion, and
  Blob handoff preserve the current WBS.

## Notes

- The new WBS is unsaved immediately.
- Display preferences remain unchanged; old project/file state is cleared
  atomically.
- Existing Open, Close, Save, Save As, Import, and window behavior is preserved.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User approved the recommended starting state and AC-1 through AC-9 on 2026-12-24. | pass |
| Specification clarified | [spec.md](./spec.md) and the numbered feature input contain no unresolved blocking product decisions. | pass |
| UX behavior | New uses a New-specific Save/Don't Save/Cancel prompt, existing discard confirmation, and focus on Add attribute after success. | pass |
| Architecture | Reuse native-file protection with typed Close/New replacement intent; build one root through the domain constructor; atomically install and mark dirty/unassociated. | pass |
| Plan created | [plan.md](./plan.md), [research.md](./research.md), [data-model.md](./data-model.md), [new-workflow.md](./contracts/new-workflow.md), and [quickstart.md](./quickstart.md) complete with no unresolved decisions. | pass |
| Tasks created | [tasks.md](./tasks.md) defines 22 test-first tasks for the single P1 New workflow with explicit dependencies and regressions. | pass |
| Focused New coverage | 12 unique focused project/native-file/application tests passed across the `new_`, `pending_new`, `file_new`, and `confirmed_new` filters. | pass |
| Existing-command regression | `new_does_not_reroute_existing_file_import_or_window_commands` passes after creating a New project: Open reaches its save prompt/picker, Close reaches its save prompt, Save and Save As select a destination, Import enters `Reading`, and window Close selects the window-close control. | pass |
| Full binary suite | `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder`: 261 passed, 0 failed. | pass |
| WASM binary check | `$env:CARGO_INCREMENTAL='0'; cargo check --target wasm32-unknown-unknown --bin wbs-builder`: passed with 2 unrelated dead-code warnings. | pass |
| Rustdoc | `$env:CARGO_INCREMENTAL='0'; cargo doc --no-deps --document-private-items`: passed. | pass |
| Formatting and patch check | `$env:CARGO_INCREMENTAL='0'; cargo fmt --all -- --check` and `git diff --check`: passed after applying one rustfmt-required line-layout correction. | pass |

### Integration scenarios

| Scenario | Outcome | Evidence |
|----------|---------|----------|
| Open retains its route after New | pass | New-specific regression observes the existing Save-before-Open prompt and continues to an active picker request. |
| Close retains its route after New | pass | New-specific regression observes the existing Save-before-Close prompt. |
| Save retains its route after New | pass | New untitled project starts `SelectDestination`. |
| Save As retains its route after New | pass | Command maps to the existing `SelectDestination` path. |
| Import retains its route after New | pass | Workbook import advances from Idle to Reading. |
| Window behavior retains its route after New | pass | Native window Close reaches `FocusTarget::Window(Close)` through app-level menu dispatch. |
| Native/browser manual interaction | untested | No manual native or browser verification was performed; see the remaining scenarios below. |

### Automated commands

- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder 'app::project::tests::new_'`
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder 'app::workspace::native_file::tests::new_'`
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder 'app::tests::new_'`
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder pending_new`
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder nonverified_save_completion_cancels_pending_new`
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder file_new`
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder confirmed_new`
- `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder`
- `$env:CARGO_INCREMENTAL='0'; cargo check --target wasm32-unknown-unknown --bin wbs-builder`
- `$env:CARGO_INCREMENTAL='0'; cargo doc --no-deps --document-private-items`
- `$env:CARGO_INCREMENTAL='0'; cargo fmt --all -- --check`
- `git diff --check`

**Next Gate**: Manual native and browser verification. Remaining scenarios are
dialog visibility, initial focus, cyclic keyboard navigation, Escape, File-menu
focus restoration, successful Add-attribute focus, screen-reader labels,
1280 x 720 layout, picker cancellation/failure, File System Access API,
browser Blob handoff, and browser console errors. Manual verification remains
unchecked.

Check milestones only with supporting evidence. Preserve feature identity.
Reopen affected milestones when scope or implementation changes invalidate
their evidence. Missing verification environments are not passes.
