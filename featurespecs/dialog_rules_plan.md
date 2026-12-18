# Dialog rules implementation plan

## Purpose and scope

Apply the [dialog rules](../.github/skills/dialog_rules/skill.md) to the
application's Iced dialogs in independently testable steps. This is a plan,
not approval to begin implementation. Preserve existing domain validation,
staged changes, undo, and import behavior.

The rules apply to dialogs added or modified in future work. This plan also
brings existing application-owned dialogs into alignment. Native file pickers
are platform dialogs and are outside the application's layout control.

## Current state

| Area | Current behavior | Work needed |
| --- | --- | --- |
| Layout and style | [Shared UI styles](../src/ui/style.rs) define colors and widget styles, but dialogs use separate dimensions, spacing, and padding. | Centralize dialog layout constants and preserve the existing palette and styles. |
| Dialogs | [The main view](../src/view.rs) contains About and modal overlays. The [definitions editor](../src/ui/components/stdwidget_attribute_editor.rs) owns a removal confirmation and nested type settings; the [value editor](../src/ui/components/stdwidget_value_editor.rs) contains the work-package dialog. | Inventory each dialog, standardize title, layout, actions, and modality, and retain nested-dialog isolation. |
| Type settings | Integer, Boolean, Choice, Number, and Date have separate settings components. Their Apply button currently follows Cancel; the dialogs do not specify a fixed height. | Align each settings dialog while retaining its independent draft and parent-level Save/Cancel semantics. |
| Navigation | The definitions editor delegates Tab to individual settings components. Text inputs commonly submit on Enter; navigation and focus IDs are repeated. | Centralize reusable navigation, route messages and tasks through each parent, and implement the requested keys without losing existing shortcuts. |
| Validation | Settings dialogs generally validate on Save and show a dialog-level error; the Date dialog also has a pattern example. | Track individual fields, validate on focus loss, and show field-specific borders and guidance without discarding drafts. Keep final and cross-field validation. |
| Accessibility | Keyboard handling exists, but screen-reader behavior has not been verified. | Establish what the current Iced version and targets actually support and verify with assistive technology; do not claim support from keyboard tests alone. |

## Decisions

1. **Viewport:** Assume each fixed-size dialog is smaller than the available
   viewport. Handling a viewport smaller than the dialog is outside this plan.
   Content that exceeds the fixed dialog area must still be reachable.
2. **Choice navigation:** In an open choice list, Up/Down navigate the choices
   and Enter closes the list. Other editable widgets use Enter, Up, Down, Tab,
   and Shift+Tab for navigation. Preserve Ctrl+Enter as a save shortcut unless
   explicitly changed.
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
- Apply fixed dimensions, a clear title, consistent content padding, and a
  bottom-right action area. Place Save to the left of Cancel when changes can
  be saved. Informational dialogs show only Close; confirmation dialogs show
  Yes and No.
- Within the fixed dialog, keep content and actions reachable when text grows
  or errors appear. The viewport is assumed to be larger than the dialog.
- Give clear feedback for successful saves and cancellations without implying
  that a child settings Save has committed the parent definition.

**Verify:** mouse and keyboard cannot interact with underlying dialogs or the
workspace; actions and content remain reachable within the fixed dialog.
Check staged Save and Cancel, focus restoration, and confirmation.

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
