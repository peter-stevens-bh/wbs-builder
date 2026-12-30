# Feature 023 UX handoff

## 2026-12-29 — UX advice

**Status:** The user approved the five recommendations below on 2026-12-29.
The product owner reviewed the resulting product-scope changes in
[scope.md](./scope.md). Platform, viewport, and accessibility behavior still
require verification. The later six follow-up decisions are also approved;
current scope supersedes pending-approval wording in the historical advice
below, including the former unrestricted-scheme and unlimited-length advice.
URLs must now be HTTPS and at most 2,048 UTF-8 bytes; the description has its
separate 20-scalar limit. This advice follows current scope.

## UX outcome

Users can recognize a hyperlink by its description, edit its description and
URL together, and open a nonempty URL using the approved activation gesture.
The attribute name remains its title. A work package can have multiple
hyperlinks.

## Entry, display, and exit

- **Grid:** Display the description in the Hyperlink cell. A normal click opens
  that value's editor. Clicking an unselected package selects it and opens the
  editor in the same action. Respect existing Grid draft coordination: an
  invalid active inline edit remains selected and focused rather than being
  silently discarded for this action.
- **Tree:** Preserve the existing first-visible-attribute rule. Show the
  description on the card only when this Hyperlink attribute is first visible;
  edit other hyperlinks through the work-package editor. A click on a displayed
  hyperlink description opens its hyperlink editor; retain the existing card
  selection, drag, and other-card-area behavior.
- **Open link:** Ctrl-click is distinct from normal click/edit. On desktop it
  opens the default browser; in the web app it requests a new browser window.
  Empty URL or launch failure produces clear feedback and does not change
  project data. Do not treat an unavailable/blocked browser launch as a save.
- **Grid Save:** Commit description and URL together and close on success.
  Cancel or Escape discards the editor draft. On validation or commit failure,
  keep the editor open with its draft and an actionable error.
- **Tree staging:** Saving a hyperlink child stages its pair in the open
  work-package editor; it is not a project commit. Child Cancel discards only
  the child draft. Parent Cancel discards all staged package changes. Parent
  Save commits atomically; if it fails, keep the parent and all staged values
  open and unchanged, with actionable feedback.

## Hyperlink editor

Use the existing modal value-editor pattern: a clear title identifying the
attribute and work package, content-sized layout up to the shared maximum,
scrollable content, and pinned bottom actions. Keep Save left of Cancel.
Place fields in this order:

1. **Description** — focus first on open; clearly state the 20 Unicode-scalar
   value limit.
2. **URL** — accept an empty value or valid HTTPS starting with `https://`,
   with a nonempty host and at most 2,048 UTF-8 bytes. Do not truncate an
   over-limit draft; show an actionable error and keep its text reachable.

Validate on focus loss and again on Save. Show an invalid control's red border
and an actionable, non-color-only message immediately below it; keep its draft
value. A nonempty URL requires a description containing non-whitespace text.
An empty URL is valid, and clearing it must retain the description. On Save,
validate both fields, including untouched ones; keep the dialog open and focus
the first invalid field. Do not imply that an invalid draft was saved.

**Ctrl+K:** While this editor is active, replace the complete URL draft with a
valid HTTPS URL within the byte limit from the clipboard. If it is empty or invalid,
leave the URL draft unchanged and show the error by the URL field; retain a
correctable draft. Clipboard access failure in the browser should also be
reported without changing the field.

## Focus and keyboard

- Initial focus is Description; then URL, Save, Cancel in visual/navigation
  order. Tab and Shift+Tab move forward/backward; Enter moves forward like
  Tab; Up/Down navigate controls outside an open choice list; Space activates
  the focused action. Keep focus within the active modal.
- Escape cancels the active dialog. In the nested flow it cancels only the
  child; a second Escape in the parent cancels the package draft.
- Do not assign Enter or Ctrl+Enter to Save for this new dialog unless that
  shortcut is explicitly approved; Enter follows the dialog navigation rule.
- On close, restore focus to the Grid cell or Tree/package-editor control that
  opened the hyperlink editor when it still exists. After child close, return
  to the initiating hyperlink field in the package editor. The existing dialog
  plan records focus restoration as incomplete, so this is a behavior to verify,
  not a claim about current behavior.

## Responsive and accessible behavior

- Reuse the established fixed-width dialog and shared padding/spacing. Fit
  within the available viewport when narrower than the standard width; keep
  content scrollable and actions visible. Ensure focus scrolling keeps the
  focused field/error visible. URLs within the limit must remain editable
  without clipped, unreachable content.
