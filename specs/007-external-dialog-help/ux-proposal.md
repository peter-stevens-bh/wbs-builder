# UX Proposal: external-dialog-help

**Status:** Core UX direction and content classification are approved. This
proposal records observable behavior and practical defaults; implementation
and target verification are incomplete. The former detailed safe-fit oracle is
historical, unapproved, and not a gate.

**Feature:** [spec.md](./spec.md) · **Inventory:** [help-inventory.md](./help-inventory.md) · **Illustration:** [help-proposal.svg](./help-proposal.svg)

## UX Outcome

The approved six dialogs show a top-right `?` instead of their classified
inline instructional text. Help starts hidden and opens outside the active
dialog on request. Place it right, then left, then in a separate stack below.
If no usable placement preserves visible validation, do not show help; close
it if resizing makes the layout unsafe. Help dismissal does not save, stage or
cancel the parent's draft.

## Entry and Exit

- **Entry:** Open the parent dialog using its established behavior and initial
  focus. Do not focus the help icon automatically.
- **Open help:** Activate `?` with pointer or keyboard. If the panel can be
  shown as a usable separate surface without hiding visible validation or
  parent actions, display it and focus its scrollable reading region.
- **Dismiss help:** Close button, Escape, another non-navigation/non-scrolling
  key, or outside click. Keep the parent and draft unchanged. Outside clicks
  targeting an active parent control retain that control's normal behavior;
  clicks on the application background remain blocked by the modal.
- **Parent success/cancel/close:** Close help and preserve the parent's
  existing Save, staged-save, Cancel, close, child-modal and focus-restoration
  behavior.
- **Invalid Save:** Close help, retain the draft, and let the existing dialog
  show errors and take its normal validation focus.
- **Resize:** Re-evaluate the current placement. If no usable separate panel
  can preserve visible validation and reachable parent actions, close help;
  retain the parent, draft and validation.

## Focus Order

1. On parent open, preserve the current dialog rule: first visible enabled
   editable widget in top-to-bottom order, or the first available action if
   there is no editable widget.
2. Keep `?` in a predictable position in the dialog's existing focus order.
   Do not change the existing control order to position it without need.
3. When help opens, focus its named, scrollable reading region. Keep its
   **Close** button reachable. A practical default is: Tab from the reading
   region moves to Close; Tab from Close closes help and advances into the
   parent's ordinary focus order; Shift+Tab from the reading region closes
   help and returns to the preceding parent control; Shift+Tab from Close
   returns to the reading region. Do not trap focus in help or allow it into
   background UI.
4. On help-only dismissal, return focus to `?` if it remains available. If a
   parent control was explicitly operated, that control's normal focus result
   takes precedence.

These are interaction defaults consistent with the approved outcomes and
dialog rules, not user approval of a precise key-event algorithm. Verify that
the help region can receive and visibly show focus on both targets.

## States

### Initial

Help is hidden. Classified instructional text is not visible inline. Existing
parent focus, controls, draft, validation and modal behavior are unchanged.

### Editing / help open

The panel is outside the dialog, contains the existing dialog-specific copy,
and can be read and scrolled independently. Focus is in its reading region;
Close is reachable. The parent stays modal and its actions remain reachable.

### Invalid

Blur and dependent validation remain unchanged. Red control borders and
actionable error text remain outside the help panel. Help does not cover or
replace them. Invalid Save closes help and retains edits and errors.

### Saving or cancelling

Help itself never commits or discards edits. Save and Cancel retain their
existing parent semantics; Save remains left of Cancel. A parent action that
opens a child dialog closes help and gives the child normal focus precedence.

### Unavailable / unsafe layout

Help remains closed, or closes after an unsafe resize. Preserve the parent,
draft, validation and ordinary focus behavior. No unavailable-help message or
status is required; omitting optional feedback is an engineering default, not
a separately user-approved status design.

## Control Behavior

| Control | Pointer | Keyboard | Validation / feedback |
| --- | --- | --- | --- |
| `?` | Opens help if a usable placement is available | Enter/Space opens; preserve existing dialog navigation | Named for its dialog; does not change the draft |
| Help region | Read and scroll; inside interaction stays open | Receives focus; scrolling/navigation keys operate help | Existing text unchanged; focus and scroll position visible |
| Close | Closes help | Normal activation closes; navigation remains predictable | Does not save, stage, cancel or change validation |
| Outside target | Dismisses help; active parent target retains ordinary behavior | — | No duplicate parent activation; background remains modal-blocked |
| Parent Save / Cancel | Closes help and runs existing action | Existing activation after returning to parent | Invalid Save retains draft/errors; other outcomes unchanged |

