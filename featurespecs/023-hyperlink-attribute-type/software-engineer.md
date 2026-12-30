# Software engineer results

## 2026-12-29 — Direct Tree-card editing

**Status:** Implemented and automated checks passed. Manual native/browser
interaction remains unverified.

- Added an edit target for the displayed first-visible Hyperlink description,
  including when the description is blank. Pointer and Space activation route
  into the existing direct editor, and opening cancels pending Tree hold/drag
  state.
- Direct Save commits the description and URL as one undoable edit; Cancel
  discards the draft. The originating Tree control is retained for focus
  restoration.
- Event path: Tree label emits `org_chart::Event::EditHyperlink` →
  `ViewEvent::Tree` maps to `workspace::Message::Tree` →
  `WorkspaceState::update_chart` handles the intent and delegates to
  `edit_attribute` → editor Save commits through the existing workspace
  coordinator.
- Removed a duplicate app-level test and corrected the remaining test to run
  in Tree mode, matching the real interaction guard.
- Checks: focused Tree editor and label tests passed; full suite passed
  (162 library, 413 binary, 2 integration); WASM check and `git diff --check`
  passed.

**Outstanding:** Perform manual native/browser checks for pointer and keyboard
activation, focus return, drag/hold cancellation, responsive layout, and
accessibility. Grid pointer editing, context-menu Open link, platform opening,
and clipboard behavior remain outside this slice.

## 2026-12-29 — Browser file and Tree regression

**Status:** Fixed; user browser retest remains outstanding.

- Browser file callbacks now notify the application directly instead of
  relying on periodic polling. The existing workspace handlers consume the
  tagged results and preserve their cancellation, error, and stale-result guards.
- Tree interactions use Iced's cross-platform clock instead of a standard
  library clock that panics on WebAssembly.
- Added a focused test for buffered and live notifications and a disconnected
  listener. The full Rust suite passed (162 library, 414 binary, 2 integration),
  as did the 16 browser bridge tests, formatting and `git diff --check`.
- In isolated headless Chrome, opening a JSON fixture displayed the Grid and
  attribute editor, switching to Tree and hovering a card did not panic,
  workbook import displayed the Grid, cancelling Open restored the editor, and
  invalid JSON displayed an error. A simulated browser Save As cancellation
  also restored editor interaction.

**Outstanding:** Retest in the user's browser with their project. File-system
picker and save behavior were not manually verified on all supported browsers.

## 2026-12-29 — Hyperlink editing report

**Status:** Investigation in progress; the reported interaction needs
clarification.

- Grid pointer activation is not yet implemented: a click selects and focuses
  the cell, while Space opens the editor. Tree direct editing is limited to the
  first visible attribute; other links use the work-package editor.
- Fifteen existing Hyperlink-focused binary tests pass. They do not establish
  that the user's native or browser interaction works.
- Grid pointer editing remains planned alongside distinct Ctrl-click behavior;
  no implementation changes were made during this investigation.

## 2026-12-29 — Grid pointer routing investigation

**Status:** Blocked pending a verified modifier-routing design; no production
code changed.

- The existing Grid mouse area emits selection without pointer-time modifiers.
  Replacing it directly with an edit event would also edit on Ctrl-click.
- The architect recommends a typed activation routed through the table and
  workspace, with separate edit and open branches after selection and draft
  validation. Platform link opening is not yet implemented.
- The locked Windows and web backends refresh modifier state before a pointer
  press, but only publish a modifier change when their cached state changes.
  A newly mounted tracker can therefore miss the current state; overlays can
  also affect which events reach a root tracker. Source inspection does not
  establish reliable delivery through the actual Iced application.
- A non-launching native/browser input probe is still needed for modifier
  ordering, focus changes, overlays, and remounts. No platform experiment or
  new tests were run in this investigation.

**Outstanding:** Verify the input route, implement normal-click editing without
misrouting Ctrl-click, and complete the separately planned link-opening work.

