# Implementation tasks — external dialog help

**Current correction (2026-12-20):** The subsequent cleanup removed the
Boolean help lifecycle and measured composite. T-01 and T-02 are incomplete
in the current worktree, and their prior test and review results are
historical only. The Yes/No instructions are temporarily inline again to
preserve them until external help is implemented. The user rejected
touch-specific code; touch behavior has not been verified. Reconcile the approved
architecture with the user's request to avoid duplicate, dialog-specific help
machinery before continuing the visible Yes/No slice.

**Shared-component step (2026-12-20):** The reusable help state, `?`
control, panel and local F1 boundary exist with focused component tests. They
are not connected to an application dialog; T-01 and T-02 remain incomplete.
Browser/native F1 delivery, external placement and focus remain unverified.

**Previous status (historical):** T-01's Boolean Request/Close tests and P2 invalid-Save closure
regression pass; the fix passed review. T-02's measured layout/draw and
bounded real-widget event-delegation tests previously passed but remain unwired;
they are not visible help or feature completion. Live viewport composition,
complete interaction semantics and user-facing behavior remain pending.
Task order is dependency order.

The code-reviewer found no correctness findings in the measured layout/draw
slice and reran its six focused tests. A subsequent scoped review of the
event-delegation code found no high-confidence correctness bugs before the
final supplemental tests, clipped-press focus fix and documentation. A later
review identified the concurrent-touch P2 below.

**P2 touch regression (2026-12-20):** Save and Close can both be pressed by
different contacts, but help can consume the child's release; a later release
can cause a phantom Save. The real-composite regression is red (details in
[test-first.md](./test-first.md)). Engineering should fix it as part of the
next full visible Yes/No vertical slice, rather than another scaffolding stop.

## Task index

| ID | Owner | Scope | Acceptance | Status |
| --- | --- | --- | --- | --- |
| T-01 | Software engineering + TDD | Implement production-route Yes/No help request/close lifecycle | AC-2, AC-5, draft preservation | Incomplete; previous implementation removed |
| T-02 | Software engineering | Recompose active child as a viewport sibling and implement measured Yes/No help layout | AC-1, AC-2, AC-4, AC-5, FR-006 | Incomplete; previous prototype removed; visible slice and integration pending |
| T-03 | Software engineering + TDD | Verify production no-fit, validation preservation and resize closure | AC-3, AC-6, SC-003 | Not started |
| T-04 | Software engineering + TDD | Complete focus, Task mapping and modal/event isolation | AC-3–AC-6, staged save/cancel | Not started |
| T-05 | Software engineering + TDD | Migrate remaining five approved dialog contents and affordances | AC-1, FR-001, FR-002, FR-006 | Not started |
| T-06 | Integration/manual verification | Full regressions, native/browser and accessibility verification | SC-001–SC-004 | Not started |

## T-01 — Production-connected Yes/No request and close lifecycle

**Paths**

- `src/ui/components/stdwidget_boolean_settings.rs`
- `src/ui/components/stdwidget_attribute_editor.rs`
- `src/app/workspace/definitions_editor.rs`
- `src/app/workspace.rs`
- `src/app.rs`
- `src/app/tests.rs`

**Test:** extend the existing
`boolean_settings_dialog_routes_through_application_and_saves` scenario in
`src/app/tests.rs` (or add a focused adjacent test) to open the existing
Yes/No settings child, then send Request and Close using
`App::update(Message::View(ViewEvent::Definition(
definitions_editor::Event::BooleanSettings(...))))`. This exercises
`App::update_view` → `view::route_event` → `Message::Workspace` instead of
skipping the view mapping. Assert the active Boolean owner records the
`Checking` request intent after Request and `Closed` after Close, while its
default-value draft is byte-for-byte unchanged and the child remains active.
Assert the existing validation result is unchanged when the test starts with
an invalid/touched value. This app test does not assert rendering; T-02 tests
the actual measured layout.

