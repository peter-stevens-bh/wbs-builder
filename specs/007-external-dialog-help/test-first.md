# Stage 4 — Test-first definition

**Feature:** [external-dialog-help](./spec.md)
**Branch:** `007-external-dialog-help`
**Status:** Historical test-first record. Stage 5 Yes/No copy-source test and
the isolated selector are green; neither implements user-visible help. T-01's
Boolean request/close lifecycle and invalid-Save regression are green, with
the review fix reviewed without further findings; the lifecycle remains unwired to visible help.
The former gate language below is superseded by the approved
implementation direction and production-connected plan in [plan.md](./plan.md).
The T-02 interaction-routing reds recorded below are now green for a bounded,
unwired production `update` slice; no live application composition changed.
The later concurrent-touch regression below is red.

## Concurrent-touch P2 review regression (2026-12-20)

`ui::components::stdwidget_dialog_help::tests::measured_composite_concurrent_touch_releases_stay_with_pressed_control`
uses the real composite, real child Save and help Close buttons, and Shell.
Two contacts press Save then Close; Save is lifted first. It checks messages
after every event, both when Close is lifted over Close and when that contact
is lifted over Save. The latter must not cause a phantom Save.

With `CARGO_INCREMENTAL=0`, the exact command was:

```text
cargo test --bin wbs-builder ui::components::stdwidget_dialog_help::tests::measured_composite_concurrent_touch_releases_stay_with_pressed_control -- --exact
```

**Observed red:** 0 passed, 1 failed, 211 filtered out; exit 101.
Actual message snapshots were `([[], [], [], []], [[], [], [], [ChildSave]])`;
expected were `([[], [], [ChildSave], [ChildSave, HelpClose]],
[[], [], [ChildSave], [ChildSave]])`. The help contact consumes the first
release and, when lifted over Save, causes Save on the wrong contact.
An initial run using an unqualified name with `--exact` selected zero tests;
it is not evidence of a pass. No production fix or visible slice is claimed.
The next engineer should fix the finding and implement the full visible
Yes/No vertical slice together.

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

## T-01 production-route request/close — red to green lifecycle

- **Earlier red (2026-12-19):** With `CARGO_INCREMENTAL=0`, the exact target
  failed with `Closed` versus `Checking`: 0 passed, 1 failed, 194 filtered,
  exit 101. The app test had verified draft/error preservation after Request,
  then stopped before Close. This was the missing production transition,
  not a current failure.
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
  assertions pass by implementing `Closed -> Checking -> Closed` while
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
  invalid draft and both error observations. A `#[cfg(test)]` snapshot records
  the private draft/error/touched state; production does not expose it to the
  shell. After Request the test asserts those fields are unchanged and the
  attributes modal remains open, then expects `Checking`. It sends Close and
  expects `Closed`, unchanged invalid state and the active Boolean child
  retained. The project definition's default remains empty.
- **Earlier red command (2026-12-19):**
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder boolean_help_request_and_close_route_without_changing_invalid_child_state`
  compiled and ran 1 test; result: 0 passed, 1 failed, 194 filtered out,
  exit 101. The draft/error preservation assertions after Request completed;
  the intended failure was `left: Closed`, `right: Checking` at
  `src/app/tests.rs:613`. This was the intended failure, not a feature pass.
- **Green verification:** the exact target above passed 1 test, 195 filtered,
  exit 0. In PowerShell,
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder ui::components::stdwidget_boolean_settings::tests`
  passed 3 tests;
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder boolean_`
  passed 7 affected tests; and
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder` passed all 196
  tests. `cargo fmt --check` and `git diff --check` passed.
  `cargo check --bin wbs-builder` passed without warnings after narrowly
  allowing dead code for the help events until a widget emits them.
- **Focused test review:** the test-driven-development agent found no missing
  T-01 focused test; the visible layout, resize, focus/Task, interaction and
  platform checks remain deferred to T-02 and later.