## 2026-12-29 — Link activation proposal

**Status:** Discussion; no change to approved scope or application code.

- A double-click includes a first click, so immediate single-click editing
  would open the dialog before a second click could activate the cell. Waiting
  to distinguish the gestures would delay editing.
- Recommend immediate single-click editing and the already-approved, labeled
  Open link action in the editor; keep the separate Grid and Tree context-menu
  actions for opening committed links.
- Platform launch and browser user-activation behavior still require
  verification. Replacing the approved Ctrl-click gesture requires a product
  decision.

## 2026-12-29 — Separate open button proposal

**Status:** Proposed by user; scope change awaits confirmation.

- The user suggests an open button beside the hyperlink description: clicking
  the description edits the pair; clicking the button opens the URL.
- Recommend distinct keyboard-accessible edit and open targets, including an
  edit target for a blank description, existing selection and invalid-draft
  guards, and actionable feedback for an empty URL or failed launch.
- Confirm whether this replaces Ctrl-click in both Grid and Tree. Browser
  user-activation and platform launch behavior still need verification.

## 2026-12-29 — Separate Hyperlink open button

**Status:** Implemented for the approved interaction; actual platform
navigation and accessibility verification remain outstanding.

- Clicking the Grid or first-visible Tree description opens its editor.
  The adjacent button opens the committed URL; the editor's Open action uses
  the current URL draft without saving it. Empty or invalid URLs and platform
  failures are reported. Selection and invalid-inline-draft guards remain in
  the workspace.
- The Grid and Tree controls emit typed `OpenHyperlink` events through
  `view::route_event` and `App::update` to their workspace handlers, which
  delegate to `open_committed_hyperlink`. Editor Open routes its typed outcome
  through the value editor to the same validated platform adapter. Tree child
  controls retain independent keyboard focus; opening cancels pending Tree
  press/drag state.
- Changed application files: `Cargo.toml`, `src/startup.rs`,
  `src/app/tests.rs`, `src/app/workspace/chart.rs`,
  `src/app/workspace/table/events.rs`, `src/app/workspace/value_editor.rs`,
  `src/ui/components/mod.rs`, `src/ui/components/stdwidget_dialog.rs`,
  `src/ui/components/stdwidget_hyperlink.rs`,
  `src/ui/components/stdwidget_hyperlink_editor.rs`,
  `src/ui/components/stdwidget_value_editor.rs`,
  `src/ui/components/stdwidget_wbs_table.rs`, `src/view/mod.rs`,
  `src/view/org_chart.rs`, `web/bootstrap.js`, and `web/bootstrap.test.js`.
  Updated `README.md`, the feature scope, implementation plan, and manual
  tests. Existing architect notes were preserved.
- Checks passed: 419 binary tests, 17 browser bridge tests, WebAssembly check,
  production Trunk build, native Clippy with existing warnings, formatting,
  and `git diff --check`. In isolated headless Chrome, Grid and Tree pointer
  actions, Tree Space activation, and editor draft Open reached a stub bridge
  with the expected URLs and active user gestures; the probe opened only
  isolated `about:blank` windows, not HTTPS destinations.
- A fresh native Cargo check passed, and the earlier Rust diagnostics in
  VS Code Problems cleared. Unrelated Markdown diagnostics remain.

**Outstanding:** Verify Windows default-browser handoff and real HTTPS
navigation in supported browsers, including popup-blocked feedback, keyboard
focus, and assistive technology. No trusted HTTPS loopback target was available
for an actual navigation check. Grid and Tree context-menu actions and Ctrl+K
clipboard integration remain later feature scope.

## 2026-12-29 — Editor open icon

**Status:** Implemented; native and browser visual and accessibility checks
remain outstanding.

- Replaced the editor's separate Open link button with the shared Grid/Tree
  icon beside the description field. Its tooltip and Space activation use the
  existing shared control. It still opens the current URL draft without saving
  or closing the editor.