- Give both fields persistent visible labels and associate each error with its
  field where supported. Provide a visible focus indicator, modal focus
  containment, and textual save/cancel/open-failure feedback. Hyperlink
  activation must not rely on color or an undiscoverable modifier alone;
  communicate “click to edit; Ctrl-click to open” where the displayed
  description is actionable.
- The user approved a labeled **Open link** action as a keyboard alternative;
  it is recorded in scope. Screen-reader roles, error announcements, and modal
  behavior have not been verified on native or browser targets.
- Browser new-window behavior can be blocked by browser policy, and clipboard
  reads can require permission or a user gesture. Report failures rather than
  implying success. Native and browser Ctrl/Command conventions also need
  verification; retain the approved Ctrl+K wording unless the user approves a
  platform-specific modifier.

## Control summary

| Control/action | Pointer | Keyboard | Validation / feedback |
| --- | --- | --- | --- |
| Grid/Tree description | Normal click edits; Ctrl-click opens a nonempty URL | A labeled Open link action is approved | Empty/open failure leaves project data unchanged |
| Description | Edit text | First focus; Tab/Enter advances | Max 20 Unicode scalar values; whitespace-only invalid when URL is nonempty |
| URL | Edit text | Tab/Enter advances; Ctrl+K replaces the full draft | Empty or valid HTTPS URL up to 2,048 UTF-8 bytes; invalid/clipboard error beside URL |
| Save | Save and close, or stage in parent | Space activates when focused | Validate whole draft; errors retain draft and dialog |
| Cancel / Escape | Discard current draft | Escape cancels current dialog level | Child cancel preserves parent draft; parent cancel discards staged changes |

## Approved recommendations and verification

1. **Unselected Ctrl-click — recommendation:** A Ctrl-click on an unselected
   hyperlink should first select its work package and then attempt to open the
   URL; it should not open the edit dialog. This keeps Ctrl-click consistently
   distinct from a normal click: normal click selects and opens editing, while
   Ctrl-click selects and opens the target. This mirrors the existing
   cell-selection coordination in [Feature 016](../016-click-row-selects.md):
   selection happens before the clicked control's ordinary behavior. It also
   preserves the approved scope: a normal click remains edit-only for the
   user-facing dialog flow, and AC-5 still limits opening to a nonempty URL.
   Empty, invalid, or launch-failure feedback must leave project data
   unchanged. **Approved:** the user accepted this recommendation and the
   product owner incorporated the clarified trigger into scope.

2. **Keyboard open-link equivalent — recommendation:** Add a clearly labeled
   **Open link** action to the hyperlink editor and make it the explicit
   keyboard alternative to Ctrl-click. It is not a Save action: it may open the
   URL and close no dialog. It also has a textual “empty URL” or launch-failure
   result and never commits a draft. For Grid or Tree display focus, use the
   same action through the package/editor navigation (for example, an
   application action in the existing row/card menu) rather than relying on
   Ctrl-click or an undisclosed modifier. This pattern follows the dialog rules'
   labeled, focusable actions and the existing row-menu/keyboard convention,
   while the approved scope remains satisfied because a keyboard action only
   opens a URL and never changes editing or save semantics. Whether it selects
   an unselected package before opening is coupled to item 1. **Approved:** the
   user accepted a labeled keyboard-accessible action; its exact key combination
   and menu placement are not specified and need product-owner review.

3. **Tree hyperlink entry and empty display — recommendation:** Preserve the
   exact existing first-visible-attribute rule. Do not add an invented
   placeholder or change a blank description into text such as “Hyperlink” on
   a Grid cell or Tree card; AC-3 says the displayed description is the value.
   The Grid/Tree hyperlink control remains a normal pointer hit target, and
   normal click opens editing. In the Tree work-package editor, each hyperlink
   remains a discoverable row identified by the attribute name as its title,
   with persistent **Description** and **URL** fields and an **Edit hyperlink**
   action when the row is not otherwise directly editable. This follows the
   existing whole-package child staging pattern and the existing
   first-visible Tree rule. Empty URL behavior is the same as elsewhere: a
   blank description may be displayed or represented as an empty field; an
   open action reports “No URL is set,” and an editor may be opened without
   writing project data. **Approved:** preserve blank display and use the
   package-editor flow. An explicit card placeholder or extra label is not
   included in this recommendation. The package-editor entry must remain
   consistent with the approved work-package editing flow.

