# Feature Abstract: file-close

**Feature Number**: 010

**Short Name**: file-close

**Feature Branch**: `010-file-close`

**Status**: Complete

**Spec**: [spec.md](./spec.md)

## Abstract

Close the current WBS safely, with Save, discard confirmation, and empty-project
reset. The application stays open.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] Plan created
- [x] Tasks created
- [x] Implementation completed
- [x] Integration verified
- [x] Manual verification completed

## Acceptance Criteria Summary

- File > Close protects unsaved content with Save / Don't Save / Cancel.
- Don't Save requires a separate Yes / No discard confirmation.
- Verified Save clears the project; cancellation, failure, and Blob handoff
  preserve it.
- Clean content closes immediately; an empty project is a no-op.

## Notes

- Window/application Close remains unchanged.
- Existing Save/Save As and Excel Import behavior must be preserved.
- Browser Blob download remains an unverified handoff.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User approved the complete scope and AC-1 through AC-8 on 2026-12-24. | pass |
| Discard confirmation | User approved: Don't Save opens “Are you sure…”; Yes clears, No preserves. | pass |
| Specification clarified | [spec.md](./spec.md) and [legacy-input.md](./legacy-input.md) contain no unresolved blocking requirements. | pass |
| UX behavior | Existing Save prompt/modal/focus patterns are reused; Don't Save opens a Yes/No discard confirmation; Escape and verified-save behavior are explicit. | pass |
| Architecture | Existing `native_file::State` owns prompts and pending Save; workspace owns one atomic reset and preserves stale-request identity. | pass |
| Plan created | [plan.md](./plan.md), [research.md](./research.md), [data-model.md](./data-model.md), [close-workflow.md](./contracts/close-workflow.md), and [quickstart.md](./quickstart.md) are complete with no unresolved decisions. | pass |
| Tasks created | [tasks.md](./tasks.md) provides 23 dependency-ordered tasks for the single P1 story, with tests first and explicit automated/manual verification. | pass |
| Focused Close tests | `cargo test --bin wbs-builder close_ --no-fail-fast`: 13 passed. | pass |
| Full application tests | `cargo test --bin wbs-builder`: 249 passed. | pass |
| WASM binary | `cargo check --target wasm32-unknown-unknown --bin wbs-builder`: passed. | pass |
| Documentation | `cargo doc --no-deps --document-private-items`: passed. | pass |
| Formatting and patch checks | `cargo fmt --all -- --check` and `git diff --check`: passed. | pass |
| Manual verification | User confirmed completion on 2026-12-24 after the native and browser manual scenarios were performed. | pass (manual) |

**Automated evidence**: T005-T022 are complete. Close now covers empty, clean,
dirty, discard, verified-save, stale, failure, handoff, invalid-draft, modal
guard, reset-completeness, focus, and existing file/window routing scenarios.

**Manual verification complete**: the user confirmed the native and browser
manual scenarios passed on 2026-12-24.

**Final State**: Complete.

Check milestones only with supporting evidence. Preserve feature identity.
Reopen affected milestones when scope or implementation changes invalidate
their evidence. Missing verification environments are not passes.