- The icon emits `hyperlink_editor::Event::Open`; the value editor maps the
  resulting `Outcome::Open` to `Outcome::OpenHyperlink`, and the workspace
  passes the draft URL to the existing validated platform adapter.
- Changed `src/ui/components/stdwidget_hyperlink.rs`,
  `src/ui/components/stdwidget_hyperlink_editor.rs`, `README.md`, and this
  feature's scope, implementation plan, manual tests, and results.
- Checks passed: six focused Hyperlink widget/editor tests, 420 binary tests,
  WebAssembly check, formatting, and `git diff --check`. The new widget test
  checks placement and pointer/Space activation. Existing warnings remain.

**Outstanding:** Manually check the layout, tooltip, keyboard focus, and
assistive technology on supported native and browser platforms, including a
narrow viewport and validation errors. The earlier real-navigation feasibility
checks remain outstanding.

## 2026-12-29 — URL-field open icon and prefix decision

**Status:** Icon moved beside the URL input. Automatic prefixing is blocked
pending a decision about URLs that already have a different scheme.

- The icon retains the existing typed Open event, current-draft behavior,
  tooltip, and keyboard activation. Documentation now describes its new
  position.
- Existing validation rejects non-HTTPS schemes. Blindly prefixing
  `http://example.com` produces `https://http://example.com`, whose host is
  `http`, not `example.com`. Ask whether to replace an HTTP scheme with HTTPS
  or reject it before implementing normalization; preserve the existing empty
  URL behavior and strict persisted-value validation.
- Five focused editor tests, `cargo fmt --all -- --check`, and
  `git diff --check` passed. Native and browser visual and accessibility
  checks remain outstanding.

## 2026-12-29 — HTTPS prefixing

**Status:** Implemented after the user confirmed explicit HTTP URLs must be
rejected. Native and browser visual verification remains outstanding.

- The editor adds `https://` to nonempty scheme-less input on URL blur, Save,
  or Open. Existing HTTPS and empty values remain unchanged; explicit
  non-HTTPS schemes are rejected without rewriting. The final URL is still
  subject to the 2,048-byte limit and existing domain validation.
- The URL input and open icon emit typed editor events through the value editor
  and workspace. Save stages or commits the normalized value through existing
  routes; Open passes the normalized draft to the validated platform adapter
  without saving. Persisted-value validation is unchanged.
- Changed `src/ui/components/stdwidget_hyperlink_editor.rs`,
  `src/app/tests.rs`, `README.md`, and this feature's scope, implementation
  plan, manual tests, and results.
- Eight focused editor tests, the 423-test binary suite, WebAssembly check,
  formatting, and `git diff --check` passed. After updating the direct-editor
  integration test, that test also passed separately. The cases cover
  prefixing, non-HTTPS rejection, empty input, stale blur, Save/Open, exact
  length boundaries, and normalized commit and undo.

**Outstanding:** Manually verify the URL field, icon, blur, focus, errors, and
actual link opening on supported native and browser platforms. An ambiguous
single-label host with a port requires an explicit `https://`.

## 2026-12-29 — User-requested closure

**Status:** Closed administratively at the user's request; the original
completion gate has not been met.

- Grid and Tree context-menu link choices and Ctrl+K clipboard integration
  remain unimplemented.
- Actual Windows and browser HTTPS navigation, popup behavior, and
  accessibility remain unverified. Prior automated and isolated probe results
  are recorded above; no new tests were run for this documentation change.
- Updated the feature scope and implementation-plan statuses without claiming
  the outstanding acceptance criteria or platform checks passed.

## 2026-12-29 — Reopened for remaining work

**Status:** Reopened at the user's request. The separate Grid and Tree
context-menu link choices are the next implementation slice; their architecture
is being resolved before code changes.

- Updated the scope and implementation-plan statuses. No application code was
changed in this step.
- Ctrl+K clipboard integration and the previously recorded platform and
accessibility verification remain outstanding.

