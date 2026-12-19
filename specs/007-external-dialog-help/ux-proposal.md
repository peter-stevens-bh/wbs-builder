# UX Proposal: external-dialog-help

**Status:** Proposal only — awaiting explicit user approval

**Feature:** [007 external-dialog-help](./spec.md)

**Illustration:** [help-proposal.svg](./help-proposal.svg)

## UX Outcome

For dialogs that already have help text, remove that visible inline text and
show a keyboard- and pointer-operable `?` button in the dialog's top-right.
Activating it reveals the unchanged dialog-specific help in a separate,
visually bounded surface outside the dialog. The dialog's controls, visible
validation, and draft remain intact. Dialogs without help content gain no
button.

## Entry and Exit

- **Entry:** The user opens a dialog with existing help content. Help starts
  hidden. The dialog retains its established initial focus (first visible,
  enabled editable control; otherwise first available action).
- **Open help:** Activate the named `?` button by pointer, Enter, or Space.
  Show the help beside the dialog without resizing or replacing its contents.
  The proposed behavior leaves focus on the help button after activation and
  does not alter an edited field's value.
- **Dismiss help:** Activate the help button again, press Escape, activate an
  explicit **Close help** control if one is approved, or click outside the help
  surface. Recommendation: omit the extra control; Escape or the help-button
  toggle provides keyboard dismissal. Escape dismisses help first; a subsequent
  Escape follows the dialog's existing cancel/close behavior. Dismissing help
  leaves the dialog and its draft open.
- **Success/cancel:** Save and Cancel retain their established behavior and
  action order. Save or Cancel also closes the transient help surface. The
  feature does not add confirmation, staged-save, or persistence behavior.
- **Failure:** A failed Save leaves the dialog open, keeps the draft, and
  displays its existing validation feedback. Help may stay open or close on
  Save failure; this is a decision requiring approval (see questions below).

## Focus Order

1. On dialog open, preserve that dialog's existing initial-focus behavior;
   never focus the help button automatically.
2. The `?` button participates in ordinary dialog navigation after existing
   editable controls and before Save/Cancel. Although visually in the header,
   this avoids making Tab from the initially focused field move backward to
   the header.
3. Enter and Space activate/toggle the focused help button. When help is open,
   Tab or Shift+Tab closes the help surface and continues the dialog's normal
   forward or backward focus sequence; focus is not trapped in the help
   surface. This tentative behavior does not yet provide a way to
   keyboard-scroll longer help; see the unresolved accessibility issue below.
4. Escape closes help before it can cancel/close the parent dialog. Focus
   remains on the help button when it remains available.
5. The dialog remains modal and contains focus. No help interaction moves
   focus to the background application.

The sequence in item 2 is a proposed default, not approved behavior.

## States

### Initial

- Existing dialog contents and focus behavior are unchanged except that
  applicable inline help is absent and the top-right `?` button is visible.
- Help is hidden. No button is shown if the dialog has no help content.

### Editing / Help open

- The dialog remains visible, usable, and unchanged. Help appears as a separate
  surface outside the dialog outline, preferably aligned to the top-right
  button and placed to the right of the dialog.
- Visible validation errors retain their existing red border and actionable
  text directly below the invalid control. The help surface must not cover an
  error or replace its wording.
- Existing help text is copied verbatim; this proposal does not supply or
  rewrite help copy.
- The help surface is informational, not another modal. The application
  remains blocked by the parent dialog as before.

### Invalid

- Blur validation and whole-draft Save validation remain unchanged.
- If an error is visible when help opens, keep its field border and error text
  simultaneously visible. Place help on the opposite side or below the
  dialog if needed to avoid covering it.
- Correcting the field follows existing validation/revalidation behavior.
- On invalid Save, retain the draft and preserve the existing first-invalid
  focus behavior. Whether help remains open after this outcome is unresolved.

### Saving

- Save remains left of Cancel. Help does not commit, stage, or modify values.
- A valid Save follows the existing success path; the transient help surface
  closes with the dialog.
- A failed Save follows the existing invalid path and preserves the draft.