- **Implementation boundary:** the local event now updates only the owner's
  help phase and immediately returns `Outcome::None`, before common logic can
  clear errors. Request means `Checking` request intent; Close means `Closed`.
  No `?` widget, external panel, fit decision, focus/Task, resize behavior,
  keyboard/pointer handling or accessibility claim is part of T-01. The
  lifecycle is partial and unwired; T-02 separately proves visible measured
  composition and fit.

## T-01 review finding — invalid Save with requested help (fixed and reviewed)

- **P2:** A Boolean `Help(Request)` followed by invalid `Save` left the
  phase `Checking`, contrary to the approved invalid-Save behavior in
  [ux-proposal.md](./ux-proposal.md) and [architecture.md](./architecture.md).
  Existing Request/Close tests do not cover this sequence.
- **Test:** `src/ui/components/stdwidget_boolean_settings.rs`,
  `invalid_save_closes_requested_help_and_preserves_draft_and_errors`.
  The real component is given an invalid default, blurred and saved to
  establish touched state and both errors. After Request and another Save,
  it asserts `Outcome::None`, the unchanged draft, touched state and both
  existing errors, then expects `Closed`.
- **Observed red (2026-12-19):** PowerShell
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder invalid_save_closes_requested_help_and_preserves_draft_and_errors`
  compiled and ran: 0 passed, 1 failed, 196 filtered out, exit 101.
  The outcome and preservation assertions completed; the phase assertion
  failed with actual `Checking` versus expected `Closed`. No production fix
  had been made at that red stage.
- **Fix and green (2026-12-19):** The Boolean owner sets help to `Closed`
  before running its existing Save validation. The exact focused command
  above passed (1 test); the Boolean component suite passed 5 tests, including
  a new untouched-invalid and corrected-valid Save case. The existing
  `app::tests::` suite passed 92 tests, and `cargo test --bin wbs-builder`
  passed 198 tests. Cargo tests used `CARGO_INCREMENTAL=0`.
  `cargo fmt --check` and `git diff --check` passed. No manual verification
  was performed.

**Review:** The code-reviewer found no high-confidence bugs in fix `dc0c0c2`,
confirmed the P2 resolved, and reran both focused Save tests and the binary
suite (198 passed), plus formatting and diff checks. No manual UI verification
was performed.

**Next step:** The lifecycle remains partial. T-02 remains the
separate measured viewport composition and visible
Yes/No help slice; the passing Request/Close test does not prove rendering
or fit.

## T-02 measured-composite red-to-green (2026-12-19)

**Review:** The code-reviewer reviewed `9d15d5d^..bdd05b9` and found no
high-confidence correctness findings. With `CARGO_INCREMENTAL=0`,
`cargo test --bin wbs-builder measured_composite` passed 6 tests;
`cargo fmt --check` and `git diff --check 9d15d5d^..bdd05b9` passed.
Left-only placement and all user-facing interaction remain unverified.

- **Location:** `src/ui/components/stdwidget_dialog_help.rs`, production
  `MeasuredComposite` layout seam and its adjacent tests.
- **Behavior under test:** Actual production `stdwidget_dialog::panel`
  Elements are laid out through the composite with Iced `Tree`,
  `layout::Limits`, and node bounds. Tests assert right placement, a real
  below fallback when both sides do not fit, zero-size help when no candidate
  or an unusable help Element fits, unchanged parent/child dimensions and
  child subtree geometry, nonzero/in-bounds reading and Close regions,
  wide→unsafe→wide relayout, and actual help `Widget::draw` delegation only
  for a nonzero help node.
- **Observed red:** PowerShell command
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder measured_composite`
  compiled and ran two tests: 1 passed, 1 failed, 198 filtered out, exit 101.
  The fail-closed scaffold's right-fit test passed the root-size, child-count,
  and standalone parent/child geometry assertions, then failed at the
  intended `bounds[2].width > 0.0 && bounds[2].height > 0.0` assertion:
  `a real help Element must have a visible measured node when right-side
  space fits`. The no-fit geometry case passed because the scaffold currently
  suppresses help unconditionally; this is not evidence that production fit
  selection works. No compiler or fixture failure caused the red.
