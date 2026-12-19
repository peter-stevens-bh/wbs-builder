# UX Proposal: external-dialog-help

**Status:** Approved placement precedence is UX-unambiguous for an isolated
pure selector; unavailable-help feedback remains undecided; full UX approval
and implementation gates remain open

**Feature:** [spec.md](./spec.md) · **Illustration:** [help-proposal.svg](./help-proposal.svg)

## Decisions and recommendations

The user clarified on **2026-12-19**: place the external panel to the right
when there is room, otherwise to the left; dismiss on any key or outside click
except scrolling and navigation keys; close on invalid Save; make long help
scrollable, move focus into a scrollable help region, and provide a Close
button. Preserve the dialog's validation and initial focus.

The user explicitly approved the UX proposal as discussed on **2026-12-19**,
including the clarifications above. The detailed key classification, event
handling, focus destinations, pointer behavior and accessibility treatment
below elaborate that direction; their feasibility remains unverified.

The subsequent scope refinement approved right placement, then left placement,
then a separate stacked-below fallback if neither side fits. Help is required
to stay closed if even that fallback cannot fit without hiding visible
validation or if the viewport is too small; an open panel closes if a viewport
change makes it unsafe. The illustration is not a screenshot or evidence of
an implemented UI.

On **2026-12-19** the user authorized a bounded architecture proposal without
deciding unavailable-help feedback. Neither showing nor omitting feedback is
approved. This does not authorize implementation or constitute full UX or
specification clarification.

## UX Outcome

Dialogs with existing help show a top-right `?` instead of visible inline help;
others have no icon. Help starts hidden and, when a safe layout fits, opens
outside the dialog with its existing wording unchanged. The parent stays
modal, its draft and validation remain intact, and long help can be read with
keyboard or pointer.

## Entry and Exit

- **Entry:** Open the parent dialog with its existing initial focus and
  behavior; do not focus `?` on parent opening.
- **Help entry:** Activate `?` by pointer, Enter or Space. If a safe layout
  fits, show the separate panel and move focus to its named scrollable help
  region, even if the content currently fits. Otherwise leave help closed.
- **Help dismissal:** A qualifying key, Close, or an outside click closes
  help without independently saving or cancelling the draft. Focus and event
  handling are specified below.
- **Parent success/cancel/close:** Close help along with the parent and follow
  the parent's existing save, staged-save, cancel, close and focus-restoration
  behavior. Never restore focus to a removed help button.
- **Invalid Save:** Close help, retain the draft and show the existing errors.
  Let the parent perform its normal invalid-Save focus and visibility behavior;
  do not override it with help focus restoration.

## Focus and keyboard behavior

The following is a proposed precise interpretation of the user's dismissal
clarification; it does not assert verified Iced or browser event support.

1. Preserve the parent's existing initial focus and order. The proposed `?`
   position in keyboard order is after existing editable controls and before
   Save/Cancel; confirm that this works with each dialog's existing order.
2. In the open panel, focus starts on the visibly focused, named help region;
   Tab moves to **Close**. Tab from Close closes help and continues to the
   next enabled parent control after `?`. Shift+Tab from the region closes
   help and moves to the enabled parent control before `?`; Shift+Tab from
   Close returns to the region. Once back in the parent, its normal cycling,
   choice-list handling and modal containment apply. Parent controls are
   reached by keyboard only after help closes.
3. **Navigation/scroll exceptions while help is open:** Tab and Shift+Tab as
   above; Up, Down, Left, Right, Page Up, Page Down, Home and End (including
   their normal modifier combinations); and Space or Shift+Space on the help
   region. Arrow/Page/Home/End keys scroll the help region where applicable;
   Space scrolls down and Shift+Space up. Enter on the help region moves focus
   to Close, matching forward navigation. Modifier-only presses (Shift,
   Control, Alt, Meta) do not dismiss so keyboard chords can be entered.
   At a scroll boundary these keys do not dismiss, move parent focus, scroll
   the parent/page, or leak to the background. Horizontal scrolling is needed
   only when unchanged help content cannot wrap.
4. On **Close**, Space or Enter activates Close and dismisses help, restoring
   focus to `?` if it still exists and is enabled. Tab navigation remains as
   above. Scroll keys on Close scroll the help region, not the parent. This
   activation takes priority over generic key dismissal and does not also
   activate the parent.
5. Any other key press, including Escape and ordinary printable keys, dismisses
   help and is consumed: it does not type into a parent field or invoke a
   parent shortcut. Restore focus to `?` if available, otherwise use the
   parent's existing safe focus target. Thus Escape closes help first; a
   *subsequent* Escape follows the parent's existing behavior. Existing parent
   shortcuts remain unchanged after help closes; a shortcut used as a
   dismissal key must be pressed again.
6. **Opening-key protection:** the Enter/Space key-down that opens help is
   used only for opening. Ignore its auto-repeated key-downs and its matching
   key-up for help dismissal and activation until that physical key is
   released. Do not treat key-up events as independent dismissal actions.
   The next fresh key-down follows the rules above. Pointer opening likewise
   must not treat the opening click/release as an outside click. This is an
   observable proposal, not a claim about event APIs.