### Cancelling

- Cancel, and any existing Escape-to-cancel behavior after help is dismissed,
  retain their established semantics.
- Closing help alone never cancels the parent dialog or discards edits.
- Child dialogs, if present, continue to take precedence and preserve their
  existing modality and close behavior.

## Control Behavior

| Control | Pointer | Keyboard | Validation | Feedback |
| --- | --- | --- | --- | --- |
| `?` help button | Click toggles help | Named button; Enter/Space toggles; Escape closes help; Tab releases help and continues | None | Help becomes visible/hidden; dialog values and errors remain unchanged |
| External help surface | Read existing dialog-specific text; click outside dismisses | No focus trap; Tab/Shift+Tab releases the surface; Escape dismisses | None | Surface closes without changing dialog state |
| Existing dialog controls | Existing pointer behavior | Existing navigation and choice behavior | Existing blur and Save validation | Existing field/dialog feedback remains visible |
| Save / Cancel | Existing actions | Existing action order and activation behavior | Existing Save validation; Cancel does not validate | Existing success, failure, and cancel feedback |

### Choice lists

No choice-list behavior changes. An open list retains the established Up/Down
navigation and Enter confirmation. Tab releases an open choice list as it does
today. The proposed help surface is closed when focus leaves the help button,
so it cannot consume choice-list navigation keys.

## Dialog Layout

- Reuse the established fixed-width, content-sized dialog, centralized spacing,
  panel colors, and pinned action area. Do not allocate dialog content space
  for help or change the positions of existing controls.
- The diagram is illustrative, not to scale. It shows a representative
  **Attributes** dialog: Attribute name, Type, a visible validation error,
  Save, and Cancel. Sample helper wording is explicitly illustrative.
- Recommended presentation: a separate dark panel, clearly outside the dialog
  border, aligned near the `?` button. Keep a visible gap and independent
  border/background so it cannot be mistaken for dialog content.
- Recommended placement: right of the dialog when there is room; otherwise
  flip to the left, then place below the dialog. Keep the parent dialog and
  its actions in place. Clamp the help panel to the viewport and make long
  help content independently scrollable. Never overlap visible errors or
  action buttons; if no safe placement exists, the fallback needs product
  approval.
- On narrow or short viewports, the help panel must remain within the viewport
  and independently scroll; dialog content remains scrollable and its actions
  remain reachable/pinned under existing rules. Avoid horizontal page
  overflow.
- Native and browser targets should have equivalent observable placement,
  dismissal, validation visibility, and focus order. Exact minimum viewport
  assumptions and fallback placement require approval and target verification.

## Presentation Recommendation and Alternatives

**Recommend the anchored, non-modal companion panel shown in the SVG.** It
keeps the dialog's contents, error feedback, and actions visible while making
the help's separate boundary explicit. Anchoring associates the text with its
requesting dialog; an independent scroll area can accommodate longer existing
help without changing dialog height.

- **Separate modal help dialog:** clearer dedicated reading/focus context for
  long content, but adds another modal layer, moves focus, and risks obscuring
  the parent dialog and its error. Not recommended for this request.
- **Tooltip:** less visual weight for very short hints, but less suitable for
  potentially longer existing help, more vulnerable to clipping, and less
  dependable for persistent reading. Not recommended unless all existing help
  is confirmed to be brief.
- **Unanchored help window:** maximizes placement flexibility but weakens the
  visual association with the dialog and may be mistaken for another app
  window. Not recommended.

## Accessibility

- Give the button an accessible name such as **Help for Attributes**; do not
  expose only the `?` glyph as its name. Keep a visible focus indicator.
- Keep keyboard focus within the parent modal. Provide keyboard dismissal and
  pointer/keyboard parity; do not require pointer use to read or dismiss help.
- Associate the help text with its requesting button or expose it through an
  appropriate named informational region, and announce the open/closed state
  where supported. These semantics are recommendations, not verified Iced
  capabilities.
- Keep validation error text visible and associated with its field through
  existing behavior; red color is supplemental, not the only error cue.
