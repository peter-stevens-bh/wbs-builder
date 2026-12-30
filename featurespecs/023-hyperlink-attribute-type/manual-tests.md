# Feature 023 — manual tests

**Status:** Planned; no tests have been run. Run after implementation and the
applicable product and architecture gates are resolved.

**Automated coverage gate:** Hyperlink-focused tests exist for validation,
conversion, transactions, undo, persistence, compatibility, and Excel
rejection. Confirm they pass for the tested build. This plan retains UI and
platform checks that unit tests alone cannot establish.

## Preparation

1. Repeat each case on Windows native and in current Edge, Chrome, and Firefox.
   Record unavailable targets as **blocked**.
2. Use a disposable project with two work packages and an ordinary attribute.
   Create two Hyperlink attributes in M01. Use copies for all files; do not
   overwrite real projects.
3. Prepare a benign, user-consented HTTPS target on loopback with two distinct
   URLs and a normally trusted test certificate. If unavailable, mark opening
   checks blocked; do not bypass certificate checks or change system trust.
4. Prepare a disposable save destination, an Excel workbook with a matching
   Hyperlink header, an invalid URL, and a valid HTTPS URL of exactly 2,048
   UTF-8 bytes. Do not open the long URL.
5. For each case record: ID, pass/fail/blocked/untested, build/commit, OS and
   scaling, browser/version/zoom, starting state, steps, result, relevant
   viewport dimensions, and sanitized evidence. Include screen-reader
   version when applicable. Do not capture credentials or unrelated data.

Use normal application/browser controls for failure tests. If an error cannot
be safely reproduced, mark it **blocked** and request a controlled fixture or
test hook; do not change system-wide security, file permissions, or real data.

## Approved decisions and remaining gates

The six follow-up decisions are recorded in [scope.md](./scope.md). The
360 × 320 content viewport is an approved target, not a demonstrated
capability. Verify the approved schema and old-reader policy through automated
tests; the user decided `C:/docs/file.txt` and `C:folder` are rejected as paths.
Platform and accessibility behavior remain unverified.

The approved scope allows only HTTPS URLs, limited to 2,048 UTF-8 bytes.
Do not remap Ctrl+K. A separate open button replaces Ctrl-click.
If safe activation, browser new-window behavior, or failure reporting cannot
be delivered, record evidence and escalate for a product decision.

## Test cases

### M01 — Attribute creation (AC-1)

1. Create and save two distinctly named Hyperlink definitions.
2. Inspect a new package's values. **Expect:** description and URL are empty.
3. Edit one package and save a different description/URL pair for each.
   Reopen it. **Expect:** both named pairs remain independent.

### M02 — Grid and Tree display (AC-3)

1. In Grid, normal-click a populated hyperlink on selected and unselected
   packages. **Expect:** each click opens the editor; an unselected package is
   selected first. No URL opens.
2. Repeat with a blank description, then click nearby unrelated space.
   **Expect:** the blank remains blank, its hit area opens the editor, and
   unrelated space does not.
3. In Tree, make a Hyperlink the first visible attribute and repeat steps 1–2.
   Put another Hyperlink later in the definition order and open the package
   editor. **Expect:** the card shows only the first visible attribute; the
   other link is available by attribute name in the package editor.

### M03 — Validation feedback (AC-2, AC-6, AC-7)

1. Open a Grid hyperlink. Check the title, persistent Description/URL labels,
   Description focus, and Save left of Cancel.
2. Enter a hostname without a scheme and blur the URL field. **Expect:**
   `https://` is added. Repeat with Save and Open without first blurring.
   Enter `http://example.com` and another malformed URL; blur and try Save.
   **Expect:** invalid input cannot be saved; red border and adjacent
   actionable text appear, and the draft remains open. HTTP is not rewritten
   or opened. An empty URL remains empty.
3. Correct the URL. **Expect:** the error clears. Cancel and reopen.
   **Expect:** the committed pair was not changed.

### M04 — Keyboard, modal, and focus (AC-7)

1. Open the editor and use Tab, Shift+Tab, Enter and Up/Down outside an open
   choice list. **Expect:** visible focus follows the dialog order and cycles
   within it; Enter moves forward.
2. Use Space on each focused action, reopening as needed. Try background
   pointer and keyboard input while the modal is open. **Expect:** the focused
   action activates and the background cannot be operated.
3. Scroll and move focus through fields and actions. Close editors opened from
   Grid, Tree and the package editor. **Expect:** focused controls remain
   visible and focus returns to the initiating control when available.
4. Press Escape in a nested child, then its parent. **Expect:** each press
   cancels only the active level.

### M05 — Ctrl+K (AC-4)

