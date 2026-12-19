# Implementation tasks — external dialog help

**Status:** T-01 production-route test is red; implementation is pending.
Task order is dependency order. A checked task means its implementation and
verification are actually complete; none are checked here.

## Task index

| ID | Owner | Scope | Acceptance | Status |
| --- | --- | --- | --- | --- |
| T-01 | Test-driven development | Add first production-route Yes/No help regression test (red) | AC-2, AC-5, draft preservation | Red observed; implementation pending |
| T-02 | Software engineering | Wire Yes/No request/close and render the external panel using actual current-layout fit | AC-1, AC-2, AC-4, AC-5, FR-006 | Blocked on safe actual-layout composition; no production changes |
| T-03 | Software engineering + TDD | Verify production no-fit, validation preservation and unsafe-resize closure | AC-3, AC-6, SC-003 | Not started |
| T-04 | Software engineering + TDD | Complete focus, Tasks, modal and stale-result handling | AC-3–AC-6, staged save/cancel | Not started |
| T-05 | Software engineering + TDD | Migrate remaining five approved dialog contents and affordances | AC-1, FR-001, FR-002, FR-006 | Not started |
| T-06 | Integration/manual verification | Full regressions, native/browser and accessibility verification | SC-001–SC-004 | Not started |

## T-01 — Red: production-connected Yes/No request and close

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
skipping the view mapping. Assert the active Boolean owner records a pending
layout check after Request and `Closed` after Close, while its default-value
draft is byte-for-byte unchanged and the child remains active. Assert the
panel is not rendered while the fit result is pending; on Close, assert the
pending request is invalidated and the child remains active. Observe this via
the production state/view query used by the shell, not a `#[cfg(test)]` hook.
Assert the existing validation result is unchanged when the test starts with
an invalid/touched value.

The local event must be the same `boolean_settings::Event` the `?` widget
emits; do not introduce a detached test-only controller API. The test should
compile and fail on the missing state transition rather than use synthetic
preclassified fit flags. The UI source can initially include only enough
event/state declaration for the app test to compile; it must not be reported
green until the actual owner handles the event.

**Observed red:** the exact targeted test compiled and ran on 2026-12-19:
`$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder boolean_help_request_and_close_route_without_changing_invalid_child_state`.
Result: 0 passed, 1 failed, 194 filtered out, exit 101. The invalid draft and
both validation observations remained unchanged after Request; the intended
failure was `Closed` instead of `Checking`. The test stopped before Close, so
request invalidation/closure is not yet demonstrated. Full evidence and
limitations are recorded in [test-first.md](./test-first.md).

**Boundary:** T-01 adds only the production local event, initial phase and
shell-facing state query needed for the app-level regression test. The owner
does not transition; there is no visible `?`, external panel, or fake fit
event/result. Panel invisibility while checking must be asserted with the
actual panel/query and production shell composition in T-02, not against
today's unrelated absent UI.

**Pass condition:** this establishes the actual local-to-workspace production
ingress and the state ownership seam for the pilot. It does not fake a
successful fit or claim external placement, resize, keyboard/pointer behavior
or acceptance completion. T-02 connects the pending check to real layout and
only opens on an actual safe result.

## T-02 — Green: first useful visible slice

**Feasibility stop, 2026-12-19:** The existing `responsive` callback receives
viewport size before child layout, while the Boolean child is nested inside a
fixed-width definitions stack and uses a content-sized, scrollable panel.
Iced 0.14 `Stack::layout` lays out sibling layers without passing the child
panel's resulting bounds to the shell callback. Visible validation is also
subject to scroll clipping and translation. Consequently the existing
composition cannot certify a separate panel's fit from the viewport or
declared dimensions alone. A measured composite or equivalent verified
layout mechanism is needed; its resize, clipping and pointer/focus routing
must be tested before rendering help. Iced's advanced widget API may support
such an implementation; it has not been implemented or proven here.