- **Scaffold checks:** `$env:CARGO_INCREMENTAL='0'; cargo check --bin
  wbs-builder`, `cargo fmt --check`, and `git diff --check` passed. The focused
  test remains intentionally red; the broader suite was not run.
- **Green implementation:** The composite now uses actual node rectangles to
  select right → left → below, retaining parent and child node dimensions and
  the child’s normalized descendant layout. It only returns a help node when
  the production shared panel has a nonzero reading viewport and pinned
  action/Close node contained by the panel and viewport; no-fit and
  unusable-panel cases return a zero-size node. Tests pass for right and
  separate-below placement, no-fit, unusable help despite side space, repeated
  layout with wide→unsafe→wide limits, and drawing/suppressing the help child.
  The centered test parent and child have symmetric side space, so left-only
  placement cannot be reached by real geometry in this seam; the candidate
  order still checks left second. No candidate flags are injected.
- **Observed focused results:** PowerShell
  `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder ui::components::stdwidget_dialog_help::tests`
  passed 6 tests. The relevant shared dialog suite passed 10 tests; Boolean
  settings passed 5; the existing routed Request/Close app regression passed
  1; and `cargo test --bin wbs-builder` passed 203 tests. `cargo check --bin
  wbs-builder` and `cargo check --bin wbs-builder --target
  wasm32-unknown-unknown` passed without warnings after narrowly suppressing
  dead code from this unwired seam. `cargo fmt --check` and `git diff --check`
  passed. The focused unusable-help test was added after the initial
  implementation (no pre-fix red was observed); the final full binary suite
  includes it.
- **Boundary and next gate:** The component remains unwired. It has no
  `update`, `operate`, or `overlay` delegation, input/key/pointer routing,
  focus/Task mapping, app-level resize route, or active-child viewport
  composition. It does not expose the live Boolean child as a viewport
  sibling. The draw test verifies delegation with an instrumented `Widget`;
  real panel layout tests do not establish native/browser rendering. Next,
  integrate the real parent/child/barrier at the viewport modal seam and
  complete event, operation, overlay and Task routing before adding a visible
  `?` or removing inline copy. Resize behavior, platform/accessibility
  support, and the visible feature remain separate unverified gates.

## T-02 real interaction routing — historical red (2026-12-19)

**Starting point:** branch `007-external-dialog-help`, HEAD `9ad147c`, clean
worktree. Read the approved abstract, architecture, plan, T-02 tasks and UX,
the production composite, actual shared panel/action and modal/opaque
composition, and existing Iced event/layout tests. The production composite
has layout/draw but inherits no-op `Widget::update`; it is not app-wired.

**Observable contract and smallest surface:** tests beside the existing
composite tests in `src/ui/components/stdwidget_dialog_help.rs`. Construct
production `MeasuredComposite` with real shared parent/child/help panels,
real action buttons and real text input. Use a real `Tree`, current
`layout::Limits`, absolute measured `Layout` bounds, Iced left-button
press/release, keyboard input and `Shell` with `clipboard::Null`.
The renderer `()` follows the repository's headless widget-test convention.
Use the actual child's `opaque` panel boundary; do not wrap the whole test
in a fake barrier or implement any test-only routing.

1. **Visible help click:** at a measured safe wide layout, assert nonzero
   panel/reading/Close bounds and contained Close; click Close's actual
   center. Expect exactly `[HelpClose]`, with press and release captured.
   `measured_composite_click_on_visible_help_emits_close_once` compiles and
   fails at the message assertion: actual `[]`, expected `[HelpClose]`.