Dismissal on outside click and non-navigation/non-scrolling keys is approved.
Exact key-repeat, key-release, click-through and scroll-boundary mechanics are
not separately approved; use the simplest behavior that provides the stated
outcome and verify it on native and browser.

For implementation, treat Tab/Shift+Tab, arrow keys, Page Up/Down, Home/End,
and Space/Shift+Space for scrolling as navigation/scroll exceptions. Modifier
keys alone do not dismiss. Close activation takes precedence over Space
scrolling. The opening key or pointer gesture must not immediately dismiss
help; a dismissing key must not also activate or type into the parent.
Outside clicks on a parent control should dismiss help and operate that
control once, without reaching the background. These mechanics remain
unverified on both targets.

## Dialog Layout and Responsive Behavior

- Reuse the established fixed-width, content-sized dialog, centralized spacing,
  scrollable content and reachable/pinned actions. Keep the help panel visually
  separate and within the application viewport.
- Try right, then left, then a separate stacked-below layout. Keep help content
  scrollable, with its title, a readable body area and Close reachable. Do not
  overlay the parent, visible validation or parent actions.
- Use a simple reasonable engineering fit check against the available
  application space. The panel must be usable and separate while preserving
  visible validation and reachable parent actions. If that cannot be achieved,
  keep help closed. No exact pixel, line-count, partial-error-fragment or
  1280x720 help-fit threshold is specified.
- On resize, close help if it can no longer be shown safely. Do not change the
  draft or validation to make it fit. The Constitution's 1280 x 720 logical
  viewport support and 17-inch physical-diagonal requirement are separate
  platform requirements; neither proves help fits at a particular size.

## Accessibility

- Give the help control a meaningful dialog-specific name, the reading region
  a name, and Close a clear label. Preserve visible focus and a logical focus
  order. Keep focus within the active modal, not the application background.
- Provide keyboard equivalents for requesting, reading/scrolling and closing
  help. Keep validation cues non-color-only and errors visibly separate from
  help.
- Screen-reader discovery, reading order, announcements, field-error
  association, focus and scroll access are unverified on native Windows and
  browser. Keyboard tests alone do not establish screen-reader support; record
  unsupported behavior as a limitation.

## Manual Verification

- **Native:** Check classified and excluded dialogs, initial focus, right/left/
  below placement, scrollable help, pinned actions, visible validation,
  invalid Save, draft preservation, dismissal and nested-dialog behavior.
- **Browser and responsive:** Repeat the above, including a viewport where no
  usable placement fits and resize while help is open. Verify no background
  interaction or page overflow and that help closes when unsafe. Record the
  actual viewport; do not claim a predetermined help-fit threshold.
- **Keyboard only:** Open by Enter and Space; navigate and scroll help; reach
  Close; dismiss by Escape and another non-navigation key; use Tab/Shift+Tab
  to return to the parent; test invalid Save and modal focus containment.
  Verify the opening gesture does not immediately dismiss the panel.
- **Screen reader:** On each supported target, verify names, discovery, reading
  order, scrolling, announcements, error access and focus restoration. Record
  limitations; do not infer support from keyboard verification.

## Historical draft safe-fit oracle (unapproved, not a gate)

The former detailed measurable proposal—including fragment-by-fragment
validation comparison, a one-complete-line minimum, exact geometry/scroll
comparisons, and rejecting incomplete measurements—was a draft recommendation
only. The user explicitly directed that detailed fit thresholds and
speculative edge-case approvals need not be pursued. The oracle was never
approved, is not an acceptance criterion, and is not required for planning,
implementation, testing or UX sign-off. Do not copy its detailed thresholds
into implementation. The approved outcome remains right, then left, then
below; do not show help if no usable placement preserves visible validation;
close help if resize makes it unsafe.

## Reused Patterns and Engineering Risks

- The dialog-rules skill requires fixed dialog width, content-sized height up
  to a maximum, scrollable overflow without hidden actions, modal containment,
  Save left of Cancel, predictable focus/navigation, blur validation and
  responsive behavior.
- Existing `src/ui/components/stdwidget_dialog.rs` provides shared dialog
  layout, focus, blur and modal conventions. `stdwidget_attribute_editor.rs`
  contains the parent and nested dialog behavior. The user-approved copy
  classification is in [help-inventory.md](./help-inventory.md).
- The existing nested-dialog container is fixed-width rather than
  viewport-sized. A child help panel therefore needs an external placement
  path. Iced event routing, native/browser resize behavior, single delivery of
  pointer actions and accessible scroll-region semantics require verification.
  These are engineering risks, not product-approval blockers.