1. Open an editor with an existing URL. Copy a different loopback URL and
   press Ctrl+K. **Expect:** the whole draft URL is replaced.
2. Repeat with empty and invalid clipboard contents. **Expect:** an actionable
   URL error appears, the URL is unchanged, and nothing is committed.
3. If an isolated browser profile permits it, deny clipboard access and repeat;
   restore its settings afterward. **Expect:** feedback and unchanged draft.
   Otherwise mark denial blocked. Record shortcut interception and permission
   prompts; do not substitute another shortcut.

### M06 — Editing and undo interaction (AC-6, AC-8)

1. In Grid, change both fields and Save. Reopen, then change both and Cancel.
   **Expect:** Save commits the pair; Cancel leaves that committed pair.
2. Undo the Grid edit. **Expect:** both prior fields return together.
3. In Tree's package editor, save a hyperlink child, then Cancel the parent.
   **Expect:** committed values are unchanged. Repeat and Save the parent.
   **Expect:** the edited pair is visible after reopening.
4. Safely induce a parent-commit failure if possible. **Expect:** the parent
   and draft remain visible with an actionable error. Otherwise mark this
   UI-feedback check blocked.
5. Edit directly from a Tree card. **Expect:** Save commits one pair/undo unit,
   Cancel discards the draft, and failure keeps the draft with an error.

### M07 — Open links (AC-3, AC-5)

1. In Grid and Tree, activate the open button beside the loopback link on
   selected and unselected packages. **Expect:** an unselected package is
   selected first; the URL opens without an edit dialog. Repeat by keyboard.
2. Activate the editor's open icon beside the URL field by pointer and
   keyboard when draft and committed URLs match. **Expect:** its tooltip says
   Open link; it opens the URL without saving or closing.
3. Try an empty URL. **Expect:** “No URL is set” and no project change.
4. In a disposable browser profile, test popups allowed and blocked; restore
   settings afterward. **Expect:** a new browser window, or explicit failure
   feedback when observable. Record a tab or blocked popup as platform
   evidence, not as compliance. On native, record default-browser handoff and
   observable errors; handoff does not prove the destination loaded.
5. Safely test launch failure if reproducible; otherwise mark it blocked.
   Repeat Open link with a changed, cleared, and invalid draft URL. **Expect:**
   it opens the visible valid draft, never falls back to the saved URL, and
   reports empty or invalid URLs without changing the draft.

### M08 — Multiple-link keyboard access (AC-1, AC-3, AC-5)

1. Use the Context Menu key or Shift+F10 to open the separate Grid and Tree
   menus. Choose each named link, including an empty one, and dismiss without
   choosing.
2. Repeat with an invalid Grid inline draft. **Expect:** the intended link is
   unambiguous, empty URL feedback appears, focus returns, no duplicate
   edit/open occurs, and the invalid draft is preserved. The view menus remain
   separate.

### M09 — Long URL editing (AC-2)

1. Paste the prepared 2,048-byte HTTPS URL into the editor. Navigate to its
   end and edit it. **Expect:** the field remains usable and its end reachable.
2. Do not launch the long URL. Automated tests cover the byte-limit boundary.

### M10 — Save and open controls (AC-8)

1. Save As a new disposable file using the native/browser controls, then
   reopen it. **Expect:** the picker works and a hyperlink is visible and
   editable. Mark an unavailable picker blocked.

### M11 — Excel rejection feedback (AC-9)

1. Select the matching workbook through the import picker. **Expect:** a clear
   rejection is visible and the current project remains displayed. Mark an
   unavailable picker/workbook path blocked.

### M12 — Responsive layout (AC-7)

1. Measure the actual content viewport at normal size and the smallest
   reachable size. For browsers, record `window.innerWidth`, `innerHeight`,
   `devicePixelRatio`, zoom and workspace bounds. On Windows, record display
   scaling and outer/client bounds, excluding window chrome and app header.
2. Open the editor at each size with a long title, errors and URL; move focus
   through scrolled fields and actions. **Expect:** the dialog fits, content
   and focus remain reachable, and actions stay visible.
3. In Windows expanded mode, record actual outer and client dimensions
   separately; the current 520 × 320 outer minimum does not prove client size.
4. Test at the approved 360 × 320 content-pixel target. If unavailable, record
   the smallest measured content viewport, mark the target blocked, and
   escalate. Do not claim the target is supported before testing.

### M13 — Screen reader (AC-7)

1. With Windows Narrator, navigate the native editor and each supported
   browser editor, including fields, errors, actions and a nested child.
2. Record actual names, roles, values, error announcements, modal behavior and
   focus order. Mark unavailable combinations blocked or untested.
3. Do not claim screen-reader or accessibility compliance from keyboard
   testing alone.