7. For a key that dismisses help or activates Close, handle the gesture once;
   suppress further repeats and its matching release from affecting the
   newly focused parent control. Tab/Shift+Tab exits instead follow ordinary
   navigation, including normal repeat behavior. Operating-system and
   browser-reserved shortcuts may not be observable or suppressible; that
   platform limitation requires verification rather than a universal claim.

## Pointer behavior and focus on dismissal

- Click or touch inside the panel does not dismiss it. Wheel, trackpad,
  scrollbar drag and touch scrolling scroll help, not the parent; at either
  boundary they do not chain to the parent or background. The Close button
  closes help and restores focus to `?`, if still available.
- A click outside the panel dismisses help **and the same single click**
  reaches its original target if that target is in the active parent dialog.
  Do not require a second click or synthesize a second activation. A click on
  `?` closes help and does not immediately reopen it. The parent's normal
  control interaction, focus, blur validation and choice behavior apply.
- If the target is an enabled focusable parent control, its normal pointer
  focus wins; do not restore `?` over it. If the target is non-focusable
  parent content and the parent remains open, restore `?` unless the parent's
  normal response deliberately chooses another focus target. A click on
  disabled content does not activate it. A click outside both parent and help
  closes help but is blocked from the background by the existing modal
  barrier; restore `?` if the parent remains open. Drag/scroll gestures are
  not outside clicks.
- A click on Save closes help and runs Save once. Invalid Save retains the
  draft and uses the parent's existing error/focus behavior; valid Save uses
  its existing outcome. A click on Cancel or another parent action likewise
  runs its existing behavior once. If a parent action opens a child modal,
  close help and let the child take focus and precedence as usual. On parent
  close, the parent's established focus restoration wins.

## States

| State | Visible result and preservation |
| --- | --- |
| Initial | Help hidden; `?` only where help exists. Parent initial focus and non-help content remain as before. |
| Editing / help open | Separate panel and unchanged help text; focused scroll region and Close. Parent remains visible and usable by pointer; no background interaction. |
| Invalid | Existing field border and actionable error text remain visible and outside help. Blur and dependent validation remain unchanged; invalid Save closes help, retains all edits and uses existing validation focus. |
| Saving | Save remains left of Cancel. Help does not save or stage. Parent Save behavior and feedback are unchanged. |
| Cancelling / parent close | Help closes with parent; existing cancel/close semantics, feedback and focus restoration apply. Help dismissal alone never discards edits. |
| Help unavailable | Help stays closed. The dialog, draft and visible validation remain unchanged; preserve normal focus behavior. No panel, resize or focus move may conceal validation or alter parent contents. |

## Control Behavior

| Control | Pointer | Keyboard | Validation / feedback |
| --- | --- | --- | --- |
| `?` | Opens; outside click on it closes | Enter/Space opens; opening key cannot immediately close | Named help control; no draft change |
| Help region | Read, scroll; inside click stays open | Focused on entry; navigation/scroll exceptions above | Existing help text; visible focus and scroll indication |
| Close | Closes help | Enter/Space closes, restoring `?` | Does not save, cancel or change validation |
| Parent controls | Single outside click dismisses help and operates target normally | Reach via specified Tab/Shift+Tab exit; thereafter existing navigation | Existing blur, choice and whole-draft Save validation |
| Save / Cancel | One click dismisses help and performs original action | Existing activation after returning to parent | Invalid Save preserves draft and errors; Cancel retains existing semantics |

## Dialog Layout and fallback

- Retain existing fixed dialog width, content-sized height, centralized spacing
  and capped, scrollable content with reachable actions. No help text is
  inserted in the parent. Keep the help panel visibly separate, outside the
  parent outline and within the application viewport.
- Place right if a usable panel, gap and visible parent fit; otherwise left.
  Panel height is capped to available viewport height; its help region scrolls
  independently, with the title and Close button remaining visible. Keep
  focused controls and visible errors in view; never overlay the parent,
  validation or actions. Avoid horizontal page overflow.
- **Approved stacked-below fallback:** if neither right nor left fits, place
  a separate help panel below the dialog, not over it. The parent may remain
  in its existing top/central position and independently scroll only if needed;
  the fallback may also reduce or scroll parent content, but it must not hide
  currently visible validation or the pinned actions. The help region remains
  independently scrollable and Close remains visible. Restore the normal layout
  when help closes.
- The help area is also unusable if the viewport is too small. If the
  stacked-below layout cannot provide a usable, dismissible panel without
  hiding visible validation, leave help closed.
- Re-evaluate placement when the viewport changes. If an open panel becomes
  unsafe, close it, retain the parent, draft and visible validation, and
  restore focus to `?` when available, otherwise the parent's safe target.
- Whether and how unavailable-help feedback is presented remains undecided,
  including when space is extremely limited. Neither a status nor its absence
  is an approved behavior. The constitutional minimum physical screen size
  (17 inches diagonal) is distinct from the required application viewport
  support (1280 x 720 logical pixels and larger) on native Windows and browser.
  Neither requirement implies that help fits safely at that size or defines a
  help-fit threshold.

