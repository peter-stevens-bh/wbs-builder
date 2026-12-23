# Feature Abstract: text-settings-dialog

**Feature Number**: 008

**Short Name**: text-settings-dialog

**Feature Branch**: `008-text-settings-dialog`

**Status**: Requirements and specification agreed; no unresolved blocking requirements

**Spec**: [spec.md](./spec.md)

## Abstract

Add a nested Text settings dialog to the Attribute Definitions editor. It opens from a selected Text row by Edit or F3, edits optional minimum length, maximum length, and default text, validates those settings, and stages the complete updated definition only on valid Save. Cancel or Escape discards child-only changes while preserving the parent draft.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [ ] UX behavior specified
- [ ] Plan created
- [ ] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

## Acceptance Criteria Summary

- Existing settings display when the Text child opens from Edit or F3.
- Valid Save stages the complete definition, closes the child, and does not persist until parent Save.
- Invalid lengths, length relationships, or default text show actionable field errors and keep the child open.
- Cancel or Escape discards all child-only changes and preserves the parent draft.
- Existing values and definitions retain current parent-Save compatibility behavior.
- Existing modal keyboard, focus, and layout conventions are preserved.

## Notes

- In scope: nested Text settings for optional minimum length, optional maximum length, and optional default text, including blur/Save validation and staged Save/cancel behavior.
- Existing behavior preserved: parent editor remains staged until parent Save; existing work-package values remain unchanged until parent Save; existing value-compatibility validation still applies on parent Save.
- Out of scope: changing Text value editing, changing non-Text settings dialogs, persistence, and undo/redo.
- Assumption: the child uses the same fixed-width settings pattern with three text fields and complete-`AttributeDefinition` input/output.
- No unresolved blocking product ambiguity remains.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User explicitly approved the complete scope on 2026-12-23 and requested repository initialization only. | pass |
| Specification clarified | [spec.md](./spec.md) records approved actors, trigger, scope, preserved behavior, states, acceptance criteria, assumption, and deferrals; [requirements checklist](./checklists/requirements.md) passes 16/16 quality checks and no blocking clarification markers remain. | pass |
| UX behavior specified | Not started. | not started |
| Architecture planned | Not started. | not started |
| Tasks created | Not started. | not started |
| Implementation completed | Not started. | not started |
| Integration verified | Not started. | not started |
| Manual verification completed | Not started. | not started |

**Next Gate**: UX behavior specification, only if the user requests continuation. This product-owner stage is complete and does not authorize downstream work.

Check milestones only with supporting evidence. Preserve feature identity.
Reopen affected milestones when scope or implementation changes invalidate
their evidence. Missing verification environments are not passes.
