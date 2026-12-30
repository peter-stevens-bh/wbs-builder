# D021 — manual verification plan

**Status:** Planned only. No manual scenarios have been run; this document
contains no pass/fail results.

## Basis and execution gate

Use the approved [D021 brief](../D021-tooltips-for-attributes.md) as the
acceptance source. Product decisions include seven in-scope dialogs (Attributes
and Text, Integer, Number, Currency, Choice, and Date Settings), moving
existing settings help into the tooltip, F1 to open, Escape to close help
without closing the dialog, and outside clicks reaching their target in the
active dialog. Help stays below and right-aligned to its icon; content that
does not fit is clipped, not repositioned or made scrollable.

Source inspection found existing inline `dialog_help` content in settings
dialogs and a shared help component described as not mounted pending dialog
integration. No D021 tooltip behavior was established. Do not treat source
inspection or automated tests as evidence of UI behavior.

**Execution gate:** Run only against a build containing the D021 implementation.
Record build/commit and verify the build starts before testing. For each
scenario record status (**pass**, **fail**, **blocked**, or **untested**),
target, OS/browser and versions, starting state, exact steps, observed result,
and concise evidence. Do not fill in results before execution.

## Targets and setup

- **Native:** Windows native application, launched by the repository-supported
  `cargo run --locked` command.
- **Browser:** One current supported browser for the whole pass (prefer Edge,
  listed in the README); use the repository-supported `trunk serve --locked`
  build. Record browser version, zoom, viewport, and device-pixel ratio.
- Test the same applicable scenarios on both targets. Do not add other
  browsers unless a cross-browser requirement or observed defect warrants it.
- Use a disposable project. Open Attributes and each supported settings dialog
  through the normal UI. Have a disposable definition draft available for
  Save, Cancel, and opening an edit/settings flow. Do not overwrite real data.
- For clipping, use the smallest comfortably reachable viewport/window, then
  a larger viewport. Record actual content viewport dimensions; do not assume
  a minimum size that is not specified.
- Check browser console/runtime errors after each scenario. On native, record
  visible runtime errors or unexpected termination. Capture only sanitized
  screenshots or short recordings.

## Prioritized scenarios

### P0 — Core help and dismissal (native and browser)

**M01 — Help coverage, trigger, and content**

1. Open each in-scope dialog: Attributes, Text Settings, Integer Settings,
   Number Settings, Currency Settings, Choice Settings, and Date Settings.
2. Activate the visible `?` icon; close it, then reopen with F1. Repeat the
   icon/F1 checks for the topmost dialog when it is nested over Attributes.
3. Confirm help is for the active dialog, explains what to enter and where,
   and the `?` icon is visibly actionable. For the six settings dialogs,
   confirm former inline guidance is present in help and absent from the
   dialog body (including any Date pattern/example guidance that is moved).

**Expected:** Each listed dialog has its own built-in guidance; both triggers
open it. Existing settings guidance is moved, not duplicated inline. Record any
dialog whose help is missing, mismatched, unreadable, or still duplicated.

**M02 — Toggle and Escape precedence**

1. With help open, activate `?` again, then reopen help and press Escape.
2. Reopen the settings dialog if needed and press Escape with help closed.
3. Repeat with a nested settings dialog active over Attributes.

**Expected:** The icon and Escape close only help. Escape with help open does
not cancel the dialog; with help already closed, the dialog retains its
existing Escape behavior. In a nested flow, the topmost dialog handles F1 and
Escape first; the underlying editor stays open.

**M03 — Outside click, complete click-through, and modal boundary**

1. Open help and click a field in the active dialog. Observe both the help
   dismissal and the field's normal response (focus/edit); check the underlying
   dialog/workspace did not receive the click.
2. Reopen help. Click Save using a complete pointer press **and release**.
   Confirm the normal Save action occurs exactly once. For settings dialogs,
   confirm the usual child-to-parent staging behavior; do not mistake staging
   for committing the parent definition.
3. Reopen help and press/release on `?` itself. Confirm the help closes and
   does not reopen on release or activate twice.
