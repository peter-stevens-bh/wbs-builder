# Feature Abstract: external-dialog-help

**Feature Number**: 007

**Short Name**: external-dialog-help

**Feature Branch**: `007-external-dialog-help`

**Status**: Requirements and discussed UX approved; viewport fallback unresolved; architecture blocked

**Spec**: [spec.md](./spec.md)

## Abstract

Move dialog help outside dialogs behind a top-right `?` icon. Show the icon
only in dialogs with help content; keep help hidden until requested, accessible
by pointer and keyboard, dismissible, and separate from visible validation
errors.

## Progress

- [x] Requirements agreed
- [ ] Specification clarified
- [ ] UX presentation approved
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

- On 2026-12-19 the user clarified: place help on the right when it fits,
  otherwise left; close on any key or outside click except scrolling and
  navigation keys; close on invalid Save; make long help scrollable with
  focus in the help region and a Close button. Preserve dialog validation and
  initial focus.
- On 2026-12-19 the user explicitly approved the UX proposal as discussed,
  including the clarifications above. Detailed key/repeat handling, focus
  restoration and pointer behavior elaborate that direction and remain
  unverified.
- The newly recommended stacked small-viewport fallback is not approved.
  At sizes where no safe arrangement fits, the proposed enlargement message
  does not satisfy AC-2/FR-003; a minimum viewport or other product resolution
  remains necessary.
- Existing help wording and meaning are to be preserved.
- The UX proposal and SVG are design artifacts only, not screenshots or
  implementation evidence. Overall UX remains incomplete pending a fallback
  decision; architecture, planning and implementation remain blocked.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User explicitly approved the scope and acceptance outcomes on 2026-12-19, including deferring the exact external presentation to UX. See [Approval](./spec.md#approval). | pass |
| Specification quality review | Manually reviewed against the repository's 16-item specification-quality checklist convention (example: `specs/006-initial-empty-attributes-draft/checklists/requirements.md`); criteria and explicit UX deferrals are recorded in [spec.md](./spec.md). No executable specification-check command was found. | pass |
| User UX approval | User explicitly approved the UX proposal as discussed on 2026-12-19, including the recorded right/left, dismissal, invalid-Save and scrolling clarifications; the newly proposed fallback was not included. | pass — discussed UX only |
| UX proposal and illustration | [ux-proposal.md](./ux-proposal.md) specifies keyboard scrolling, opening-key handling, dismissal and focus, single-click parent interaction, validation, fallback and accessibility limitations. [help-proposal.svg](./help-proposal.svg) illustrates a separate help boundary, scroll region, Close button and visible validation error. | blocked — viewport fallback and supported minimum require resolution |
| Illustration format | PowerShell XML parsing and SVG root/namespace check passed for the revised illustration. | pass |

**Next Gate**: User decides the newly proposed fallback and minimum viewport
or another solution to the AC-2 conflict; see [ux-proposal.md](./ux-proposal.md).
Keep the Specification clarified and complete UX milestones unchecked until
their blockers are resolved. Do not begin architecture or implementation
before the UX gate. Original product requirements remain approved as recorded
in [spec.md](./spec.md#approval).