4. **Platform shortcut conventions — recommendation:** Keep the approved
   textual wording **Ctrl+K** and **Ctrl-click** unchanged unless platform
   verification produces an approved platform-specific convention. Do not
   silently rewrite the scope to **Cmd** or alter Ctrl+K semantics. On
   macOS/Linux, use the same modifier alias only if the runtime and target
   browser/native shell support it; otherwise retain Control. AC-4 and AC-5
   intentionally define Ctrl+K and Ctrl-click as the workspace interaction,
   consistent with existing Ctrl shortcuts such as undo and Ctrl+Enter save.
   The application must handle browser interception and permission denied
   clipboard reads separately: invalid or inaccessible clipboard content
   leaves the URL draft unchanged and reports a URL-field error. Browser
   `window.open` blocking must also report failure. **Verification/approval
   required:** browser and OS modifier names, Ctrl+click pointer reports,
   browser interception of Ctrl+K, new-window policy, and clipboard
   permissions have not been established. Any Command alias or platform
   remapping needs platform verification and user approval; it must not
   remove the approved Ctrl behavior.

5. **Viewport and accessibility support — recommendation:** Reuse the
   established modal pattern: fixed 480 logical-pixel width where the current
   viewport permits, content-sized height up to the shared maximum, scrollable
   content, and pinned Save/Cancel actions. In a narrower viewport, reduce the
   dialog to the available width with consistent padding and keep the same
   scroll/pinned-action behavior; do not introduce an unsupported text wrap or
   URL truncation. A minimum supported viewport is not approved in scope and
   should not be invented here. Long URLs must remain horizontally/vertically
   reachable according to the current field behavior without an
   application-defined length limit. Keep persistent labels, visible focus,
   modal focus containment, field-error association where supported, and
   textual feedback for open, save, cancel, clipboard, and validation outcomes.
   Existing native/browser screen-reader roles, announcements, modal semantics,
   and exact focus restoration are not verified. Keyboard tests can verify
   focus traversal and action activation, but they do not establish
   screen-reader support. Mark native and browser screen-reader behavior as
   pending platform/assistive-technology verification and use dialog-level
   textual feedback as the minimum fallback. **Acceptance:** identify a
   supported minimum viewport and test native/browser pointer and keyboard
   interaction with this feature before implementation is complete; add
   assistive-technology verification before claiming accessibility
   compliance.

## Existing patterns referenced

- [Dialog rules](../../.github/skills/dialog-rules/SKILL.md): modal behavior,
  field focus/validation, keyboard traversal, pinned actions, and overflow.
- [Dialog rules plan](../dialog_rules_plan.md): shared value-editor panel,
  field errors, staged child edits, and known focus/accessibility gaps.
- [Grid click behavior](../016-click-row-selects.md) and
  [row-click coordination](../017-row-click-coordination.md): selection,
  existing-draft preservation, and native/browser parity.
- [Tree behavior](../treeview.md) and
  [Emoticon attribute](../022-emoticon-attribute.md): first-visible Tree
  display and package-editor staging pattern.

**Handoff:** The user approved the five recommendations and the product owner
recorded the resulting scope updates. The remaining decisions are listed in
[scope.md](./scope.md). No implementation or native/browser UI verification
is claimed.

## 2026-12-29 — Review of architect recommendations

**Historical review:** The pending-approval wording below reflects the review
at that time. The user subsequently approved the six follow-up recommendations
on 2026-12-29; [scope.md](./scope.md) records them. Platform and accessibility
feasibility remain unverified. No application code was changed.

### Recommendation-by-recommendation review

1. **Keyboard Open link action and multiple hyperlinks — UX supports the
   approach; placement remains a proposal.** Keep the Grid row context menu
   and Tree card context menu as separate entry points with their existing
   view-specific behavior; do not merge them into a shared menu. Recommend an
   **Open link** menu entry in each, followed by a keyboard-navigable choice
   of the package's Hyperlink attributes, identified by attribute name. Include
   attributes with empty URLs so selection can report “No URL is set.” This
   gives users an explicit way to choose among multiple links without relying
   on descriptions that may be blank. The editor's labeled action is already
   approved; this outside-editor placement, the menu/choice interaction, and
   the proposed reuse of the existing Context Menu key or Shift+F10 to open
   each menu require product approval; verify which invocations work on the
   supported targets rather than assuming parity. Do not add a global
   shortcut. Grid's invalid-inline-draft guard must remain.
   Tree's current menu is a separate, single-action menu and its Previous/Next
   events do not navigate; keyboard choice navigation, dismissal, focus return,
   and non-interference with card selection/drag therefore require design and
   verification, not an assumption of existing support.

2. **Minimum viewport — reasonable candidate test target, not approved
   behavior.** The proposed 360 × 320 logical-pixel application content
   viewport is a useful stress target, distinct from native outer-window size.
   If approved, the dialog should fit the available width, allow content and
   focused controls/errors to scroll into view, and keep Save/Cancel visible.
   Height constraints at 320 pixels may require substantial content scrolling;
   longer labels, validation feedback, URL editing, and increased text scaling
   should be included in the test. The feature scope deliberately leaves the
   minimum viewport unresolved, and existing fixed-width dialog behavior does
   not prove this target is feasible. Product approval and native/browser
   testing are required before adopting it as an acceptance threshold.