## 2026-12-29 — Grid and Tree context-menu link choices

**Status:** Implemented; interactive platform and accessibility verification
remain outstanding. Feature 023 remains open.

- Kept separate Grid and Tree menu state and presentation. Each offers a
  keyboard-navigable list of Hyperlink attributes, including hidden attributes
  and empty values. Grid insertion now resolves the menu's stable package ID.
- A selected choice travels from its own menu through the corresponding view
  event and workspace outcome to a fresh committed-value lookup and synchronous
  platform launch. Same-row inline drafts remain untouched; invalid cross-row
  drafts block the menu. Rendered menu events carry their menu session.
- Added focused state and application routing tests, including hidden empty
  links, draft preservation, changed selection, and stale rendered events.
- The architecture review identified a Tree keyboard-routing risk. Both menus
  now capture menu keys before focused background controls; a focused-widget
  regression test verifies that Space produces only the Tree menu event.
- Validation: 431 binary tests passed, WebAssembly check passed, native Clippy
  completed with warnings, formatting and `git diff --check` passed, and the
  Problems panel reported no errors in the changed Rust files.
- Outstanding: verify pointer and keyboard interaction, scrolling and focus at
  small viewports, real Windows/browser launch and popup behavior, and
  accessibility. Ctrl+K clipboard integration remains a separate slice.

## 2026-12-29 — Ctrl+K clipboard slice started

**Status:** Architecture specified; platform feasibility remains blocked
pending authorization for isolated clipboard experiments. No clipboard
implementation changes have been made.

- Confirmed that Iced's native clipboard adapter converts read errors to
  `None`, so it cannot distinguish an unavailable clipboard from empty data.
- The approved plan requires actual input-route and browser-permission
  verification before completing platform integration. No system clipboard
  contents were read or changed.
- Baseline: eight hyperlink-editor tests passed.
- Architecture proposes a native Iced read and a gesture-time browser bridge,
  guarded by editor session, request identity, and URL revision. Real
  shortcut delivery, permission behavior, and event ordering remain unverified.
- Outstanding: obtain authorization for isolated clipboard experiments,
  verify the adapter and gesture path, then implement request/session guards,
  validation, feedback, and focused tests.

## 2026-12-30 — Authorized clipboard feasibility probe

**Status:** Preliminary browser API probe passed; end-to-end feasibility remains
open. No application clipboard implementation was added.

- With user authorization, tested disposable clipboard values. On Windows
  10.0.26200, PowerShell clipboard read-back matched the test URL and invalid
  text; this does not establish native Iced keyboard or clipboard routing. The
  Windows clipboard was left containing the test URL.
- Built the actual WASM application and opened its Hyperlink editor in isolated
  headless Chrome 159.0.8154.113 and Edge 159.0.4402.78 profiles. A temporary
  canvas keydown listener invoked `navigator.clipboard.readText()` synchronously
  on CDP-dispatched Ctrl+K. Both browsers reported trusted events with active
  user activation; browser-controlled clipboard text matched valid, invalid,
  and empty test inputs, and a denied read rejected with `NotAllowedError`.
- The probe intercepted the key before Iced and used headless browser input;
  it does not establish physical shortcut delivery, Iced event ordering,
  native routing, accessibility, or real permission prompt behavior. Headless
  browser clipboards were separate from the Windows clipboard. Firefox was not
  found at the checked standard installation path.
- Outstanding: architecture review of the unverified browser ordering and
  native Iced route, followed by implementation only when the approved
  feasibility gate is resolved.

## 2026-12-30 — Native clipboard ordering blocker

**Status:** In progress, blocked on ordering. Ctrl+K is disconnected on
native and remains unimplemented on the browser; this feature is not complete.

- Added experimental session/request guards, URL validation and feedback,
  clipboard task routing, and focused state and direct/nested routing tests.
  The experimental shortcut is deliberately not attached to the live panel.
  Grid and Tree retain separate context menus and share only the low-level
  keyboard interceptor.
