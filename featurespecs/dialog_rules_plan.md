# Dialog rules implementation plan

## Purpose and scope

Apply the [dialog rules](../.github/skills/dialog-rules/SKILL.md) to the
application's Iced dialogs in independently testable steps. This is a plan,
not approval to begin implementation. Preserve existing domain validation,
staged changes, undo, and import behavior.

The rules apply to dialogs added or modified in future work. This plan also
brings existing application-owned dialogs into alignment. Native file pickers
are platform dialogs and are outside the application's layout control.

## Baseline before implementation

| Area | Current behavior | Work needed |
| --- | --- | --- |
| Layout and style | [Shared UI styles](../src/ui/style.rs) define colors and widget styles, but dialogs use separate dimensions, spacing, and padding. | Centralize dialog layout constants and preserve the existing palette and styles. |
| Dialogs | [The main view](../src/view.rs) contains About and modal overlays. The [definitions editor](../src/ui/components/stdwidget_attribute_editor.rs) owns a removal confirmation and nested type settings; the [value editor](../src/ui/components/stdwidget_value_editor.rs) contains the work-package dialog. | Inventory each dialog, standardize title, layout, actions, and modality, and retain nested-dialog isolation. |
| Type settings | Integer, Boolean, Choice, Number, and Date have separate settings components. Their Apply button currently follows Cancel; the dialogs do not specify a fixed height. | Align each settings dialog while retaining its independent draft and parent-level Save/Cancel semantics. |
| Navigation | The definitions editor delegates Tab to individual settings components. Text inputs commonly submit on Enter; navigation and focus IDs are repeated. | Centralize reusable navigation, route messages and tasks through each parent, and implement the requested keys without losing existing shortcuts. |
| Validation | Settings dialogs generally validate on Save and show a dialog-level error; the Date dialog also has a pattern example. | Track individual fields, validate on focus loss, and show field-specific borders and guidance without discarding drafts. Keep final and cross-field validation. |
| Accessibility | Keyboard handling exists, but screen-reader behavior has not been verified. | Establish what the current Iced version and targets actually support and verify with assistive technology; do not claim support from keyboard tests alone. |

### Step 1 inventory

The dimensions below are existing logical-pixel widths. None of these dialogs
currently specifies a fixed overall height. Their modal guards and focus
routing are implemented in code; actual native/browser interaction and screen
reader behavior have not been verified for this inventory.

| Dialog | Current controls and layout | Current shortcuts, validation, and gaps |
| --- | --- | --- |
| About | Width 460; title and Close; padding 32. | Escape, Enter/Activate, and Close dismiss it. No editable fields. |
| Definitions | Width 560; title, scrolling table, Insert/Remove/Up/Down, Cancel then Save; padding 24. | Tab selects a row; Ctrl+Up/Down selects and Ctrl+Shift+Up/Down reorders; F2/Ctrl+I inserts, F3 opens settings, F4/Ctrl+D removes, F9/Ctrl+Enter saves, Escape cancels. Errors are shown at dialog level. |
| Removal confirmation | Width 480; title, Cancel then Remove; padding 24. | Enter confirms and Escape cancels. The requested Yes/No labels are not implemented yet. |
| Integer settings | Width 440; minimum, maximum, default; Cancel then Apply. | Tab/Shift+Tab moves through fields; Enter or Ctrl+Enter applies, Escape cancels. Validation errors appear at dialog level on Apply. |
| Boolean settings | Width 440; default; Cancel then Apply. | Tab returns focus to the default; Enter or Ctrl+Enter applies, Escape cancels. Validation errors appear at dialog level on Apply. |
| Choice settings | Width 440; choices and default; Cancel then Apply. | Tab toggles fields; Enter or Ctrl+Enter applies, Escape cancels. Validation errors appear at dialog level on Apply. |
| Number settings | Width 440; precision, minimum, maximum, default; Cancel then Apply. | Tab/Shift+Tab moves through fields; Enter or Ctrl+Enter applies, Escape cancels. Localized validation errors appear at dialog level on Apply. |
| Date settings | Width 480; format, optional pattern, minimum, maximum, default; Cancel then Apply; scrollable content. | Tab/Shift+Tab moves through text fields; Enter or Ctrl+Enter applies, Escape cancels. Errors appear at dialog level on Apply; the custom pattern has a live example. |
| Work-package editor | Width 480; generated attribute fields, Cancel then Save; scrollable content. | Tab/Shift+Tab moves focus and Escape cancels; text-input Enter saves. Validation errors appear at dialog level on Save. Date values are not editable yet. |

Type settings use padding 24 and vertical spacing 12; the definitions and
work-package dialogs use padding 24 and section spacing 16. The fixed dialog
heights, common action order, focus-loss feedback, choice-list navigation, and
screen-reader requirements remain for later steps. No common final height is
assumed before its content and error layout are designed.

