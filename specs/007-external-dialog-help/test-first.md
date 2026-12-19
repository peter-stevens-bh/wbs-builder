# Stage 4 — Test-first definition

**Feature:** [external-dialog-help](./spec.md)
**Branch:** `007-external-dialog-help`
**Status:** Historical test-first record. Stage 5 Yes/No copy-source test and
the isolated selector are green; neither implements user-visible help. The
former gate language below is superseded by the approved implementation
direction and production-connected plan in [plan.md](./plan.md).

## Scope and evidence boundary

This definition follows the user-approved Stage 3 architecture
([architecture.md](./architecture.md), approved 2026-12-19). It preserves the
accepted right, left, then separate stacked-below placement order, the
no-safe-fit and unsafe-resize outcomes, and the requirement to preserve visible
validation and the draft.

Optional unavailable-help feedback is omitted as an engineering default, not
a separately approved status design. The isolated placement-policy test below
checks only candidate precedence; it does not establish actual safe fit or
rendered unavailable behavior.

## Historical isolated selector step (completed)

The Stage 4 proposal started with the **pure placement-selection policy**, before a dialog is
migrated, a help panel is rendered, or viewport geometry is measured. Given
candidate results already classified by a separate fit evaluation as safe or
unsafe, select the first safe candidate in the approved order: right, left,
below. If none is safe, return no placement. The test must not define how
“usable,” “safe,” or “fits” is measured, set dimensions or viewport minima,
or claim that real geometry has been validated.

This seam is independent of the help-content inventory. It does **not** prove
the fit evaluator, dialog view, accessibility, or runtime layout. The
inventory and core UX are approved; actual dialog tests are the next
production-connected implementation work. Use a simple reasonable fit check
grounded in current layout and preserve visible validation; do not invent
detailed thresholds or use the historical oracle.

### First test and observed red/green

- **Location:** `src/ui/components/stdwidget_dialog_help.rs`, registered for
  production and tests in `src/ui/components/mod.rs`. In Stage 4 the module
  was test-only and the temporary selector stub panicked explicitly.
- **Test:** `selects_first_safe_placement_in_approved_order`.
- **Observable inputs:** candidate safety results, with no dimensions:
  1. right, left, and below are safe;
  2. right is unsafe while left and below are safe;
  3. right and left are unsafe while below is safe;
  4. all three are unsafe.
- **Assertions:** the selected placement is respectively right, left, below,
  and none. For the all-unsafe case, assert only that the selector produces no
  placement; do not assert whether UI feedback is displayed or omitted.
- **Observed red (2026-12-19):** the targeted test compiled and executed,
  then panicked at the stub with `not implemented: placement selection is not
  implemented`. Result: 0 passed, 1 failed, 192 filtered out; exit 101.
  The first case reaches the stub, so later assertions have not yet executed.
- **Command (PowerShell):** `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder selects_first_safe_placement_in_approved_order`.
- **Observed green (2026-12-19):** the same command passed: 1 passed,
  0 failed, 192 filtered out, exit 0. All four assertions completed.
- **Regression and production checks (2026-12-19):**
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder` passed: 193
  passed, 0 failed, exit 0; `$env:CARGO_INCREMENTAL='0'; cargo check --bin wbs-builder`
  passed, exit 0. After `rustfmt --edition 2024 src/ui/components/stdwidget_dialog_help.rs`,
  `$env:CARGO_INCREMENTAL='0'; cargo fmt --check` passed, exit 0.
- **Temporary lint treatment:** `dead_code` is allowed only on the selector
  and its result enum because this production policy intentionally has no
  caller until the later help UI gates. It is not test-only.

The test exercises the **choice among pre-evaluated placement candidates**.
It does not implement or test unavailable-help UI, actual fit geometry,
validation visibility, resize behavior, or a feedback decision.

## Yes/No copy preparation — observed red and green

The user approved the inventory classification and continuation, and
authorized this bounded test-first step. The planned component-local
immutable source must return the two existing Yes/No instructional strings
exactly and in their existing order. The current view now consumes that source
while retaining the existing inline text-widget construction.

- **Location/test:** `src/ui/components/stdwidget_boolean_settings.rs`,
  `instructional_copy_preserves_existing_text_and_order`. The Stage 4
  `#[cfg(test)]` source stub panicked; Stage 5 replaced it with a
  production-compiled component-local immutable source.
