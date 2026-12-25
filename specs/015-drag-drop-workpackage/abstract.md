# Feature Abstract: Drag/drop of selected workpackage

**Feature Number**: 015

**Short Name**: `drag-drop-workpackage`

**Feature Branch**: `015-drag-drop-workpackage`

**Status**: Implementation complete; automated feature checks pass, strict Clippy
baseline remains blocked, and manual verification is pending

**Spec**: [spec.md](./spec.md)

## Abstract

Move a non-root WBS package and complete subtree beneath another package using
pointer drag or keyboard pickup/drop, with atomic hierarchy, draft, undo-code,
and persistence behavior.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] Plan created
- [x] Tasks created
- [x] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

## Acceptance Criteria Summary

- Root can receive a drop but cannot move.
- Source, descendant, current-parent, and stale targets are rejected safely.
- Moved package becomes target's last child; IDs and values survive.
- Complete subtree moves atomically with an active valid inline edit.
- Pointer and keyboard interaction are both supported.

## Notes

- Structural move is not undoable.
- Prior cell edits remain undoable using remapped codes.
- No touch drag, cross-document drag, or org-chart drag.

## Evidence

| Milestone | Evidence | Outcome |
|---|---|---|
| Requirements agreed | User approved recommended defaults and AC-1 through AC-8, then explicitly approved pointer and keyboard interaction on 2026-12-25. | pass |
| Specification clarified | [spec.md](./spec.md) and numbered feature input contain no unresolved blocking product decisions. | pass |
| UX behavior | Pointer grip drag and keyboard pickup/drop are approved; valid/invalid target, cancellation, atomic edit, and focus behavior are explicit. | pass |
| Architecture | Stable package IDs, table-owned drag session, atomic domain reparent, project transaction, code-remap history, and existing persistence are defined. | pass |
| Plan created | [plan.md](./plan.md), [research.md](./research.md), [data-model.md](./data-model.md), [drag-move.md](./contracts/drag-move.md), and [quickstart.md](./quickstart.md) are complete. | pass |
| Tasks created | [tasks.md](./tasks.md) defines 27 dependency-ordered test-first tasks for one P1 drag/reparent story. | pass |
| Implementation completed | Domain/project/table/workspace implementation and focused regression coverage are present; no production source was changed during this verification pass. | pass |
| Moved persistence | `moved_hierarchy_round_trips_through_native_persistence` routes a pointer move and reopens the exact stable-ID hierarchy through JSON, XML, and YAML. | pass |
| Integration scenarios | Focused reparent/drag checks and full `cargo test` passed, with 443 unit/integration tests total. WASM check, rustdoc, final formatting, and diff checks passed. | pass |
| Clippy baseline | Strict `cargo clippy --bin wbs-builder --tests -- -D warnings` failed on nine unrelated existing lints in untouched attribute-definition files. | blocked |
| Manual verification | Native/browser grip hit area, cursor/target feedback, accessibility, scrolling, and runtime-console checks remain pending. | pending |

**Next Gate**: Clear or explicitly baseline the unrelated Clippy findings, then
complete native and representative-browser manual verification.

**Status**: Ready for manual verification; Integration verified remains unchecked
until the requested strict Clippy baseline is clear.