2. **Active child plus lower parent isolation:** pointer-focus the measured
   real child input, send a real `KeyPressed` with text `Y`, then click
   measured parent Save. Assert that Save is inside the parent but its center
   is outside the child. Expect exactly one `ChildEdit("Y")`, no Save/Close,
   keyboard capture and both lower-parent pointer events captured by the
   viewport modal boundary. The combined observable assertion reports all
   missing routing, rather than allowing a no-message modal assertion to
   pass with a dead child.
   `measured_composite_child_input_works_and_modal_barrier_blocks_parent_action`
   compiles and fails: actual `([], false, [false, false])`, expected
   `([ChildEdit("Y")], true, [true, true])`.
3. **No-fit negative guard:** same production Tree is laid out wide, then
   at actual no-fit limits. Assert zero-sized help; click the former Close
   location and the suppressed node origin in the current viewport. Expect
   no messages. The
   `measured_composite_no_fit_help_cannot_receive_click_at_previous_close_position`
   test already passes under the inherited no-op update. It is independently
   executable suppression input coverage, **not red evidence** and not
   proof that visible routing works.

**Fixture corrections, not intended red:** the first help run reached a
missing panel-column precondition because the headless renderer leaves a
text-only reading area zero-height. Added ordinary `Space` in the real help
content, as the existing panel layout fixtures do. The first child run used
an extra opaque layout level; inspected installed Iced's actual helper and
corrected traversal because `opaque` delegates layout unchanged. Neither
fixture failure is counted as feature red. No production code was modified.
Final geometry preconditions pass before the intended routing assertions.

**Commands actually run (PowerShell, `CARGO_INCREMENTAL=0`):**

```text
$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder measured_composite_click_on_visible_help_emits_close_once
$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder measured_composite_child_input_works_and_modal_barrier_blocks_parent_action
$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder measured_composite_no_fit_help_cannot_receive_click_at_previous_close_position
$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder measured_composite
```

The individual intended Close and child reds each ran 1 test: 0 passed,
1 failed, 205 filtered out, exit 101. No-fit ran 1 passed, 205 filtered out,
exit 0. After formatting and the final combined capture assertion, the
bounded composite suite compiled and ran **7 passed, 2 failed, 197 filtered
out, exit 101**. The exact child red above is from that final run. All six
existing composite layout/draw tests still pass; none were removed, weakened
or changed. The only Rust changes are tests and their supporting fixture.

**Broader verification:** `$env:CARGO_INCREMENTAL='0'; cargo test --bin
wbs-builder --quiet` compiled and ran all 206 tests: **204 passed, 2 failed,
0 filtered out, exit 101**. Only the two intended routing reds failed, with
the same observations above. `$env:CARGO_INCREMENTAL='0'; cargo fmt --check`
and `git --no-pager diff --check` passed (exit 0). The editor problems check
found no errors in the changed Rust file. There is no green implementation
result; the unchanged production application has no newly exposed UI.

**Handoff, no implementation in this turn:** software engineering should
implement the smallest coherent production `update` delegation for visible
help and the active child, preserve child capture and one-shot delivery,
capture lower-layer pointer input at the composite's viewport modal boundary,
and never update suppressed help. Then rerun the exact focused tests and
relevant suite. Keep the component unwired until operation, overlay and typed
Task delegation are verified separately and the real active child is lifted
into the viewport seam. No fake disabled UI or permanent-closed affordance.

**Evidence limits:** generic test messages are actual button/input emissions,
not the app's Boolean/definitions/workspace mappings. These tests do not prove
Request/Close owner state transitions, outside-click help dismissal, mapped
Tasks, focus operations, overlays, domain commits, app resize ingress or live
Yes/No composition. No new fit threshold or status decision is needed.
Native/browser interaction, keyboard dismissal/navigation, focus/scroll and
screen-reader behavior still need separate verification. No manual session,
implementation or commit was performed.

## T-02 bounded event-delegation green (2026-12-19)

The production composite now sends events to visible help and then the active
child with their corresponding Tree and absolute Layout, stopping after Iced
captures an event. The nested viewport barrier captures mouse/touch input
inside the composite's clipped viewport before it can reach the lower
Attributes panel; it never dispatches that panel. Suppressed help receives no
updates. Clipped pointer presses cannot activate descendants; releases still
reach them with an unavailable cursor to clear pressed state. Touch hit tests
use the event position rather than a stale available mouse position.