## Accessibility

- Give `?` a meaningful dialog-specific accessible name, e.g. **Help for
  Attributes**; give the help region a name, provide a visible focus indicator,
  and retain a clearly labelled **Close** action. Help region and Close belong
  to the active parent modal's interaction scope, not the background.
- Provide equivalent pointer and keyboard reading, scrolling and dismissal;
  keep focus visible while scrolling. Existing error text and field feedback
  remain visible and do not rely on color alone. Retain existing feedback for
  save and cancel.
- Where supported, associate the named region and expanded state with `?`,
  announce help opening/closing and errors, and expose the region and its
  scrolling to assistive technology. Semantics, announcements, focus handling
  and screen-reader access are **unverified** on native and browser targets;
  keyboard testing alone does not establish screen-reader support.
- Accessible feedback when help is unavailable remains part of the unresolved
  feedback decision; do not assume a visual or announced outcome.

## Manual Verification

- **Constitutional viewport support:** Verify application support at 1280 x
  720 logical pixels and larger on both native Windows and browser. This
  viewport requirement is separate from the 17-inch minimum physical screen
  diagonal; record and verify physical screen size independently. **Not tested
  for this feature on either target.** This support check does not assert that
  help fits safely at 1280 x 720 or establish a safe-fit threshold.
- **Native:** Open dialogs with and without help; check initial focus, right
  and left placement, persistent validation, draft, Save/Cancel and nested
  modal behavior.
- **Browser and resizing:** Test both side placements, approved stacked
  fallback and too-small viewport, including resize while open. Verify
  independent scrolling, pinned actions, visible errors, no page overflow or
  background input. Record the actual tested dimensions and limitations.
- **Keyboard:** Open with Enter and Space, including held-key repeat and key
  release; verify no immediate dismissal. Test every listed exception, both
  scroll boundaries, Tab/Shift+Tab exits, Enter/Space on Close, Escape and a
  printable dismissal key, subsequent parent shortcuts, and focus containment.
- **Pointer/touch:** Scroll inside and at boundaries; click `?`, Close, an
  editable field, choice, Save (invalid and valid), Cancel, non-focusable
  content and background. Verify single target activation, focus, blur
  validation, modal isolation and preserved draft.
- **Screen reader:** On each supported target, verify names, reading order,
  discovery, scrolling, announcements, error associations and focus
  restoration; record unsupported behavior rather than assuming support.

## Out of Scope

Changing help wording, adding help to dialogs without it, changing parent
validation or save semantics, implementation, architecture, and unverified
claims of Iced or screen-reader support.

## Bounded architecture and remaining gates

The isolated pure selector over already-classified candidates—right, then
left, then below, or no placement—is UX-unambiguous and is not blocked by the
unresolved unavailable-help feedback. It selects only among inputs supplied
to it; it does not classify fit, define safe-fit geometry, render or change UI,
or choose unavailable-help feedback. No UX conflict identified blocks this
narrow step.

The proposal must leave unavailable-help feedback unresolved, including both
activation and resize-closure cases; neither showing nor omitting it is
approved. The feedback decision and applicable specification and UX approvals
remain gates before user-visible help implementation. This review does not
authorize implementation or mark the full UX or specification clarified.
Exact dimensions, fit thresholds, visual treatment, and detailed event and
focus handling remain unverified presentation work, not permission to change
approved outcomes. Constitutional viewport support at 1280 x 720 logical
pixels and larger must be verified on both targets; it is not evidence of
safe-fit, and no such verification has been performed for this feature.

## Feasibility and accessibility risks

- Viewport measurement, preserving already-visible validation and pinned
  actions, and independently scrolling a separate stacked panel need
  feasibility checks on native and browser targets. An unsafe layout must
  close or remain closed rather than obscure validation.
- The proposed key-repeat suppression, single-click delivery, focus
  containment/restoration and scroll-boundary behavior need target-specific
  verification; browser or operating-system shortcuts may not be suppressible.
  The user's approved dismissal, scrolling and initial-focus behavior remains
  intact; detailed mechanics above are proposals, not verified support.
- Screen-reader discovery, reading order, announcements, focus and access to
  the external help region are unverified on both targets. Keyboard-only
  tests cannot establish screen-reader support. Report limitations and return
  any infeasible approved outcome for product/UX review rather than silently
  weakening it.

## Reused patterns and limits

Dialog rules: `.github/skills/dialog-rules/SKILL.md`. Existing dialog layout,
scoped navigation, focus and scroll tests: `src/ui/components/stdwidget_dialog.rs`;
editor validation, nested behavior and tests:
`src/ui/components/stdwidget_attribute_editor.rs`; dimensions and spacing:
`src/ui/style.rs`; staged-draft precedent:
`specs/006-initial-empty-attributes-draft/ux.md`. These establish conventions,
not proof that the proposed external surface or accessibility behavior works.