The existing input IDs use dialog-specific prefixes for settings,
`definition-input-{index}` for definitions, and
`package-attribute-{index}` for package fields. The shared `attribute-editor`
ID identifies either the inline editor or the first package text field, never
both for the same active draft. Step 1 centralizes fixed IDs and the shared
definition ID construction without changing these values.

### Shared helper design

Keep dialog dimensions and spacing in `ui::style`; use a small stateless layout
helper only when the step 2 migration establishes a shared structure. Dialogs
continue to own their drafts and field errors. For step 3, a navigation helper
can operate on the active dialog's ordered, currently visible field IDs and
return focus tasks; child events and tasks must be mapped through the existing
parent boundaries. It must not depend on parent message types or intercept
choice-list keys while a list is open.

**Step 1 status:** Existing dimensions, spacing, padding, and focus IDs are
centralized where shared, with their current values retained. The skill has
standard metadata and a matching directory name; runtime discovery after a
skill reload remains to be verified. No dialog layout or interaction has been
changed intentionally.

## Decisions

1. **Viewport:** Dialogs have fixed widths and use their content's height up
   to a maximum. Assume each dialog is smaller than the available viewport.
   Overflowing content must remain reachable without hiding actions.
2. **Choice navigation:** In an open choice list, Up/Down navigate the choices
   and Enter closes the list. Otherwise Enter, Up, Down, Tab, and Shift+Tab
   navigate between editable controls and action buttons, cycling within the
   active dialog. Space activates the focused action. Preserve Ctrl+Enter as
   a save shortcut unless explicitly changed.
   Initially focus the first visible editable widget, or the first action when
   no editable widgets are available.
3. **Actions:** A dialog with editable widgets has Cancel at the bottom right
   and Save to its left when changes can be saved. An informational dialog
   with nothing to edit only shows Close; About retains Close. A confirmation
   dialog has Yes and No buttons.

## Decisions required before the affected steps

- **Accessibility limitations:** Verify native and browser screen-reader
  capabilities before selecting an approach. If the current stack cannot
  expose dialog roles, labels, focus, or error announcements, document the
  limitation and agree on a feasible solution before claiming compliance.

## Implementation steps

### 1. Inventory and shared foundations

- Check each application-owned dialog against all rules, including title,
  actions, dimensions, focus behavior, errors, and accessibility. Record
  current shortcuts and intentional differences.
- Verify that the skill is discoverable in the project's skill configuration;
  add the required metadata if needed.
- Add named dialog dimensions, vertical spacing, padding, and related shared
  layout constants to [UI styles](../src/ui/style.rs). Use descriptive string
  constants for fixed widget IDs; use a shared naming scheme for dynamic IDs.
- Design the smallest reusable layout and navigation helpers justified by the
  inventory. Keep each dialog responsible for its draft and validation; do not
  couple components to parent message types.

**Verify:** constants are used consistently, IDs remain unique within an
active dialog, and existing dialogs still build and behave as before.

### 2. Modal layout and responsive behavior

- Reuse the existing overlay and modal guards where appropriate. Ensure the
  active dialog owns pointer and keyboard input, including nested settings and
  confirmation dialogs; restore focus to the initiating control on close.
- Apply a fixed width, content-sized height, clear title, consistent padding, and a
  bottom-right action area. Place Save to the left of Cancel when changes can
  be saved. Informational dialogs show only Close; confirmation dialogs show
  Yes and No.
- Within the height limit, keep content and actions reachable when text grows
  or errors appear. The viewport is assumed to be larger than the dialog.
- Give clear feedback for successful saves and cancellations without implying
  that a child settings Save has committed the parent definition.

**Verify:** mouse and keyboard cannot interact with underlying dialogs or the
workspace; actions and content remain reachable within the height limit.
Check staged Save and Cancel, focus restoration, and confirmation.

**Step 2 status:** The shared panel, scrolling content, pinned
actions, confirmation labels, modal message guards, and save/cancel feedback
are implemented. Child settings Save stages changes for the parent; it does not
commit them. Automated tests cover panel geometry and action clicks, modal
routing, confirmation state, feedback, and import completion. A successful
in-flight import retains the existing behavior of closing an open work-package
draft.

Step 2 is not fully verified: native and browser pointer/keyboard interaction
and screen-reader behavior have not been tested manually. Focus restoration to
the initiating control is incomplete: child settings currently return focus to
the selected definition name, and a work-package dialog returns shell focus to
File. The shared action wrapper adds focus support to Iced buttons, but exact
restoration still needs verification. No claim is made that
all modal keyboard behavior or accessibility requirements are complete.

### 3. Shared navigation and focus-loss validation

- Implement Enter, Up, Down, Tab, and Shift+Tab navigation. In an open choice
  list, Up/Down navigate choices and Enter closes the list rather than saving
  the dialog. Handle conditional, disabled, and dynamically added fields;
  avoid focus escaping the active modal.