3. **Ctrl-click, Ctrl+K, and external-open feasibility — verification required;
   retain approved behavior pending evidence.** UX supports testing the actual
   native and browser event/gesture paths, clipboard permission/interception,
   popup blocking, and observable launcher errors before claiming support.
   Preserve the approved Ctrl+K and Ctrl-click semantics unless evidence is
   brought back for an explicit product decision; do not silently substitute a
   different modifier or activation path. Feedback must distinguish a
   successful launch handoff from confirmation that the destination loaded.
   Browser and OS behavior, including whether failure can be detected, remains
   unverified.

4. **HTTP/HTTPS-only activation — object absent explicit product approval.**
   The proposal to store any valid absolute URL but activate only HTTP(S)
   conflicts with approved AC-2/AC-5, which permit any valid absolute URL and
   specify opening it. Do not add a scheme restriction, “unsupported scheme”
   error, or equivalent UX behavior under the current scope. The user-facing
   behavior for schemes a platform cannot launch, and what launch failures can
   actually be reported, need feasibility evidence and product-owner review;
   any policy narrowing the approved scope requires explicit user approval.

5. **Direct Tree-card editor transaction — recommend Grid-like commit, pending
   approval.** For a hyperlink editor opened directly from a Tree card, Save
   should commit description and URL together as one edit/undo unit; Cancel
   should discard the draft, and validation/commit failure should leave the
   editor open with its draft and actionable feedback. This avoids a hidden
   parent draft when no package editor is open. Keep the already-approved
   nested flow distinct: child Save stages in the package editor, and parent
   Save commits. The direct-card boundary is unresolved in scope, so this is a
   UX recommendation, not an approved transaction rule.

6. **Older-reader/schema compatibility — product policy, not a UX decision.**
   UX has no basis to select schema 1 versus schema 2. The approved outcome is
   lossless preservation by the updated application; compatibility with older
   application versions remains unresolved. Whichever policy is approved must
   not silently discard hyperlink values. If older versions cannot read files
   containing the new kind, user-facing compatibility guidance should describe
   that limitation accurately; the need, timing, and wording of any warning
   should be agreed with the product owner. No compatibility or warning
   behavior is verified or approved by this review.

7. **Open link with unsaved editor content — recommend the visible draft,
   pending approval.** The editor's Open link action should use the URL
   currently shown in that editor, including a nested child's draft; it should
   validate that URL for opening without saving, closing, or changing either
   field. An empty or invalid draft URL should remain unchanged and receive
   actionable feedback; a valid URL should be openable even if the description
   is invalid, because Open link does not commit the pair. Clearing a draft URL
   must not fall back to opening the saved URL. Outside an editor, use the
   committed value for the explicitly selected attribute. This is a
   recommendation only: scope leaves draft-versus-saved behavior unresolved.

8. **Initial value — recommend an empty pair, pending approval.** Initialize a
   new Hyperlink definition and each associated work-package value with an
   empty description and empty URL rather than inventing content. This is
   consistent with empty values being allowed, the approved blank-display
   rule, and multiple independent attributes. Keep blank descriptions blank
   in Grid and Tree; do not add an attribute-name/“Hyperlink” placeholder. An
   attempted Open link on the empty value reports “No URL is set.” The initial
   value remains an open scope decision and this recommendation is not
   approval.

### Cross-cutting UX constraints and handoff

- Preserve each hyperlink as one description/URL pair through editing, staged
  Save, direct Save, undo, persistence, and failure recovery. Clearing the URL
  must retain the description. Do not expose encoded/internal representation
  text as the description or URL.
- Preserve multiple attributes independently, the Tree first-visible-attribute
  display rule, blank display, the existing saved-attribute conversion ban,
  and the Excel-import rejection. None of the architect's representation or
  routing proposals changes these user-visible rules.
- A focusable menu choice and editor action, visible focus, keyboard
  traversal/dismissal, and textual errors are required interaction outcomes;
  their realization is not verified. Keyboard testing does not establish
  screen-reader support. Native/browser roles, announcements, modal
  containment, focus restoration, and the proposed narrow viewport all remain
  unverified.

**For product-owner review:** Resolve menu placement/binding and per-attribute
choice behavior; the minimum viewport; the scheme-activation conflict; the
direct Tree-card Save/Cancel boundary; older-reader compatibility; the URL
source for editor Open link; and the initial empty value. Obtain platform
feasibility evidence for Ctrl-click/Ctrl+K/open reporting before treating those
interactions as verified. This is the only UX review pass requested for this
handoff; no implementation or accessibility compliance is claimed.