The local event must be the same `boolean_settings::Event` the `?` widget
emits; do not introduce a detached test-only controller API. The test should
compile and fail on the missing state transition rather than use synthetic
preclassified fit flags. The UI source can initially include only enough
event/state declaration for the app test to compile; it must not be reported
green until the actual owner handles the event.

**Observed red (historical):** the exact targeted test compiled and ran on 2026-12-19:
`$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder boolean_help_request_and_close_route_without_changing_invalid_child_state`.
Result: 0 passed, 1 failed, 194 filtered out, exit 101. The invalid draft and
both validation observations remained unchanged after Request; the intended
failure was `Closed` instead of `Checking`. The test stopped before Close, so
Close was not yet demonstrated. This red was resolved by the implementation
below; full red/green evidence is in [test-first.md](./test-first.md).

**Implemented:** the Boolean owner handles Request → `Checking` and Close →
`Closed`, returning before common edit/error-clearing logic. The routed test
and a focused component test confirm the invalid default, both validation
errors and touched state remain unchanged, and the child stays active.
Test-only snapshots verify these private details; production does not expose
draft/validation state to the shell. `Checking` means request intent for a
future measured layout, not an async operation or a claim that help is visible.
There is no `?`, external panel, fit decision, focus task, or resize route.

**Review finding (P2, fixed and reviewed):** Request followed by invalid Save left
help `Checking`, rather than closing it as approved while retaining the
invalid draft and errors. The new real-component regression
`invalid_save_closes_requested_help_and_preserves_draft_and_errors` compiled
and failed as intended on 2026-12-19: actual `Checking`, expected `Closed`;
the `Outcome::None` and preservation assertions completed first. Command:
`$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder invalid_save_closes_requested_help_and_preserves_draft_and_errors`;
0 passed, 1 failed, 196 filtered out, exit 101. The Boolean owner now closes
help before its existing Save validation. The regression and an additional
untouched-invalid/corrected-valid component test pass. The Boolean component
suite (5), application tests (92), full binary suite (198), formatting and
diff checks pass. See [test-first.md](./test-first.md) for the evidence.

**Pass condition:** the targeted test passes through the actual
local-to-workspace route, including Request and Close, without changing the
invalid draft/errors or replacing the child. This proves neither visual fit
nor external placement. T-02 owns visible composition and measured layout.

## T-02 — First useful visible slice