- Introduce a reliable Iced 0.14-compatible way to detect actual focus
  transitions from keyboard, mouse, and programmatic focus changes. Iced's
  text input does not provide a direct blur callback; validate the selected
  approach rather than assuming keyboard navigation covers mouse clicks.
- Keep per-field error state in the owning dialog. On focus loss, validate the
  field and display a red border and actionable message immediately below it.
  Revalidate dependent fields for cross-field rules such as minimum/maximum
  and default; preserve drafts and avoid stale errors after corrections.
- On Save, validate all relevant fields and whole-dialog constraints even if
  a field was never focused. Keep project-level transactional checks and
  report errors that cannot be attributed to one field at dialog level.
- Explicitly map child events and any focus-related tasks through the
  definitions editor, workspace, and application update paths.

**Verify:** focused tests cover each navigation direction, choice-list keys, mouse and
programmatic focus loss, invalid-to-valid corrections, dependent fields,
Save with untouched invalid data, Cancel, and nested task routing.

**Step 3 status: in progress.** Dialog text inputs and action buttons use
scoped, cyclic focus traversal. Enter and Down move forward, Up moves backward,
Tab/Shift+Tab move in either direction, and Space activates a focused action.
Ctrl+Enter still stages definition settings. Date Format, Choice defaults,
and work-package choices participate in focus traversal and support Space to
open, Up/Down to navigate, and Enter to select. Dialogs initially focus the
first editable control, falling back to an action. Automated tests cover layout, focus traversal, and key routing,
but actual native/browser keyboard interaction has not been verified.

An observed-input wrapper now reports pointer blur directly and collects
programmatic blur notifications after shared focus operations. Number,
Integer, Boolean, and Choice settings use it to validate fields on blur,
revalidate touched dependent fields, and show errors beside invalid inputs;
Save still validates the whole draft. Choice also immediately reports a removed
default. Headless tests cover pointer and programmatic transitions and nested
routing. Definition names also validate on blur, with duplicate names
revalidated when either name changes and all names checked on Save. The
work-package editor validates touched values on blur and all values on Save,
using the same localized parsing and type rules as the commit path. Its draft
remains atomic and stale blur events cannot affect a newly opened editor.
Date settings validate custom patterns, localized minimum/maximum/default
dates, and inclusive ranges on blur and Save. Corrections revalidate touched
dependent fields. Other definitions-table fields have not yet been migrated
to field-level validation.
The definitions table's Type, Currency, and Format selectors, settings
buttons, visibility checkboxes, and enabled row actions now participate in
scoped focus traversal; disabled actions are skipped. Focus restoration and
screen-reader behavior remain unresolved. Do not treat this step as complete.
Automatic scrolling to a newly focused off-screen field has not been verified;
this is especially relevant to the horizontally scrolling definitions table.
Keyboard highlight movement in a long choice menu does not automatically scroll
the menu to keep the highlighted option visible, including the Currency list.

### 4. Pilot: Date settings

- Apply the shared layout, focus, and validation behavior to
  [Date settings](../src/ui/components/stdwidget_date_settings.rs).
- Preserve the live custom-pattern example, localized entry and ISO storage,
  inclusive bounds, default validation, and child/parent staging. The new
  navigation must not accidentally save a partially edited definition.
- Keep Date work-package entry and Date-column import guarded until their
  separately planned implementation steps.

**Verify:** test custom versus standard formats, invalid pattern and dates,
cross-field bounds/default errors, keyboard and mouse focus, scrolling,
child Save/Cancel staging, and rejection of incompatible existing values.

### 5. Migrate remaining dialogs

- Migrate Integer, Boolean, Choice, and Number settings individually, reusing
  the pilot's helpers and preserving each type's parsing and constraints.
- Migrate the definitions editor and removal confirmation, then the
  work-package editor and About dialog according to the agreed decisions.
  Yes confirms removal and No declines it. Preserve definition IDs, removals,
  reordering, undo, and modal routing.
- Keep inline table editing distinct from modal dialogs; change it only where
  necessary to preserve an affected dialog workflow.

**Verify:** add targeted component and application-routing tests for each
dialog's changed behavior. Exercise parent/child Save and Cancel, failed
validation, dynamic fields, removal confirmation, and unaffected workflows.

### 6. Accessibility, performance, and documentation

- Provide the supported accessible labels, roles, focus order, and error
  associations or announcements, using the accessibility investigation. Test with
  a screen reader on each supported target where feasible and report any
  remaining limitation explicitly.
- Check that focus tracking and validation do not perform unnecessary work on
  every render or introduce noticeable input latency.
- Document dialog layout conventions, IDs, focus/validation message routing,
  extension points, and supported keyboard and accessibility behavior for
  future developers. Update user-facing help and shortcuts where changed.
- Run focused tests during each step, then the full Rust test suite,
  formatting, native Clippy, and WebAssembly checks. Manually verify native
  and browser dialogs within viewports larger than the dialogs; record any
  unverified scenarios rather than treating automated tests as UI proof.
