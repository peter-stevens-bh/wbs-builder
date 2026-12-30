# D021 UX plan: Tooltips for attributes

## UX Outcome

Show concise, built-in contextual help from a `?` control at the top right of
exactly these dialogs: Attributes, Text Settings, Integer Settings, Number
Settings, Currency Settings, Choice Settings, and Date Settings. Help explains
what to enter and where. Existing help text in the listed settings dialogs
moves into the tooltip; opening or closing help does not otherwise change the
dialog workflow.

## Entry and Exit

- Entry: click the dialog's `?` control or press F1 while one of the seven
  in-scope dialogs is active.
- Success: the help appears below the `?`, with its right edge aligned to the
  icon's right edge. The dialog remains active.
- Dismissal: click `?` again, click outside the help, or press Escape.
- An outside click both dismisses help and reaches the control it targeted;
  that control performs its normal action once. The click must not reach an
  obscured parent dialog. Clicking `?` to dismiss must not reopen the help on
  the same press/release.
- Escape closes help first and does not cancel or close the underlying dialog.
- Failure/unavailable: if the help cannot be displayed, do not change dialog
  state or suppress its existing controls and actions.

## Focus Order

- On dialog open, retain the dialog-rules focus order: first visible, enabled
  editable control top-to-bottom; otherwise the first available action.
- The `?` control is keyboard reachable in the dialog's existing focus order,
  has an accessible name identifying it as help for the current dialog, and
  activates with Space; Enter retains the dialog's existing navigation behavior.
- F1 opens help without changing the currently focused dialog control. When
  help is opened from `?`, keep focus on that control. Closing help does not
  move focus, except when an outside click itself moves focus or activates
  another control.
- Help is not a nested modal: it does not trap focus or add a stop to the
  dialog's Tab sequence. Tab and Shift+Tab continue through the active dialog;
  focus remains contained by the active dialog, not the obscured parent.
- Escape while help is open dismisses only help. With help closed, preserve
  each dialog's existing Escape behavior.

## States

### Initial

The dialog opens with help closed. Preserve its existing title, controls,
initial focus, validation, and actions. In-scope settings dialogs no longer
show their existing help paragraphs in the body; that guidance is available
from `?`. Keep non-help field labels, validation guidance, and operational
instructions that are not part of those help paragraphs.

### Help open

Show the dialog-specific built-in guidance. Do not edit a draft, stage or save
settings, validate fields, or change navigation merely by opening help.

### Help dismissed

Dismissal alone preserves the draft and validation state. The exception is an
outside click that reaches its target: apply that target's existing behavior,
including Save, field focus/change, or another action. Save and Cancel retain
their existing meanings.

### Clipped or unavailable

Keep the specified placement even when part of the help is outside the
available viewport. Do not reposition it or add scrolling. The underlying
dialog remains usable according to its existing layout and modal behavior.

### Other dialogs

Do not add help to Yes/No Settings, attribute value dialogs, or any other
dialog. Preserve their existing save, cancel, validation, and navigation
behavior.

## Control Behavior

| Control | Pointer | Keyboard | Validation | Feedback |
| --- | --- | --- | --- | --- |
| `?` | Open help; when help is open, close it | Tab to it; Space toggles it; F1 opens help for the active in-scope dialog | None | Help appears or disappears without draft changes |
| Help content | No action | Readable through the accessible help presentation; does not trap Tab | None | Built-in guidance for the current dialog |
| Outside target while help is open | Dismiss help and deliver the same click to the target once | Normal dialog navigation/actions; Escape dismisses help before dialog cancellation | Existing target validation only | Target's normal visible result; no parent-dialog activation |
| Dialog fields and actions | Existing behavior | Existing dialog-rules navigation and action behavior | Existing blur and Save validation unchanged | Existing field/dialog feedback unchanged |

## Dialog Layout

- Position below the `?`, right-edge aligned, with 4–8 px spacing.
- Help width is approximately 250–350 px, sized to its guidance.
- If it does not fit, show only the portion that fits: do not reposition or
  make the help scrollable.
- This clipping rule applies to help, not the dialog. Preserve the dialog's
  fixed width, content-sized height up to its suitable maximum, scrollable
  overflow, and visible actions under the dialog rules.
- No new viewport minimum is specified. Verify clipping on constrained native
  and browser viewports.

## Accessibility

- Give `?` a meaningful accessible name (for example, “Help: Text Settings”)
  and expose the displayed guidance as a help/description associated with the
  active dialog or its trigger.
- Preserve visible keyboard focus and logical dialog focus order. Provide
  Space activation for `?`, F1 opening, and Escape dismissal; preserve Enter
  navigation.
- Do not use color alone to distinguish help state. Help opening/dismissal
  must not change validation or remove field error associations.
- Announce help when opened where supported; verify that clipped text is not
  falsely announced as fully visible and that keyboard/screen-reader users
  can access the complete guidance. Screen-reader behavior is unverified;
  keyboard behavior alone is not evidence of screen-reader support.

## Manual Verification

- Native: open each of the seven dialogs; confirm correct guidance, moved
  settings help text, placement, clipping, and unchanged draft/save/cancel and
  validation behavior.
- Browser: repeat at normal and constrained viewport sizes; confirm no
  repositioning or help scrolling and that dialog actions remain usable.
- Keyboard-only: use Tab/Shift+Tab to reach `?`, Space to toggle, F1 to open
  from a field, and Escape to close help without closing the dialog. Confirm
  Enter retains navigation and focus remains predictable.
- Pointer: with help open, click a field and Save; confirm dismissal plus one
  normal target action. Click `?` again and confirm it closes without
  reopening. In a nested settings dialog, confirm a click does not reach the
  obscured Attributes parent.
- Screen reader: verify trigger name, help announcement/association, and
  complete access to help when visually clipped on each supported target.
  Record unsupported behavior as a limitation rather than claiming support.
- Out-of-scope control: open Yes/No Settings and an attribute value dialog;
  confirm D021 adds no help and does not alter existing behavior.

## Out of Scope

- Help for Yes/No Settings, attribute value dialogs, other dialogs, or
  user-authored help.
- Repositioning or scrolling help to fit.
- Changes to dialog save/cancel semantics, validation, or navigation.

## Assumptions and Blockers

- Product scope and criteria are approved; no unresolved product decision
  blocks this UX plan.
- The Attributes dialog's existing keyboard-shortcut detail is not identified
  as settings-dialog help text to move, so this plan leaves it unchanged.
- Target-specific F1 delivery, full pointer press/release forwarding, clipping,
  and screen-reader exposure require verification. These are implementation
  and accessibility verification items, not additional product scope.

## Existing Patterns Reviewed

- `.github/skills/dialog-rules/SKILL.md`: modal, focus, navigation, validation,
  overflow, and accessibility rules.
- `src/ui/components/stdwidget_attribute_editor/view.rs`: Attributes dialog
  title, keyboard detail, table, and nested settings modal.
- `src/ui/components/stdwidget_text_settings.rs` and the corresponding
  Integer, Number, Currency, Choice, and Date settings components: existing
  inline help and staged-save behavior.
- `src/ui/components/stdwidget_dialog_help/measured.rs`: experimental help
  composition behavior is not the approved D021 placement pattern and is not
  treated as precedent for D021.