- The attempted event path is modal keyboard interceptor -> hyperlink event ->
  value-editor event -> view/root -> workspace -> clipboard task -> the same
  child. The native event loop can put an asynchronous result before an
  earlier queued widget Save or Cancel; session and request IDs alone do not
  establish their physical order.
- Architecture conditionally recommends instead reading the native clipboard
  synchronously inside the modal widget event, with a session-stamped in-band
  result and an in-band Escape path. This requires actual Iced batch-order
  tests, careful handling of queued cancellation and overlays, and review of
  the synchronous read's latency and allocation behavior. It has not been
  implemented or verified. Browser correlation remains a separate blocker.
- This increment touched `src/ui/components/stdwidget_keyboard.rs`,
  `src/ui/components/mod.rs`, `src/ui/components/stdwidget_hyperlink_editor.rs`,
  `src/ui/components/stdwidget_value_editor.rs`,
  `src/ui/components/stdwidget_wbs_table.rs`,
  `src/view/org_chart/context_menu.rs`, `src/app/workspace/value_editor.rs`,
  and `src/app/tests.rs`, plus the feature's architect, test and engineering
  handoffs. Earlier uncommitted feature changes remain in the worktree.
- Checks passed: 437 binary tests, WASM check, native Clippy, formatting and
  `git diff --check`. Clippy and WASM check report warnings, including an
  unused experimental request variant while the shortcut is disconnected.
  Problems reports no errors in the checked Rust files.

**Outstanding:** Resolve and implement the native ordering design, verify
real Windows keyboard and clipboard behavior and accessibility, and separately
resolve and verify browser clipboard ordering. Existing automated tests do
not prove actual queued Iced event ordering or physical keyboard delivery.

## 2026-12-30 — Simplified Ctrl+K clipboard integration

**Status:** Implemented after the user accepted timing edge cases. Physical
native interaction and supported-browser/accessibility verification remain.

- Native Ctrl+K reads the standard clipboard directly in the active hyperlink
  widget; the resulting session-stamped event goes through the value editor,
  view, app and workspace back to the hyperlink draft. The browser starts a
  clipboard read in the canvas keydown handler and routes the session-stamped
  result through an Iced subscription. Other editors do not start this read.
- Empty, unavailable, non-HTTPS and oversized values leave the URL unchanged
  with URL-field feedback. Clipboard contents are redacted from event debug
  output. A result from a closed or replaced editor is ignored.
- The browser read is asynchronous. A later edit may be overwritten or
  multiple quick reads may complete out of order; Save can occur before the
  read completes. The user accepted these edge cases in preference to a more
  complex protocol. Native reads may block briefly on clipboard access.
- Changed `src/ui/components/stdwidget_keyboard.rs`,
  `src/ui/components/stdwidget_hyperlink_editor.rs`,
  `src/ui/components/stdwidget_value_editor.rs`,
  `src/app/workspace/value_editor.rs`, `src/app/tests.rs`, `src/app.rs`,
  `src/startup.rs`, `web/bootstrap.js`, `web/bootstrap.test.js`, `README.md`,
  this feature's scope and implementation plan, and engineering, architecture
  and test handoffs.
- Checks passed: 438 binary tests, 18 browser helper tests, WASM check, native
  Clippy, formatting, `git diff --check`, and Problems for changed source
  files. Clippy and WASM check emitted existing warnings.
- In isolated headless Chrome 159 and Edge 159, CDP-dispatched Ctrl+K in the
  actual editor pasted a valid test URL. Invalid, empty, and denied clipboard
  reads retained it, confirmed through a stubbed editor Open action. These
  checks did not exercise physical keyboard input or real HTTPS navigation.
  Isolated browser profiles and build output were removed afterward.

**Outstanding:** Manually verify physical Ctrl+K, focus and feedback on native
and supported browsers, and complete previously outstanding navigation,
responsive layout and accessibility checks.