4. Where the active dialog has an edit control or nested settings button,
   click it outside the help and confirm the same full press/release opens or
   focuses that intended control once, without acting on an obscured parent.

**Expected:** The same outside click dismisses help and reaches its target
within the active dialog. It is neither swallowed nor delivered to an
underlying modal/workspace. Save/edit actions happen once; `?` does not
reopen due to release handling.

### P1 — Layout, focus, and draft safety (native and browser)

**M04 — Placement and clipping**

1. Open help at a roomy size; compare it with the icon.
2. Repeat near the right and lower viewport/window edges, and at the smallest
   reachable viewport/window. Use long guidance where available.

**Expected:** Help appears below the icon, with 4–8 px spacing, right edge
aligned to the icon, and approximate width 250–350 px. When space is
insufficient it remains in place and only the visible portion is shown: no
repositioning or internal scroll. Record viewport bounds and any clipped text
or controls.

**M05 — Focus and keyboard access**

1. Navigate to the `?` icon using the supported keyboard navigation and check
   its visible focus indicator. Activate it by keyboard; press F1 with the
   dialog active and with focus on a field/action.
2. With help open, use Tab, Shift+Tab, Enter, Space, and Escape as applicable.
   Check focus remains visible and within the active modal; then dismiss help
   and check focus remains usable/restores appropriately.
3. Repeat in a nested settings dialog. Try keyboard interaction with the
   obscured parent/workspace while the child is active.

**Expected:** The icon can be reached and operated by keyboard; F1 opens help
for the active dialog without disrupting its draft or routing to the parent.
Help does not create a focus trap or allow keyboard input to escape the active
modal. Escape closes help first. Record any key behavior that differs from the
approved dialog shortcut contract.

**M06 — Draft preservation and normal outside actions**

1. Change one or more settings fields without saving. Open and close help by
   `?`, F1, clicking outside onto a non-destructive field, and Escape; inspect
   the draft after each.
2. Use outside click on Save and verify the dialog's ordinary save/staging
   result. Separately use Cancel and verify the ordinary cancel result.

**Expected:** Opening/closing help alone changes neither draft, validation,
save/cancel, nor navigation state. Outside clicks still perform their normal
control action. Cancel/save semantics remain those of the dialog, including
child settings being staged until the parent is saved.

### P2 — Scope and accessibility (native and browser)

**M07 — Explicitly excluded dialogs**

Open Yes/No Settings, an attribute value dialog, and one representative other
out-of-scope dialog. Check that D021 has not added a help icon, F1 help, or
tooltip there. Exercise only the relevant ordinary open/close path.

**Expected:** No new D021 help appears in excluded dialogs; existing behavior
is not disrupted.

**M08 — Accessibility observation**

With a supported screen reader available, record its name/version and target.
Navigate to the help icon and open/close help; inspect announced name/role,
guidance, field labels, focus order, and whether modal/background content is
distinguished. Check that clipped guidance is not announced as misleadingly
complete and that Save/help actions are discoverable.

**Expected:** Record observable output only. If no screen reader or
accessibility inspection capability is available, mark this scenario
**blocked** (or **untested** if not attempted); do not infer accessibility
support from keyboard or visual checks.

## Defect evidence and reporting

For each failure include scenario ID, target and versions, starting state,
exact steps (including pointer press/release when relevant), observed versus
expected result, severity, and sanitized screenshot/console/runtime evidence.
Classify inability to use/close help, lost data, or input escaping a modal as
Blocker; incorrect save/cancel or inaccessible core action as High; confusing
recoverable or layout issues as Medium; minor visual/copy issues as Low.
State explicitly which scenarios remain blocked or untested. No accessibility
completion claim is permitted without supported assistive-technology evidence.

## Known blockers / not yet verified

- The approved product notes report that implementation and manual execution
  have not occurred. Source inspection likewise did not establish mounted
  D021 tooltips; the plan must wait for an implementation build.
- No build/commit, native run, browser run, browser version, or screenshot was
  supplied for this planning request. All scenarios above remain **planned**,
  not results.
- Screen-reader availability is unknown. Treat M08 as blocked if the supported
  screen reader/inspection environment is unavailable at execution time.
