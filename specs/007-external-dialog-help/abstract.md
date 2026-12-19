# Feature Abstract: external-dialog-help

**Feature Number**: 007

**Short Name**: external-dialog-help

**Feature Branch**: `007-external-dialog-help`

**Status**: Approved behavior supports a bounded architecture proposal;
unavailable-help feedback remains unresolved; implementation not authorized

**Spec**: [spec.md](./spec.md)

## Abstract

Move dialog help outside dialogs behind a top-right `?` icon. Show the icon
only in dialogs with help content; keep help hidden until requested, accessible
by pointer and keyboard, dismissible, and separate from visible validation
errors. Place help right when it fits, otherwise left, and stack it below when
neither side fits. If no placement can show usable help without hiding visible
validation, or the viewport is too small to show usable help, do not show it.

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
  keyboard when a safe layout fits, and can be dismissed without changing other
  dialog contents (**AC-2, AC-4–AC-5**).
- Place help right if it fits, otherwise left, then in a separate stacked-below
  layout if neither side fits. If no placement can display usable, dismissible
  help without hiding visible validation—or the viewport is too small to show
  usable help—keep it closed (or close it if resizing makes the layout unsafe);
  preserve the dialog, draft, and validation (**AC-3, AC-6, SC-003**).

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
- On 2026-12-19 the user explicitly approved the stacked-below fallback when
  neither side fits, and clarified that help must not show if even that layout
  cannot fit without hiding validation. The same safe-fit rule applies if an
  open panel becomes too large after a viewport change.
- Unavailable-help feedback is still an unresolved material product/UX
  decision. Recommend that UX consider a concise, accessible explanation that
  help is unavailable at the current window size; no message is approved.
  No minimum viewport is approved or assumed.
- On 2026-12-19 the user clarified that architecture may proceed within the
  approved no-safe-fit behavior without deciding or implementing optional
  unavailable-help feedback. Neither showing nor omitting feedback is
  approved. This does not authorize implementation.
- Existing help wording and meaning are to be preserved.
- The UX proposal and SVG are design artifacts only, not screenshots or
  implementation evidence. Stage 2 now records the approved fallback and
  too-small/unsafe-fit exception and gives a strictly unapproved
  unavailable-help feedback recommendation. The UX proposal's architecture
  block predates the user's 2026-12-19 clarification and needs UX specialist
  reconciliation. Implementation remains gated on the open feedback decision
  and applicable specification and UX approvals.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User explicitly approved the scope and acceptance outcomes on 2026-12-19, including the right/left/stacked-below placement fallback and not showing help when no safe layout fits without hiding validation. Unavailable-help feedback and any minimum viewport remain unapproved. See [Approval](./spec.md#approval). | pass — except unresolved feedback decision |
| Specification consistency review | Updated [spec.md](./spec.md) to state the approved fallback, too-small/validation exception, independent AC-3/SC-003 scenario, unresolved feedback choice, and approval evidence. Reviewed the Stage 2 UX proposal and SVG for internal consistency; the feedback recommendation is not approval. | pass — UX/product gate remains |
| User UX approval | User explicitly approved the UX proposal as discussed on 2026-12-19, including the recorded right/left, dismissal, invalid-Save and scrolling clarifications. The stacked-below fallback was not part of that earlier approval and was approved separately in the subsequent scope refinement recorded in [spec.md](./spec.md#approval). | pass — discussed UX only; separate scope refinement recorded |
| UX proposal and illustration | [ux-proposal.md](./ux-proposal.md) now records right, left, then stacked-below behavior; visible validation and a usable/dismissible panel requirements; too-small and resize closure; and a strictly unapproved concise live-status recommendation. [help-proposal.svg](./help-proposal.svg) is updated to describe the approved placement order and non-overlay/no-safe-fit behavior. | pass for Stage 2 update; blocked for feedback approval |
| Illustration format | PowerShell XML parsing and SVG root/namespace check passed for the revised illustration. | pass |
| Bounded architecture clarification | On 2026-12-19 the user authorized a proposal based on the approved no-safe-fit behavior while leaving unavailable-help feedback unresolved. No approved behavior blocks that bounded proposal; presentation details and feasibility remain for subsequent design and verification. | bounded proposal may proceed; no implementation authorization |

**Next Gate**: A bounded architecture proposal may proceed using the approved
placement and no-safe-fit behavior. It must leave the feedback decision
explicitly unresolved and must not decide, implement, or treat any status
choice as approved. Before implementation, obtain an explicit product
decision on unavailable-help feedback and satisfy the applicable
specification and UX approval gates. Specification clarified and UX
presentation approved remain unchecked; no minimum viewport is approved or
assumed. Approval evidence is recorded in [spec.md](./spec.md#approval);
committed product scope evidence is 7879a42d22892b58bf331859f18b353dbdf71d1a.