The two historical red tests now pass. Additional real-widget tests cover
touch Close and blocked Attributes Save at an offset layout with stale cursor
coordinates, touch focus of the child input, touch move/lost clearing a pressed
Close, clipped and suppressed touch, a clipped mouse release clearing a press
without activation, and a clipped press preserving child input focus. The six
existing layout/draw tests remain intact.
This tests only widget delegation; Close emission is not help dismissal, and
the focused input test does not establish focus operations or keyboard policy.

Actual PowerShell commands, each with `CARGO_INCREMENTAL=0`:

```text
cargo test --bin wbs-builder measured_composite  # 14 passed, 197 filtered
cargo test --bin wbs-builder modal               # 12 passed, 199 filtered
cargo test --bin wbs-builder boolean_settings    # 7 passed, 204 filtered
cargo test --bin wbs-builder                     # 211 passed
cargo check                                     # passed
cargo fmt --check                               # passed
git --no-pager diff --check                     # passed
```

The editor reported no Rust errors. A scoped code reviewer found no
high-confidence routing defects on the initial green code and 12-test diff;
the TDD review suggested touch-position, lost and child-input cases, which
were subsequently added. A later clipped-press focus fix was not part of that
review. Final diff review remains the next gate. No native
or browser manual interaction was performed. The component remains unwired;
outside-click dismissal, keyboard exceptions, focus/Task mapping, operations,
overlays, live viewport composition, resize ingress and accessibility remain
unimplemented or unverified. No `?` or inline-copy removal was introduced.

## Later focused test map

These are test intents and ownership boundaries, not a task list or approval
to write tests now. For any UI/state assertion, use observable behavior and
preserve the existing dialog's state; do not test framework internals or infer
geometry from arbitrary constants.

| Focus | Smallest useful test surface and observable assertions | Acceptance mapping |
|---|---|---|
| Placement precedence (historical selector only) | The old pure selector is not the production fit decision. Current layout coverage exercises real right and below geometry; left-only is symmetric/unreachable while parent and child remain centered. | AC-2, AC-3 |
| Help/no-help, initial state, inline content | View tests check approved help is absent inline, `?` appears only where help exists, and help starts hidden. Preserve non-help text and conditional wording. | AC-1, AC-2, SC-001 |
| Request and dismissal | Component/widget tests for pointer and keyboard request, external placement, and Close/dismissal. Assert help visibility changes, non-help dialog contents and draft do not, and the same dialog-specific help is shown. Runtime event capture and single-delivery behavior need supported-target verification. | AC-2, AC-4, AC-5 |
| Visible validation / untouched invalid | Establish an actual visible error through the existing dialog validation path before requesting help; assert the same error remains visible and unchanged while help opens or is dismissed. Include an untouched required field that becomes invalid on whole-draft Save only where that is the existing contract; do not silently make it “touched.” | AC-3, AC-6 |
| Correction | With a visible validation error, correct the source field through its normal edit/blur path; assert existing validation clears or updates normally and help neither restores a stale error nor changes the draft. Also verify help does not suppress dependent revalidation. | AC-2, AC-6 |
| Cancel and staged edits | App-level Save/Cancel test with an unsaved draft and help requested: dismissing help alone does not commit or discard; parent Cancel retains its current semantics and original domain data remains unchanged. Invalid Save must close help, retain draft/errors, and leave parent focus/error handling in control. | AC-3, AC-5, AC-6 |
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
defaults. Follow [plan.md](./plan.md) and [tasks.md](./tasks.md); the actual
Yes/No request ingress is partial, the invalid-Save fix passed review, and the
visible external panel remains unimplemented.

The selector green result must not be reported as proof of end-to-end
placement, no-safe-fit UI, feedback behavior, resize safety, or accessibility.