**Design resolution, 2026-12-19:** Use the renderer-generic viewport-level
measured composite specified in
[architecture.md](./architecture.md#engineering-resolution-of-the-t-02-layout-blocker-2026-12-19).
Do not try to read final nested child bounds from `responsive` or continue
nesting the active settings panel in the definitions panel's fixed-width
`Stack`. Recompose the definitions parent, child modal barrier, active child,
and optional help as sibling layers at the viewport composite. In its
`Widget::layout`, measure actual child `Node`s with the actual `Limits`,
evaluate right → left → below, position complete non-overlapping panels, and
return a zero-sized help node when there is no fit. Preserve the active
settings panel's dimensions and its existing scrollable validation/actions.
The installed Iced 0.14 signatures and rendering/event order are recorded in
the architecture addendum.

**Measured-layout slice (2026-12-19):** The explicitly unwired
`stdwidget_dialog_help::MeasuredComposite` now lays out parent, child, and
help Elements under the actual `layout::Limits`. It selects the first
right/left/below candidate whose complete panel bounds fit without overlap,
keeps parent and child node geometry unchanged, and returns a zero-sized
help node if the panel's scrollable reading viewport or pinned Close action
is clipped or absent. The `measured_composite` tests use production shared
dialog panels, actual `Tree`/`Limits`/nodes, and verify right, below, no-fit,
wide→unsafe→wide relayout, and help draw delegation. Left-only placement is
not reachable with this centered parent/child fixture because its side
spaces are symmetric; the production candidate loop still checks left
second. Test commands and results are in [test-first.md](./test-first.md).

**Future software-engineering scope, after review:** Lift the real active Boolean settings
Element out of the definitions stack and wire the composite at the
viewport-level modal seam, preserving the existing barriers and typed route.
Complete update, operation, overlay and event/task delegation before exposing
the component to the app. Do not add a visible `?` or remove inline
instructions until the panel is fully usable. The current component has
bounded widget `update` delegation but no operation, overlay, focus/Task,
outside-click dismissal, or root resize routing; its tests are not
visible-feature, complete interaction, resize-event, or accessibility completion.

**Immediate red-only prerequisite (2026-12-19):** Three tests were added
beside the existing composite tests, without changing production code:

- `measured_composite_click_on_visible_help_emits_close_once`: a real,
  measured, visible help action receives pointer press/release; expect
  exactly `[HelpClose]` and both events captured. Observed red: `[]`.
- `measured_composite_child_input_works_and_modal_barrier_blocks_parent_action`:
  pointer-focus a real child text input, type `Y`, then click a real lower
  parent Save outside the child. Expect only `[ChildEdit("Y")]`, keyboard
  capture, and both blocked parent-click events captured. Observed red:
  `([], false, [false, false])` versus
  `([ChildEdit("Y")], true, [true, true])`.
- `measured_composite_no_fit_help_cannot_receive_click_at_previous_close_position`:
  use the same Tree across actual wide→no-fit layout, then probe the old Close
  position and suppressed node origin. No action is emitted. Already passes
  under default no-op routing; negative guard only, not new-behavior evidence.

The composite receives the actual opaque child panel as in the existing
nested dialog, but no test-only full-viewport barrier masks missing routing.
The composite must own the viewport barrier. Actual parent Save geometry
is in the viewport and outside the active child. Shared panels contain
real buttons, not synthetic fitting flags or event-emitting fake widgets.
With `CARGO_INCREMENTAL=0`, `cargo test --bin wbs-builder measured_composite`
compiled: **7 passed, 2 failed, 197 filtered out, exit 101**; the six unchanged
layout/draw tests pass. Exact evidence is in [test-first.md](./test-first.md).
The full binary suite ran 204 passed and only these 2 intended failures.
Formatting and diff whitespace checks passed; no editor errors were reported.

**Bounded fix implemented:** `update` delegates visible help first, then the
active child, using matching Tree/Layout nodes and stopping on capture. The
viewport modal barrier captures pointer input below them without dispatching
to the underlying Attributes panel; suppressed help receives no update.
Clipped pointers cannot activate a widget, and releases still clear pressed
state. The focused real-widget suite now passes 14 tests, including touch,
offset coordinates and clipping. See [test-first.md](./test-first.md) for
exact commands, review and limitations. The next gate is final diff review;
do not expose a `?`, remove inline instructions, or mark T-02 complete.

The concrete **design** blocker is resolved and this bounded layout slice is
implemented, but T-02 remains in progress. T-01's Request/Close and
invalid-Save closure tests do not prove a production panel or fit. The
historical fit oracle remains unapproved.

**Paths:** T-01 paths plus `src/view.rs`,
`src/ui/components/stdwidget_dialog_help.rs`,
`src/ui/components/stdwidget_attribute_editor.rs`,
`src/ui/components/stdwidget_boolean_settings.rs`, and
`src/app/workspace/definitions_editor.rs` for mapped focus Tasks.

**Code change**

1. Add the accessible `?` control and Close action to the Yes/No view. Move
   the two existing strings from inline display to the help body without
   changing their source values or meaning. Help starts closed.
2. Keep help phase in the active Boolean settings state. Do not allocate a
   dialog/request counter for synchronous layout. The definitions view
   exposes its parent and active child as separate Elements; the measured
   viewport composite in `src/view.rs::shell` composes the active child beside
   the parent at viewport level, with the nested modal barrier retained.
3. Use the exact typed route:

   ```text
   Boolean ?/Close
     -> boolean_settings::Event::Help
     -> .map(stdwidget_attribute_editor::Event::BooleanSettings)
     -> .map(view::Event::Definition)
     -> view::route_event
     -> workspace::Message::Definition
     -> App::update -> WorkspaceState::update
     -> WorkspaceState::update_definitions
     -> definitions State::update -> active Boolean State::update
   ```

   Map panel-originated events by the same chain. Workspace modal guards
   accept only active help events; background table/menu messages remain
   blocked.
4. The measured composite lays out the actual parent/child/help Elements
   using current `layout::Limits`, chooses right, then left, then separate
   below from their actual nodes, and does not shrink the active settings
   panel. If no complete in-bounds non-overlapping candidate keeps the help
   Close/body usable, it returns no visible help node. Start with a
   320-logical-pixel preferred help width, 16-pixel gap, and 520-pixel maximum
   help height (capped by the candidate area); these are component layout
   defaults, not safe-fit thresholds. Verify the actual reading and Close
   bounds. Do not infer fit from the viewport baseline or the pure selector's
   injected candidate inputs.
5. `?` and help dismissal do not commit, stage, or cancel the Boolean draft.
   Existing Boolean Save still stages into the definitions draft and Cancel
   still discards child edits. Invalid Save retains draft/errors and takes
   the existing validation focus path.

**Verification:** T-01 passes. Add focused `Tree`/`layout::Limits` tests over
the real production composition for right/left/below placement, no-fit
suppression, non-overlapping actual bounds, unchanged child-panel dimensions,
the visible validation/action area, help Close reachability, and hidden
initial state. Check the real typed request/close path and draft preservation.
Run focused Boolean, definitions-editor and app tests. Manual verification
checks pointer and keyboard request, visible focus, Close, scroll and no
change to parent/draft.

**Acceptance:** AC-1, AC-2, AC-4 and AC-5 for the Yes/No pilot, plus the
no-fit request path implemented fail-closed. AC-3's visible-validation and
resize evidence is completed in T-03/T-06. The implementation must not render
help unless the current fit decision says it is safe.

## T-03 — No-fit, validation and resize regression

**Paths:** `src/view.rs`, `src/app.rs`, `src/app/workspace.rs`,
`src/app/workspace/definitions_editor.rs`, the help layout/controller module,
and focused tests in `src/app/tests.rs` and component tests.

**Code change / evidence**

- Route `window::Event::Resized(size)` through `App::handle_event` for both
  targets, preserving the existing Windows maximization query. Carry the
  current `window::Id` to a narrowly scoped active-help viewport message.
  Update workspace modal guards so this event is admitted only for the active
  help owner; unrelated window/modal/background behavior remains guarded.
- Verify the T-02 current-layout fit decision against the active viewport,
  visible validation and reachable actions. A no-fit request stays closed.
  Do not feed injected booleans as a substitute for the production fit
  evaluator.
- Close requested/open help on any window resize (a conservative synchronous
  policy); the measured composite independently refuses to draw a candidate
  that does not fit the current layout. Preserve dialog, draft, visible
  validation, and parent focus semantics. No unavailable-help status message
  is required.

**Tests:** real layout regression covers right/left/below preference, current
validation/action visibility, no safe placement produces no panel, and an
open/requested panel closes on resize. Assert the same invalid draft and
visible error remain. Test an unsafe new layout directly before/independent
of resize-event handling, proving no unsafe frame is drawn.

**Acceptance:** AC-3, AC-6 and SC-003 for the pilot. Record actual
viewports during manual checks; neither constitutional viewport nor physical
diagonal is a fit oracle.

## T-04 — Focus, tasks and event isolation

**Paths:** `src/ui/components/stdwidget_boolean_settings.rs`,
`src/ui/components/stdwidget_attribute_editor.rs`,
`src/ui/components/stdwidget_dialog.rs` only if a narrow shared helper is
needed, `src/app/workspace/definitions_editor.rs`, `src/app/workspace.rs`,
`src/app.rs`, and `src/app/tests.rs`.

**Identity and effects**

- Geometry and placement are synchronous in `Widget::layout`, so do not add
  an instance allocator, request generation, completion event, or stale-result
  test. The active child already owns its help phase; child replacement
  replaces that state.
- If an implementation later introduces an actual delayed effect, add a
  monotonic active-child/request identity and stale success/failure tests at
  that time. Do not prebuild unused async plumbing.

**Task mapping**

- Focus help reading region and restore focus through returned Iced Tasks,
  never from `view`.
- For a child-local focus/blur operation return
  `Task<boolean_settings::Event>`, collect blur using that same local message
  type, and preserve each mapping:

  ```text
  Task<BooleanSettings::Event>
    -> .map(definitions_editor::Event::BooleanSettings)
    -> .map(workspace::Message::Definition)
    -> .map(app::Message::Workspace)
  ```

- Root task mapping is already `App::update`'s
  `.map(Message::Workspace)`. Ensure every task is returned and completions
  are handled by the active owner; task counts alone are insufficient.
- Help keyboard/pointer handling preserves the approved navigation/scroll
  exceptions, consumes the opening/dismissing key so it cannot activate the
  parent, closes on Escape/outside/other non-exempt key, and never forwards
  input to background UI. Parent-control click-through occurs once at most.
  Parent Save/Cancel and child modal transitions take focus precedence.

**Tests/manual:** exercise focus and blur message ownership, mapped focus
Tasks, invalid Save, background modal isolation,
opening key behavior, pointer handoff, scroll boundaries and parent actions.
Verify keyboard-only on native and browser; separately check screen-reader
names, reading order, announcements and focus/scroll access.

**Acceptance:** AC-3–AC-6 and the staged Save/Cancel behaviors.

## T-05 — Migrate remaining approved dialogs

**Paths:** `src/ui/components/stdwidget_attribute_editor.rs`,
`src/ui/components/stdwidget_choice_settings.rs`,
`src/ui/components/stdwidget_integer_settings.rs`,
`src/ui/components/stdwidget_number_settings.rs`,
`src/ui/components/stdwidget_date_settings.rs`, plus their parent routing
and view tests.

For each dialog, add its own local help event/state to the existing owner,
map through its current parent event variant and active modal route, and use
the shared external help layout. Remove only approved instructional text;
preserve exact copy and keep validation, confirmation, labels, placeholders
and excluded UI visible. Preserve Date base help and show custom-format
instructions only under the existing `DateFormat::Custom` condition.

Add a test per dialog for initial closed state, icon/content eligibility,
copy/condition, request/close and no draft mutation. Exercise its existing
blur, validation, Save, Cancel, nested dialog and focus paths. Do not broaden
to excluded dialog types.

**Acceptance:** AC-1, AC-2, AC-4–AC-6, FR-001, FR-002, FR-006 and SC-001.

## T-06 — Regression, target and accessibility verification

Run `cargo fmt --check`, `cargo check`, focused component/editor/app tests,
`cargo test`, and `cargo check --target wasm32-unknown-unknown` when the target
is installed. Record actual commands/results; none are run by this planning
document.

Manual scenarios:

1. Each of six help dialogs starts with no inline instructional copy and a
   closed `?`; copy and conditional Date content match inventory.
2. Pointer and keyboard open help; verify right, left, below, scrolling,
   Close, focus return, outside click, Escape and navigation/scroll keys.
3. Verify current visible validation and parent actions are not obscured;
   trigger invalid Save and prove draft/errors remain and existing validation
   focus wins.
4. Resize while help is open into an unsafe/no-fit layout; help closes while
   parent, draft and validation remain. Also verify a no-fit request stays
   closed. Do not claim a fit threshold from the tested dimensions.
5. Verify Cancel, staged child Save, parent Save/Cancel, and same-type child
   close/reopen; the new child starts with help closed.
6. Confirm no icon/copy migration in removal confirmation, About, value
   editors, Text/Currency, or native file-picker UI.
7. Repeat native Windows and browser. Record logical viewport and physical
   diagonal separately. Screen-reader checks are separate from keyboard
   checks; record unsupported behavior rather than claiming accessibility.

**Acceptance:** SC-001–SC-004 and all remaining verification evidence.