- **Observed red (2026-12-19):** PowerShell
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder instructional_copy_preserves_existing_text_and_order`
  compiled and ran, then panicked with `not implemented: Boolean settings
  instructional copy source is not implemented`: 0 passed, 1 failed,
  193 filtered out, exit 101. At red the assertion had not compared the copy.
- **Observed green (2026-12-19):** the same command passed: 1 passed,
  0 failed, 193 filtered out, exit 0.
- **Regression checks (2026-12-19):**
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder ui::components::stdwidget_boolean_settings::tests`
  passed: 2 passed, 0 failed, 192 filtered out, exit 0;
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder` passed:
  194 passed, 0 failed, 0 filtered out, exit 0;
  `$env:CARGO_INCREMENTAL='0'; cargo fmt --check` passed, exit 0; and
  `git --no-pager diff --check` passed, exit 0.
- **Coverage:** the test establishes exact source values and order, not
  rendered text or layout. No established reliable view-text assertion
  helper was found, so no new abstraction, dependency or view test was added.
  The source diff shows the view uses the two values in the existing widget
  order with the same size, color and surrounding spacing. This is source-diff
  evidence, not rendered-view verification; native and browser manual
  verification remains outstanding.
- **Boundary:** stop after this preparation. No instructional text was
  migrated, and no icon, help UI, event/routing change, fit geometry or
  feedback decision was added.

## T-01 production-route request/close — observed red, implementation pending

- **Rerun and T-02 stop (2026-12-19):** With `CARGO_INCREMENTAL=0`, the exact
  target below still fails with `Closed` versus `Checking`: 0 passed, 1 failed,
  194 filtered, exit 101. No transition or user-facing help was added solely
  to make it green. The binary suite has the same single failure: 194 passed,
  1 failed, exit 101. Focused `stdwidget_boolean_settings::tests` passed
  2 tests, `boolean_settings_dialog_routes_through_application_and_saves`
  passed 1, and `stdwidget_attribute_editor::tests` passed 31.
  `cargo fmt --check` and `git diff --check` passed.
- **Technical blocker:** `responsive` receives the available size before
  the independently laid-out `Stack` layers have child bounds; the Boolean
  child is nested inside a fixed-width stack and its scrollable, content-sized
  panel can clip validation. A viewport-only check is not proof of safe
  placement. A measured composite or equivalent must establish actual
  geometry, clipping, event routing and resize behavior before showing help.
  No such mechanism was implemented or verified in this step. This is not
  an assertion that Iced's advanced API cannot support it.
- **Boundary:** Inline copy, existing validation and draft behavior remain
  unchanged. There is no `?`, external panel, fit decision, focus/Task
  mapping or resize closure. Native/browser manual and accessibility checks
  remain outstanding; the historical oracle is not approved.

- **Architecture follow-up (2026-12-19):** The old nested arrangement is no
  longer the proposed implementation. The active settings child will be
  lifted to a sibling in a renderer-generic viewport `advanced::Widget`
  composite. Its `Widget::layout` measures the real child/help `Node`s with
  current `layout::Limits`, chooses right/left/below and returns actual
  positioned nodes; no-fit returns a zero-sized help node. This uses
  installed Iced 0.14 `Widget::layout`, `Layout::{bounds, children}`,
  `Node::{with_children, move_to}`, and `Limits::{max, shrink}`; the detailed
  source paths, coordinate-space explanation, renderer bounds, modal render
  order, resize route, and Task boundary are in
  [architecture.md](./architecture.md#engineering-resolution-of-the-t-02-layout-blocker-2026-12-19).
  This resolves the design question but does not prove a composite, tests,
  pointer/focus routing, resize behavior, or target support. The T-01 app
  test is a genuine useful state/routing boundary: its Request/Close
  assertions can pass by implementing `Closed -> Checking -> Closed` while
  retaining the invalid draft/errors. `Checking` is a request intent, not an
  async result or visual-fit assertion. T-02 separately proves production
  rendered geometry with real layout tests. No application code or tests
  were changed by this follow-up.

- **Location/test:** `src/app/tests.rs`,
  `boolean_help_request_and_close_route_without_changing_invalid_child_state`.
  The test sends the production Boolean `Event::Help(Request/Close)` using
  `App::update(Message::View(ViewEvent::Definition(...)))`, through
  `view::route_event`, workspace modal dispatch, definitions editor, and the
  active Boolean settings owner.
- **Precondition and observations:** the test opens the Yes/No child, sets
  `"not a Yes/No value"`, blurs it, and attempts Save to establish a touched
  invalid draft and its two existing error observations. It snapshots the
  default string, dialog error, touched flag and field error through the
  production `boolean_help_state` query intended for viewport-level shell
  composition. After Request it asserts that those values are unchanged and
  the attributes modal remains open, then expects `Checking`. It subsequently
  sends Close and expects `Closed`, unchanged invalid state and the active
  Boolean child retained. The project definition's default remains empty.
- **Minimal red seam:** added production `HelpEvent`, `HelpPhase`, and the
  shell-facing state query, initialized to `Closed`. The current Boolean
  update recognizes the event without changing its state; this preserves
  existing draft/validation behavior but deliberately does not implement the
  transition. No `?` widget, external panel, fit classifier/result, or
  test-only event/rendering path was added.
- **Observed red (2026-12-19):** exact command:
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder boolean_help_request_and_close_route_without_changing_invalid_child_state`
  compiled and ran 1 test; result: 0 passed, 1 failed, 194 filtered out,
  exit 101. The draft/error preservation assertions after Request completed;
  the intended failure was `left: Closed`, `right: Checking` at
  `src/app/tests.rs:613`. The test stopped there, so its Close/invalidation
  assertions have **not** yet run. This is red evidence for the missing
  production transition, not a feature pass.
