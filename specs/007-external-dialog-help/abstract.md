# Feature Abstract: external-dialog-help

**Feature Number**: 007

**Short Name**: external-dialog-help

**Feature Branch**: `007-external-dialog-help`

**Status**: Requirements agreed; UX presentation details deferred

**Spec**: [spec.md](./spec.md)

## Abstract

Move dialog help outside dialogs behind a top-right `?` icon. Show the icon
only in dialogs with help content; keep help hidden until requested, accessible
by pointer and keyboard, dismissible, and separate from visible validation
errors.

## Progress

- [x] Requirements agreed
- [ ] Specification clarified
- [ ] Plan created
- [ ] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

## Acceptance Criteria Summary

- Dialogs with help content show no visible inline help and instead have a
  top-right `?` icon; dialogs without help content have no icon (**AC-1**).
- Help starts hidden, appears outside the dialog on request by pointer or
  keyboard, and can be dismissed without changing other dialog contents
  (**AC-2–AC-4**).
- Visible validation errors remain visible when help is requested or dismissed
  (**AC-5**).

## Notes

- The exact external presentation, dismissal interactions, keyboard/focus
  behavior, and viewport adaptation are left for UX specification. They are
  not product decisions in this approval.
- Existing help wording and meaning are to be preserved.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User explicitly approved the scope and acceptance outcomes on 2026-12-19, including deferring the exact external presentation to UX. See [Approval](./spec.md#approval). | pass |
| Specification quality review | Manually reviewed against the repository's 16-item specification-quality checklist convention (example: `specs/006-initial-empty-attributes-draft/checklists/requirements.md`); criteria and explicit UX deferrals are recorded in [spec.md](./spec.md). No executable specification-check command was found. | pass |

**Next Gate**: UX specification to resolve the presentation and interaction questions listed in [spec.md](./spec.md#open-ux-questions). No implementation or design approval is recorded here.
