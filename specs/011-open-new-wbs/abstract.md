# Feature Abstract: open-new-wbs

**Feature Number**: 011

**Short Name**: open-new-wbs

**Feature Branch**: `011-open-new-wbs`

**Status**: Requirements agreed

**Spec**: [spec.md](./spec.md)

## Abstract

Open a new WBS

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [ ] Plan created
- [ ] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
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

**Next Gate**: UX interaction and architecture design.

Check milestones only with supporting evidence. Preserve feature identity.
Reopen affected milestones when scope or implementation changes invalidate
their evidence. Missing verification environments are not passes.