- **Formatting and diff checks:** after applying rustfmt's suggested wrapping,
  `$env:CARGO_INCREMENTAL='0'; cargo fmt --check` passed, exit 0.
  `git diff --check` passed, exit 0.
- **Limitations:** no focused runtime focus operation is emitted by this
  pending-state stub. The test verifies that the active child/modal remains
  present, but does not claim native widget focus, panel visibility, layout
  fit, request invalidation after a successful pending transition, resize,
  keyboard/pointer behavior, or accessibility. The panel's closed-while-
  checking rendering assertion belongs with T-02, when a real panel query and
  production composition exist; asserting the current absent panel here
  would only test unchanged UI.

**Next step:** first implement the Boolean owner transition/close invalidation
and rerun the exact target; this is a useful production-route state boundary,
not feature completion. Then implement the measured sibling composition and
prove it using actual Elements, `Tree`, `layout::Limits` and returned node
bounds. Do not mark T-02 green on viewport-only fit or a disconnected
controller.

## Later focused test map

These are test intents and ownership boundaries, not a task list or approval
to write tests now. For any UI/state assertion, use observable behavior and
preserve the existing dialog's state; do not test framework internals or infer
geometry from arbitrary constants.

| Focus | Smallest useful test surface and observable assertions | Acceptance mapping |
|---|---|---|
| Placement precedence (first step) | Pure selector with safe-candidate inputs; right, then left, then below, or no placement. No numeric fit threshold. | AC-2, AC-3 |
| Help/no-help, initial state, inline content | View tests check approved help is absent inline, `?` appears only where help exists, and help starts hidden. Preserve non-help text and conditional wording. | AC-1, AC-2, SC-001 |
| Request and dismissal | Component/widget tests for pointer and keyboard request, external placement, and Close/dismissal. Assert help visibility changes, non-help dialog contents and draft do not, and the same dialog-specific help is shown. Runtime event capture and single-delivery behavior need supported-target verification. | AC-2, AC-4, AC-5 |
| Visible validation / untouched invalid | Establish an actual visible error through the existing dialog validation path before requesting help; assert the same error remains visible and unchanged while help opens or is dismissed. Include an untouched required field that becomes invalid on whole-draft Save only where that is the existing contract; do not silently make it “touched.” | AC-3, AC-6 |
| Correction | With a visible validation error, correct the source field through its normal edit/blur path; assert existing validation clears or updates normally and help neither restores a stale error nor changes the draft. Also verify help does not suppress dependent revalidation. | AC-2, AC-6 |
| Cancel and staged edits | App-level Save/Cancel test with an unsaved draft and help requested: dismissing help alone does not commit or discard; parent Cancel retains its current semantics and original domain data remains unchanged. Invalid Save closes help only if the approved UX path is implemented, retains draft/errors, and leaves parent focus/error handling in control. | AC-3, AC-5, AC-6 |
| No safe fit | Use the production fit decision; assert activation leaves help closed and preserves dialog, draft, and visible validation. Make no assertion about optional feedback. | AC-3, AC-6, SC-003 |
| Stale measurement/result | Not applicable to the selected synchronous `Widget::layout` design: it has no completion event or stale result. If a later change introduces delayed work, add success/failure-after-close/reopen tests with a real active-child guard. | AC-2, AC-3, AC-6 |
| Resize while open | Automated routing test closes requested/open help on the real resize path; actual layout test independently proves an unsafe current candidate draws no panel. Assert parent/draft/errors remain. This is not a stale-geometry completion test. | AC-3, AC-6, SC-003 |
| No-help regression and modal isolation | App routing tests assert help-specific messages reach only the active owner; unrelated background/modal messages remain blocked, a child help event is not sent to its parent controller, and no-help dialogs preserve their existing behavior. | AC-1, AC-4, SC-001 |

