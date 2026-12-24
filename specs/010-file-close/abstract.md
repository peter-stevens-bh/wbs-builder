# Feature Abstract: file-close

**Feature Number**: 010

**Short Name**: file-close

**Feature Branch**: `010-file-close`

**Status**: Ready for Implementation

**Spec**: [spec.md](./spec.md)

## Abstract

Close the current WBS safely, with Save, discard confirmation, and empty-project
reset. The application stays open.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] Plan created
- [x] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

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

**Next Gate**: Implement T001-T004 as the first independently testable Close
state-machine increment.

Check milestones only with supporting evidence. Preserve feature identity.
Reopen affected milestones when scope or implementation changes invalidate
their evidence. Missing verification environments are not passes.
