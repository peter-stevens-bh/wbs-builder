# Stage 4 — Test-first definition

**Feature:** [external-dialog-help](./spec.md)
**Branch:** `007-external-dialog-help`
**Status:** Stage 5 Yes/No copy-source test green after the Stage 4 red stub.
The earlier Stage 5 isolated selector remains green and is not wired to a
dialog; no user-visible help behavior is implemented. Open product, UX, and
specification gates remain.

## Scope and gate

This definition follows the user-approved Stage 3 architecture
([architecture.md](./architecture.md), approved 2026-12-19). It preserves the
accepted right, left, then separate stacked-below placement order, the
no-safe-fit and unsafe-resize outcomes, and the requirement to preserve visible
validation and the draft.

Whether to show unavailable-help feedback remains an unresolved product/UX
decision. This document neither selects a message nor approves omitting one.
The first proposed test checks only the placement-policy result for inputs
already classified as safe; it makes no assertion about feedback or a rendered
unavailable state.

## Smallest independently testable first step

Start with the **pure placement-selection policy**, before a dialog is
migrated, a help panel is rendered, or viewport geometry is measured. Given
candidate results already classified by a separate fit evaluation as safe or
unsafe, select the first safe candidate in the approved order: right, left,
below. If none is safe, return no placement. The test must not define how
“usable,” “safe,” or “fits” is measured, set dimensions or viewport minima,
or claim that real geometry has been validated.

This seam is independent of the help-content inventory and
unavailable-feedback choice. It does **not** prove the fit evaluator, dialog
view, accessibility, or runtime layout. The inventory classification is now
approved; end-to-end tests for actual dialogs remain blocked by applicable
UX/specification gates. Actual safe-fit geometry also needs UX/product-agreed
usable-panel and visibility criteria; do not invent those criteria to make a
test pass.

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

## Later focused test map

These are test intents and ownership boundaries, not a task list or approval
to write tests now. For any UI/state assertion, use observable behavior and
preserve the existing dialog's state; do not test framework internals or infer
geometry from arbitrary constants.

| Focus | Smallest useful test surface and observable assertions | Acceptance mapping |
|---|---|---|
| Placement precedence (first step) | Pure selector with safe-candidate inputs; right, then left, then below, or no placement. No numeric fit threshold. | AC-2, AC-3 |
| Help/no-help, initial state, inline content | Once the user-visible integration gates are resolved, view tests check approved help is absent inline, `?` appears only where help exists, and help starts hidden. Preserve non-help text and conditional wording. | AC-1, AC-2, SC-001 |
| Request and dismissal | Component/widget tests for pointer and keyboard request, external placement, and Close/dismissal. Assert help visibility changes, non-help dialog contents and draft do not, and the same dialog-specific help is shown. Runtime event capture and single-delivery behavior need supported-target verification. | AC-2, AC-4, AC-5 |
| Visible validation / untouched invalid | Establish an actual visible error through the existing dialog validation path before requesting help; assert the same error remains visible and unchanged while help opens or is dismissed. Include an untouched required field that becomes invalid on whole-draft Save only where that is the existing contract; do not silently make it “touched.” | AC-3, AC-6 |
| Correction | With a visible validation error, correct the source field through its normal edit/blur path; assert existing validation clears or updates normally and help neither restores a stale error nor changes the draft. Also verify help does not suppress dependent revalidation. | AC-2, AC-6 |
| Cancel and staged edits | App-level Save/Cancel test with an unsaved draft and help requested: dismissing help alone does not commit or discard; parent Cancel retains its current semantics and original domain data remains unchanged. Invalid Save closes help only if the approved UX path is implemented, retains draft/errors, and leaves parent focus/error handling in control. | AC-3, AC-5, AC-6 |
| No safe fit | Once safe-fit inputs and panel usability are product/UX-defined, assert activation leaves help closed and preserves dialog, draft, and visible validation. Make no assertion about whether feedback appears; that choice remains unresolved. | AC-3, AC-6, SC-003 |
| Stale measurement/result | Controller/component test: request a measurement, invalidate/close or replace the dialog (including a newer generation), then deliver the old success and failure. Assert stale results do not open/close current help, move focus/scroll, alter validation, or mutate the draft; test the current result separately. Do not infer this from task-unit counts. | AC-2, AC-3, AC-6 |
| Resize while open | Automated controller/routing test for viewport-change invalidation and closure when the current measured candidate set is unsafe; assert parent/draft/errors remain and the stale geometry cannot reopen help. Layout-level tests must additionally prove unsafe help is not drawn during the transition; if current-layout safety cannot be established, escalate feasibility rather than accepting a transient overlap. | AC-3, AC-6, SC-003 |
| No-help regression and modal isolation | App routing tests assert help-specific messages reach only the active owner; unrelated background/modal messages remain blocked, a child help event is not sent to its parent controller, and no-help dialogs preserve their existing behavior. | AC-1, AC-4, SC-001 |

### Automated versus manual evidence

Automated tests can prove pure placement ordering for injected candidate
results, component state transitions, typed event/task delegation, active
instance/generation guards, existing validation/draft preservation, and
observable widget geometry once a supported layout implementation exists.
Task counts alone do not prove a task is mapped to or handled by the correct
owner. Execute emitted messages and verify the delegated update where the test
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
  mappings are a candidate integration surface only after the remaining
  gates are resolved.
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

## Remaining gate and stop condition

The selector red-to-green history is limited to the independently specified
policy; the unresolved feedback decision did not block it. The Yes/No
red-to-green extraction is complete within its bounded preparation step.
Neither step establishes a new event-to-root path or help UI. Do not proceed to
user-visible help implementation or migration until the feedback decision and
applicable specification/UX approvals are resolved. Before a full safe-fit
test, obtain an agreed definition of candidate usability and visibility
preservation. The content inventory is already approved.

The selector green result must not be reported as proof of end-to-end
placement, no-safe-fit UI, feedback behavior, resize safety, or accessibility.