- Screen-reader reading order, announcement behavior, semantic association,
  and focus restoration are unverified on supported native/browser targets.
  Keyboard behavior alone is not evidence of screen-reader support.
- **Unresolved keyboard access:** Keeping focus on the button while Tab closes
  help gives no specified keyboard method to scroll a long help surface or
  navigate its text. The interaction must be revised and validated before
  it can satisfy the approved keyboard-access requirement. Alternatives
  include moving focus into a keyboard-scrollable help region and returning
  it on dismissal, or retaining focus on the button with an explicit,
  discoverable help-scroll interaction. Their feasibility and screen-reader
  behavior in Iced are unverified.

## Manual Verification

- **Native:** Open dialogs with and without help. Verify hidden initial help,
  button presence only where help exists, side-by-side separation, no changed
  dialog content, unchanged errors, dismissal methods, and unchanged Save and
  Cancel outcomes.
- **Browser:** Repeat at wide, narrow, and short viewport sizes; verify the
  help surface stays inside the viewport, scrolls independently, does not cover
  errors/actions, and does not send input to background UI.
- **Keyboard-only:** Verify initial focus; Tab/Shift+Tab order; Enter/Space
  toggle; Escape dismisses help before parent cancellation; Tab releases help;
  and choice-list keys continue to work.
- **Pointer:** Verify button activation, help content readability, outside
  dismissal, and that interacting with the dialog while help is open does not
  alter unrelated contents.
- **Screen reader:** Verify dialog and button names, help text discovery and
  open/closed announcement, field-error association, modal containment, and
  unchanged Save/Cancel feedback on each supported target. Do not claim support
  until tested.

## Out of Scope

- Changing help wording/meaning; adding help where none exists; changing any
  dialog's non-help contents or validation behavior.
- Reworking save, cancel, child-dialog, choice-list, or modal semantics.
- Implementation, Iced architecture, or claims about platform capabilities.

## Approval Questions

These are material design choices. The defaults below are recommendations,
not decisions made on the user's behalf.

1. **Presentation:** Approve the recommended non-modal, anchored companion
   panel (separate border, right of dialog where possible, then left/below),
   rather than a separate modal help dialog or an unanchored help window?
2. **Dismissal/focus:** Approve toggle by `?`, Escape-first dismissal,
   outside-pointer dismissal, and Tab/Shift+Tab closing help while continuing
   modal navigation? The recommendation omits a separate **Close help**
   control; approve that, or should the panel include one?
3. **Save failure:** If help is open when Save validation fails, should help
   remain open (recommended: yes, because the user did not dismiss it) or
   close while the error receives focus?
4. **Small viewport:** Approve right → left → below placement with independent
   scrolling, while keeping the dialog stationary and actions/errors
   unobscured? What is the minimum supported viewport if this cannot fit?
5. **Focus/accessibility:** Approve placing `?` after editable controls and
   before Save/Cancel in keyboard order? How should focus and keyboard
   scrolling work for long help: a focusable help region, or a discoverable
   scrolling interaction while focus remains on the button? The original
   Tab-to-close proposal needs revision to ensure keyboard access. Should the
   panel include a Close button? Screen-reader discovery and announcement must
   be verified before claiming support.

## Reused Patterns and Limits

- The shared dialog layout, modal focus/navigation, action ordering, panel
  palette, field spacing, and validation presentation are grounded in
  `src/ui/components/stdwidget_dialog.rs`,
  `src/ui/components/stdwidget_attribute_editor.rs`, and
  `src/ui/style.rs`.
- The existing dialog rules are in
  `.github/skills/dialog-rules/SKILL.md`; the related staged-draft UX precedent
  is `specs/006-initial-empty-attributes-draft/ux.md`.
- No existing dialog help-icon or external-help presentation was located in
  the inspected Rust UI. This proposal therefore recommends a new visible
  presentation while reusing existing dialog conventions.
- The SVG is a proposal illustration, not a screenshot or implemented UI.
  Native/browser behavior and accessibility semantics remain unverified.