### Automated versus manual evidence

Automated tests can prove pure selector ordering for injected candidate
results, component state transitions, typed event/task delegation, actual
measured widget geometry, and existing validation/draft preservation. No
active-instance/generation test is needed for synchronous layout. Task counts
alone do not prove a task is mapped to or handled by the correct owner.
Execute emitted messages and verify the delegated update where the test
surface supports it.

Native and browser manual sessions are still needed for actual viewport
measurements, right/left/below layout and resizing, event capture and pointer
single-delivery, scrolling boundaries, focus behavior, platform-specific
keyboard handling, screen-reader names/reading order/announcements, and
accessibility. Record tested target and dimensions; do not extrapolate a
minimum viewport from samples. Keyboard automation is not screen-reader
verification.

Constitution v3.2.0 separately requires a minimum physical screen diagonal of
17 inches and application support at 1280 x 720 logical-pixel viewports and
larger on native Windows and browser. Record physical diagonal and viewport
independently. Neither is a help-fit threshold, and this feature has not been
verified against either requirement on either target.

## Existing test and routing surfaces

- **Shared dialog component:** `src/ui/components/stdwidget_dialog.rs` contains
  shared panel layout, focus navigation, focus/blur operations, and focused
  layout/blur tests. It is the nearest existing surface for shared widget
  behavior, but the first pure selector test belongs beside the new help
  policy rather than adding unrelated cases here.
- **Definitions editor component:** `src/ui/components/stdwidget_attribute_editor.rs`
  owns the definitions draft, validation, `Event` dispatch, nested settings
  events, panel construction, and component tests. Its child event/task
  mappings are the production integration surface in the approved plan.
- **Workspace boundary:** `src/app/workspace/definitions_editor.rs` delegates
  definitions and nested child updates, blur collection, and focus tasks.
  `src/app/workspace.rs::WorkspaceState::update` applies modal guards and
  dispatches `Definition` and `ValueEditor` messages.
- **Root routing:** `src/view.rs::route_event`, `ShellView::view`, and
  `modal_overlay` map dialog view events into workspace events and compose
  modal layers. `src/app.rs::App::update`, `handle_event`, and key handling,
  with `src/app/events.rs` forwarding, are the root event/window routing
  surfaces. The architecture records that resize routing currently needs
  cross-target work; no existing help route is established.
- **Application regressions:** `src/app/tests.rs` covers modal isolation,
  draft save/cancel, nested event behavior, focus/task mappings, and stale
  import completion. These are precedents for application-level contracts,
  not proof that help routing exists.
- **Content-owning components:** the inventory classification is approved.
  The bounded copy preparation concerns only the Yes/No source; it does not
  add a help affordance or remove inline text.

## Historical stop condition and current next step

The selector red-to-green history is limited to the independently specified
policy; it does not establish UI fit. The Yes/No red-to-green extraction is
copy preparation only. Neither step establishes a new event-to-root path or
help UI. The former instruction to wait for feedback or further detailed
fit approval is superseded: the user authorized proceeding with engineering
defaults. Follow [plan.md](./plan.md) and [tasks.md](./tasks.md), beginning
with the actual Yes/No request ingress and visible external panel.

The selector green result must not be reported as proof of end-to-end
placement, no-safe-fit UI, feedback behavior, resize safety, or accessibility.