No control or panel was added, no inline instructions were removed, and the
T-01 test remains red rather than being made green with an unusable state
transition. T-02 through T-06 remain incomplete. Focus/Task mapping,
resize closure, native/browser interaction and accessibility still require
implementation and verification. The old detailed oracle is not approved.

**Paths:** T-01 paths plus `src/view.rs`,
`src/ui/components/stdwidget_dialog_help.rs`, and, only if required by proven
layout limitations, one narrowly scoped composite widget in the UI component
tree.

**Code change**

1. Add the accessible `?` control and Close action to the Yes/No view. Move
   the two existing strings from inline display to the help body without
   changing their source values or meaning. Help starts closed.
2. Keep help state in the active Boolean settings state, and give the child a
   monotonically allocated instance identity from the longer-lived workspace
   when it opens. The definitions view
   exposes the active child help layer; `src/view.rs::shell` composes it as a
   sibling of the existing modal at viewport level, above the modal barrier,
   not inside `stdwidget_attribute_editor.rs::panel`'s fixed-width nested
   stack.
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
4. Evaluate current available layout and actual parent/help candidate layout
   before displaying the panel. Use right, then left, then separate below;
   leave help closed when no usable placement preserves visible validation
   and reachable parent actions. Do not infer fit from a viewport baseline or
   from the pure selector's injected candidate inputs.
5. `?` and help dismissal do not commit, stage, or cancel the Boolean draft.
   Existing Boolean Save still stages into the definitions draft and Cancel
   still discards child edits. Invalid Save retains draft/errors and takes
   the existing validation focus path.

**Verification:** T-01 passes; add a focused component/view test for hidden
initial state, dialog-specific content, external panel ownership, no visible
panel while a real layout decision is pending, and Close.
Run focused Boolean and definitions-editor tests. Manual verification checks
pointer and keyboard request, visible focus, Close, scroll and no change to
parent/draft.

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
- On resize, close help if its current placement becomes unsafe. Preserve
  dialog, draft, visible validation, and parent focus semantics. No
  unavailable-help status message is required.

**Tests:** real layout regression covers right/left/below preference, current
validation/action visibility, no safe placement stays closed, and an open
panel closes after resize into an unsafe state. Assert the same invalid draft
and visible error remain. If existing Iced layout composition cannot
observe the required geometry or avoid an unsafe frame, test and add the
smallest necessary composite instead of weakening the assertions.

**Acceptance:** AC-3, AC-6 and SC-003 for the pilot. Record actual
viewports during manual checks; neither constitutional viewport nor physical
diagonal is a fit oracle.

## T-04 — Focus, tasks, event isolation and identity

**Paths:** `src/ui/components/stdwidget_boolean_settings.rs`,
`src/ui/components/stdwidget_attribute_editor.rs`,
`src/ui/components/stdwidget_dialog.rs` only if a narrow shared helper is
needed, `src/app/workspace/definitions_editor.rs`, `src/app/workspace.rs`,
`src/app.rs`, and `src/app/tests.rs`.

**Identity**

- Allocate monotonically increasing identities in `WorkspaceState` when the
  definitions parent and each nested settings child open. Pass the child
  identity through the definitions state to its active child. Never reset or
  reuse the workspace allocator on same-type child or parent reopen.
- Increment request/layout generation on request, close, resize, relevant
  validation/layout change, child replacement and teardown.
- If geometry is synchronous, assert request/close/resize state transitions
  are bound to the active child instance and add no unused completion
  plumbing. If geometry is asynchronous, include window ID, parent instance,
  child instance, generation and layout revision in both success and failure
  completion events. Old completion after close/reopen is a no-op; test stale
  success and stale failure separately.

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
Tasks, invalid Save, stale completions if present, background modal isolation,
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
   close/reopen; no stale completion affects the new child.
6. Confirm no icon/copy migration in removal confirmation, About, value
   editors, Text/Currency, or native file-picker UI.
7. Repeat native Windows and browser. Record logical viewport and physical
   diagonal separately. Screen-reader checks are separate from keyboard
   checks; record unsupported behavior rather than claiming accessibility.

**Acceptance:** SC-001–SC-004 and all remaining verification evidence.
