# Feature Abstract: external-dialog-help

**Feature Number**: 007

**Short Name**: external-dialog-help

**Feature Branch**: `007-external-dialog-help`

**Current correction (2026-12-20):** The subsequent cleanup removed the
Boolean help lifecycle and measured composite, rather than simplifying them.
No classified dialog currently has the requested visible help feature.
The previously recorded T-01 and T-02 results below are historical and do not
describe the current worktree. The Yes/No instructions are temporarily inline
again to avoid losing them; they still need to move to external help. The
user has rejected touch-specific code; touch behavior has not been verified.

**Shared-component step (2026-12-20):** A reusable help state, `?` control,
scrollable panel and local F1 event boundary have been added. Component tests
exercise mouse activation, F1, and Close. The component is not mounted in
the application: no dialog yet displays the icon or external help. Actual
placement, focus and browser/native F1 delivery remain unverified.

**Previous status (historical)**: Requirements, inventory classification and core UX direction agreed;
architecture approved; implementation in progress. T-01's Boolean
request/close lifecycle and invalid-Save closure are green. The first bounded
T-02 measured-layout slice now selects and measures real panel nodes, draws
the help Element only when its reading area and pinned Close action fit, and
has layout/draw tests. A subsequent bounded `update` slice delegates to
visible help and the active child, respects capture, blocks lower parent
pointer input and skips suppressed help. Earlier real-widget routing tests passed;
the concurrent-touch regression below is red.
The component remains unwired: no visible help control, live application
composition or user-visible help has been implemented.
The former detailed safe-fit oracle is historical, unapproved and not a gate.
Optional unavailable-help feedback is omitted as an engineering default, not a
separately user-approved status behavior. Implementation may use the simplest
reasonable fit decision while preserving right/left/below placement and
validation.

**New P2 review finding (2026-12-20):** Concurrent touch contacts on child
Save and external help Close can misroute releases, including a phantom Save.
A focused real-widget regression is red; see [test-first.md](./test-first.md).
The next engineering change should fix this together with the full visible
Yes/No vertical slice, not stop at another standalone scaffold.

**Spec**: [spec.md](./spec.md)

## Abstract

Move the existing instructional text—including shortcuts and staged-save
guidance—from the Attributes, Yes/No, Choice, Integer, Number and Date settings
dialogs into external help behind a top-right `?` icon. Preserve wording and
meaning, including the conditional Date custom-format content. Exclude the
entire removal confirmation (including cancellation instructions), About,
value editors, inline Text/Currency settings and native file picker; keep
confirmation consequences, validation errors and About content visible. Help
is initially hidden, accessible by pointer and keyboard, dismissible, and
separate from validation. Place help right when it fits, otherwise left, then
in a separate stack below. If no safe layout fits, do not show help. This
classification is approved; it does not claim the content has been moved or
the icon implemented. Optional unavailable-help feedback is omitted, and no
detailed safe-fit oracle is approved or required.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] UX presentation approved for the core approved behavior
- [x] Architecture approved
- [x] Plan created
- [x] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

## T-01 review finding fixed and reviewed (2026-12-19)

The approved invalid-Save behavior closes help while preserving the draft and
errors. Before the fix, the Boolean owner remained `Checking` after Request
and invalid Save (P2). The focused component test
`invalid_save_closes_requested_help_and_preserves_draft_and_errors` compiled
and failed at `Checking` versus `Closed` after its `Outcome::None` and
draft/error preservation assertions passed: 0 passed, 1 failed, 196 filtered
out, exit 101. The exact command and full red-stage evidence are in
[test-first.md](./test-first.md). Save now closes the Boolean owner's help
before its existing validation. The focused regression passes, as do the
Boolean component tests (5), application tests (92), and full binary tests
(198). The code-reviewer found no further high-confidence correctness bugs
and reran both focused Save regressions and the 198-test binary suite.
Formatting and diff checks passed. No manual verification was performed.

## Engineering resolution of T-02 layout blocker (2026-12-19)

The viewport-only approach remains invalid, but an implementable Iced 0.14
measured-composite design is now documented. Recompose the active nested
settings dialog as a viewport-level sibling rather than locating it inside
the definitions editor's fixed-width `Stack`. A renderer-generic
`advanced::Widget` measures the actual parent, active-child and help
`layout::Node`s under current `layout::Limits`, chooses right → left → below,
positions non-overlapping nodes, and produces no visible help node if no
candidate fits. Keep the child panel unshrunk so existing visible validation
and actions retain their bounds. Route resize on native and browser; close
requested help on resize, while the composite independently gates drawing on
the current layout.

The installed Iced 0.14 source paths/signatures, coordinate spaces, renderer
constraints, render/event order, nested modal barrier, and focus/Task routing
are recorded in [architecture.md](./architecture.md). This resolves the
design blocker only. The composite, interaction behavior, resize delivery,
and native/browser checks remain unimplemented and unverified. T-01 is green
only for its tested Request/Close state-routing boundary (`Closed` → `Checking` →
`Closed`) without asserting geometry. T-02 must separately prove actual
placement with production Elements and layout tests; no async counter is
needed for synchronous layout.

## T-02 measured-layout implementation (2026-12-19)

The layout seam now measures real `stdwidget_dialog::panel` Elements with
`Tree`, `layout::Limits`, and returned Iced nodes. It keeps parent and active
child sizes and the child's complete internal node geometry unchanged, then
tries right → left → below using actual available rectangles. A candidate is
returned only when the panel, scrollable reading viewport, and pinned Close
action are nonzero and in bounds without overlapping either dialog. Otherwise
the returned help node is zero-sized. Tests pass for right-side placement,
separate below placement, no-fit suppression, repeated layout across
wide→unsafe→wide limits (resize-like relayout), and delegated
drawing/suppression.

The test fixtures use the production shared dialog panel and action helpers;
they are not the application's live Boolean composition. The parent and
child are centered, so left-side-only fit is geometrically unreachable in
this seam (the side spaces are symmetric); the implementation still checks
left after right for future asymmetric compositions. The composite remains
unwired. The later bounded event-delegation step is described below;
operation, overlay, focus/Task, dismissal and resize-message routing remain
unimplemented or unverified. It does not expose the real nested Yes/No child as a
viewport sibling and does not establish a visible feature. Exact commands,
results, limitations, and the next integration gate are in
[test-first.md](./test-first.md) and [tasks.md](./tasks.md).

**Review:** The code-reviewer found no correctness findings in the measured
layout/draw slice (`9d15d5d^..bdd05b9`). The six focused composite tests,
formatting, and diff checks passed. Left-only placement, event routing,
integration, and manual verification remain unverified.

## T-02 interaction-routing red and green (2026-12-19)

On branch `007-external-dialog-help`, starting at HEAD `9ad147c` with a clean
worktree, three adjacent widget tests now exercise production
`MeasuredComposite`, real shared dialog panels/actions (actual Iced buttons),
a real `text_input`, the child's existing `opaque` boundary, measured
`Tree`/`Layout`, pointer press/release and `Shell`.
`$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder measured_composite`
compiled and ran: **7 passed, 2 failed, 197 filtered out, exit 101**.
The Close test receives `[]` instead of `[HelpClose]`. The child/modal test
observes `([], false, [false, false])` instead of
`([ChildEdit("Y")], true, [true, true])`: no edit, no keyboard capture, and
neither parent-click event captured. Geometry preconditions passed.
The no-fit input guard passes already and is not new-behavior red evidence.
All six existing layout/draw tests still pass; none were weakened or removed.

**Green:** The composite now delegates updates to visible help and the active
child, captures blocked lower-layer pointer input, and skips suppressed help.
The composite tests pass (14), as do modal tests (12), Boolean tests (7), the
binary suite (211), `cargo check`, formatting and diff checks. Keep it unwired until
operation/overlay/Task delegation and actual viewport integration are proved.
This is a widget-routing prerequisite, not full application integration,
help dismissal state, domain commit, resize-message or accessibility evidence.
See [test-first.md](./test-first.md#t-02-bounded-event-delegation-green-2026-12-19).

At the red stage, the full binary suite ran **204 passed, 2 intended
failures**, exit 101. No visible application behavior has yet changed.

## Acceptance Criteria Summary

- Dialogs with help content show no visible inline help and instead have a
  top-right `?` icon; under the approved inventory, this covers Attributes,
  Yes/No, Choice, Integer, Number and Date settings. The removal confirmation,
  About, value editors, inline Text/Currency settings and native file picker
  have no help icon (**AC-1**).
- Existing instructional copy, including shortcuts and staged-save guidance,
  moves without wording/meaning changes; Date custom-format help retains its
  existing condition. Confirmation consequences, validation errors, About
  content, and all excluded content remain visible (**FR-006, AC-1**).
- Help starts hidden, appears outside the dialog on request by pointer or
  keyboard when a safe layout fits, and can be dismissed without changing other
  dialog contents (**AC-2, AC-4–AC-5**).
- Place help right if it fits, otherwise left, then in a separate stacked-below
  layout if neither side fits. If no placement can display usable, dismissible
  help without hiding visible validation—or the viewport is too small to show
  usable help—keep it closed (or close it if resizing makes the layout unsafe);
  preserve the dialog, draft, and validation (**AC-3, AC-6, SC-003**).

## Notes

- On 2026-12-19 the user clarified: place help on the right when it fits,
  otherwise left; close on any key or outside click except scrolling and
  navigation keys; close on invalid Save; make long help scrollable with
  focus in the help region and a Close button. Preserve dialog validation and
  initial focus.
- On 2026-12-19 the user explicitly approved the core UX behaviors listed
  above. This records the core outcomes, not blanket approval of every passage
  in the former UX draft. The practical focus and keyboard recommendations in
  the revised proposal are not claims of approval for a precise key/repeat,
  focus-restoration or pointer-event algorithm; verify observable behavior on
  supported targets.
- On 2026-12-19 the user explicitly approved the stacked-below fallback when
  neither side fits, and clarified that help must not show if even that layout
  cannot fit without hiding validation. The same safe-fit rule applies if an
  open panel becomes too large after a viewport change.
- As an engineering default, omit optional unavailable-help feedback; this is
  not a user-approved status or message behavior. The former detailed safe-fit
  geometry remains unapproved. Constitution v3.2.0 separately requires a
  minimum physical screen diagonal of 17 inches
  and support for 1280 x 720 logical-pixel viewports and larger on both native
  Windows and browser targets. Physical screen diagonal and logical viewport
  dimensions are distinct, and neither requirement establishes that help
  safely fits.
- On 2026-12-19 the user clarified that architecture may proceed within the
  approved no-safe-fit behavior without requiring optional unavailable-help
  feedback. The current engineering default is to omit that feedback; this is
  not a separately user-approved status or message design. The user
  subsequently approved the architecture and requested continuation.
- On 2026-12-19 the user reiterated, “if help can not fit: do not show.”
  This is reaffirmation of the already-approved no-safe-fit outcome, not a new
  presentation choice and does not approve the draft safe-fit oracle.
  The user subsequently explicitly directed, “please do not bother about this
  edge case,” and required no further questions for detailed fit thresholds,
  optional unavailable-help status or speculative edge-case approvals.
- Engineering should omit optional unavailable-help feedback and implement the
  simplest reasonable fit check consistent with right, then left, then below,
  keeping help closed and preserving validation when it cannot fit. This
  direction removes that edge case from the approval gate; it does not make
  the former detailed oracle approved or introduce a feedback requirement.
- Follow-up repository review on 2026-12-19 found no existing production help
  request/completion ingress. A synthetic reducer test would therefore be
  disconnected from production routing. The implementation plan starts with
  a real Yes/No widget ingress on the existing Boolean → definitions →
  workspace → app route. The initial dialog-instance/generation proposal was
  for hypothetical delayed geometry; the subsequently selected synchronous
  measured layout does not require that counter. This is implementation work,
  not a product approval gate; see [architecture.md](./architecture.md),
  [plan.md](./plan.md), and [tasks.md](./tasks.md).
- Existing help wording and meaning are to be preserved.
- On 2026-12-19 the user explicitly approved the source-based content
  classification in [help-inventory.md](./help-inventory.md): migrate the
  identified instructional text from Attributes and Yes/No, Choice, Integer,
  Number and Date settings, including shortcuts and staged-save guidance;
  preserve conditional Date custom-format content; exclude the removal
  confirmation in its entirety, About, value editors, inline Text/Currency
  settings and native file picker. Keep confirmation consequences, validation
  errors and About content visible. The Yes/No view uses the prepared local
  copy source; this is not evidence that content moved or icons were
  implemented.
- That classification approval did not settle unavailable-help feedback or
  safe-fit geometry. Subsequent direction records omission of optional
  feedback as an engineering default and permits a simple fit choice. No
  1280 x 720 help-fit behavior is inferred.
- The former [detailed safe-fit oracle](./ux-proposal.md#historical-draft-safe-fit-oracle-unapproved-not-a-gate)
  remains unapproved, historical and not a gate or reusable implementation
  oracle. Detailed viewport thresholds and partial-line validation comparisons
  must not be asked for or treated as requirements.
- The UX proposal and SVG are design artifacts only, not screenshots or
  implementation evidence. The proposal records the approved fallback and
  too-small/unsafe-fit exception and identifies feasibility and screen-reader
  risks. Core user-visible help behavior has sufficient approval to proceed;
  practical interaction behavior remains implementation verification. The
  isolated placement selector described below is independently green and not
  blocked by optional feedback or the historical oracle.
- Constitution v3.2.0, amended in commit `09a3b0e`, requires a minimum
  physical screen diagonal of 17 inches and support for 1280 x 720
  logical-pixel application viewports and larger on both native Windows and
  browser. These are separate requirements. Feature-specific verification
  has **not been performed** on either target; when verified, record each
  target's logical viewport and physical diagonal independently. Neither
  requirement implies that help safely fits at 1280 x 720 or defines a
  safe-fit threshold.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User explicitly approved the scope and acceptance outcomes on 2026-12-19, including the right/left/stacked-below placement fallback and not showing help when no safe layout fits without hiding validation. Optional unavailable-help feedback is omitted, and no detailed safe-fit oracle is approved. Constitution v3.2.0, amended in commit `09a3b0e`, separately requires a minimum 17-inch physical screen diagonal and support for 1280 x 720 logical-pixel viewports and larger on both targets; neither defines help fit. See [Approval](./spec.md#approval). | pass for core scope; no optional feedback gate |
| Specification consistency review | Updated [spec.md](./spec.md) to state the approved fallback, too-small/validation exception, independent AC-3/SC-003 scenario, omitted optional feedback, and approval evidence. The former feedback recommendation and detailed oracle are not approval. | pass for recorded scope; engineering verification remains |
| User UX approval | User explicitly approved the core UX proposal on 2026-12-19, including right/left, dismissal, invalid-Save and scrolling behavior. The stacked-below fallback was approved in the subsequent scope refinement recorded in [spec.md](./spec.md#approval). | pass for core UX; detailed mechanics are implementation verification |
| UX proposal and illustration | [ux-proposal.md](./ux-proposal.md) records right, left, then stacked-below behavior; visible validation and a usable/dismissible panel; too-small and resize closure; and omitted optional feedback. [help-proposal.svg](./help-proposal.svg) describes the approved placement order and non-overlay/no-safe-fit behavior. | pass for bounded proposal; old draft oracle is not approved |
| Constitutional target support | Constitution v3.2.0, amended in commit `09a3b0e`, requires a 17-inch minimum physical screen diagonal and 1280 x 720-or-larger logical-pixel viewport support on both native Windows and browser. Feature-specific verification has not been performed on either target; record each target's physical diagonal separately from its logical viewport. Neither requirement establishes help safe-fit. | not tested; verify both targets; no help-fit claim |
| Illustration format | PowerShell XML parsing and SVG root/namespace check passed for the revised illustration. | pass |
| Bounded architecture clarification | On 2026-12-19 the user authorized a proposal based on the approved no-safe-fit behavior. Optional unavailable-help feedback is now omitted, and the former detailed oracle is not a gate. Presentation feasibility remains for implementation and verification. | bounded architecture approved; implementation proceeds with engineering defaults |
| UX reconciliation | Reviewed approved outcomes and [ux-proposal.md](./ux-proposal.md) against [spec.md](./spec.md) and dialog rules. The isolated pure selector over already-classified candidates (right, left, below, or none) is UX-unambiguous and does not define geometry or feedback. Placement feasibility, event/focus behavior and native/browser screen-reader support remain engineering verification items. | no residual product blocker; implementation and verification remain |
| User reaffirmation and implementation direction | On 2026-12-19 the user reiterated “if help can not fit: do not show,” then directed that detailed fit thresholds, optional status and speculative edge-case approvals need not be pursued. Independent test-first and implementation work may proceed without that old oracle or feedback. | implementation direction recorded; no approval of the old oracle or feedback behavior |
| Stage 2 safe-fit clarification | The former [detailed oracle](./ux-proposal.md#historical-draft-safe-fit-oracle-unapproved-not-a-gate) specified a speculative measurable fit and validation/resize comparison. The user explicitly directed that detailed thresholds and optional unavailable-help feedback need not be pursued. | **historical, unapproved; not a gate** — omit optional feedback as an engineering default and use a simple fit implementation |
| Stage 3 architecture approval and maintenance | User explicitly approved [architecture.md](./architecture.md) on 2026-12-19. This update preserves that approval and the no-safe-fit behavior, omits optional feedback, and distinguishes the independently specified selector from detailed fit classification. No incompatibility or new meaningful architecture decision has been identified. Geometry, event, focus and accessibility feasibility remain engineering verification items. | approval preserved; implementation and target verification remain |
| Stage 4 selector red | [test-first.md](./test-first.md) reconciles the isolated selector scope with remaining gates. At that stage `src/ui/components/stdwidget_dialog_help.rs` contained the focused precedence test and explicitly unimplemented stub, registered only for tests. On 2026-12-19, `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder selects_first_safe_placement_in_approved_order` compiled and ran: 0 passed, 1 failed, 192 filtered out, exit 101; the failure was the deliberate `placement selection is not implemented` panic. Only the first case reached the stub. No selector logic or UI was implemented at that stage. | **red** — executable intended failure; no integration evidence |
| Stage 5 selector green | Replaced the stub with the production-compiled pure selector, without wiring a dialog. On 2026-12-19, `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder selects_first_safe_placement_in_approved_order` passed: 1 passed, 192 filtered out; `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder` passed: 193 passed; `$env:CARGO_INCREMENTAL='0'; cargo check --bin wbs-builder` passed; `$env:CARGO_INCREMENTAL='0'; cargo fmt --check` passed after formatting the selector. See [test-first.md](./test-first.md). | **green** — isolated policy only; no help UI or integration evidence |
| Stage 6 selector review | The code-reviewer reviewed commit `564fc96` against its parent and reran the targeted selector test: 1 passed. No high-confidence correctness findings. Iced routing, Tasks, modal isolation and transactional behavior were not applicable to this isolated unwired selector. | pass — bounded selector review only |
| Product/UX help inventory | On 2026-12-19 the user explicitly approved the classifications in [help-inventory.md](./help-inventory.md): move instructional text—including shortcuts and staged-save guidance—from Attributes and Yes/No, Choice, Integer, Number and Date settings to external help, preserving wording and conditional Date custom-format behavior. Exclude the entire removal confirmation, About, value editors, inline Text/Currency settings and native file picker. Keep confirmation consequences, validation errors and About content visible. The Yes/No view now uses a shared copy source; no content migration is claimed. | classification approved; migration not performed |
| Stage 4 Yes/No copy-source red | On 2026-12-19, the user approved continuation for the bounded test-first step. `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder instructional_copy_preserves_existing_text_and_order` compiled and ran: 0 passed, 1 failed, 193 filtered out, exit 101; it failed at the deliberate `Boolean settings instructional copy source is not implemented` panic. The test defines the exact two strings and their order for a planned local source; the assertion has not yet compared them. The test-only stub and unchanged production view do not prove displayed text, view/source linkage, widget order, styling or layout. See [test-first.md](./test-first.md). | **red** — intentional stub; no extraction or rendered-view evidence |
| Stage 5 Yes/No copy-source green | Replaced the stub with a production-compiled component-local immutable source and made the existing view use it. On 2026-12-19, the targeted test passed: 1 passed, 193 filtered out; component tests passed: 2 passed, 192 filtered out; binary tests passed: 194 passed. Formatting and diff whitespace checks passed. Exact commands and evidence limitations are in [test-first.md](./test-first.md). The source diff preserves the two inline widgets, their order, size, color and surrounding spacing; no rendered-view test or manual native/browser verification was performed. | **green** — copy preparation only; no UI migration |
| Stage 6 Yes/No copy review | The code-reviewer reviewed commit `4d0db51` against its parent and reran `cargo test --bin wbs-builder instructional_copy_preserves_existing_text_and_order`: 1 passed. No correctness findings; copy, widget order and styling match the prior source, and validation, events and Tasks were unchanged. Native/browser rendered behavior was not verified. | pass — bounded copy-preparation review only |
| Lifecycle slice feasibility review | At plan time, repository inspection found no existing help request/completion ingress. T-01 now adds the local Boolean Help Request/Close events on the existing Boolean → definitions → workspace → app route; no `?` control emits them yet. The initial proposed persistent instance/generation guard was a precaution for a hypothetical delayed geometry result; the measured synchronous-composite resolution does not need it. | local route exists; no UI ingress or async identity/counter |
| Stage 3 implementation plan and tasks | Added [plan.md](./plan.md) and [tasks.md](./tasks.md), preserving approved architecture and UX while replacing the prior standalone-selector/copy-only next-step with a production-connected Yes/No vertical slice. IDs T-01–T-06 define paths, event behavior, measured layout, Task mapping, acceptance coverage, and manual scenarios. The earlier async completion branch is superseded by synchronous `Widget::layout` measurement. | plan/tasks actionable; no feature implementation claimed |
| T-01 production-route lifecycle | Implemented Boolean Help Request/Close as `Closed → Checking → Closed`; both events return before common edit/error-clearing logic. The app route test verifies the active child, invalid draft, dialog and field errors, touched state, and unstaged project value remain unchanged. A component test verifies the same state preservation. Draft/validation snapshots are `#[cfg(test)]` only; no shell-facing state query was added. Targeted route test passed (1 test); Boolean component tests passed (3); affected `boolean_` tests passed (7); full `cargo test --bin wbs-builder` passed (196). Exact final checks are in [test-first.md](./test-first.md). No visible control, panel, geometry, fit result, focus task or resize route was implemented. | **green, partial lifecycle only** — no UI/fit evidence |

**Historical T-02 feasibility stop (2026-12-19):** No production code was changed.
The existing shell's `responsive` callback gets available size before the
nested Boolean panel is laid out. The child is inside the definitions
dialog's fixed-width stack, and the panel's content-sized height and
scrollable validation depend on actual layout. Iced 0.14's `Stack` lays
out its layers independently; the shell cannot use the resulting child
bounds in its existing view callback. A viewport-only calculation therefore
cannot establish safe external placement. A measured composite or another
verified layout mechanism, including resize and event isolation, is needed
before a usable control can be shipped. This is a technical implementation
blocker, not a claim that Iced cannot implement the feature.

The original inline instructions and validation remain in place. No fake
fit, permanently closed panel, or unconnected green transition was added.
T-01's request/close lifecycle is now green; T-02 remains incomplete. The
partial lifecycle does not establish a visible control or help UI. See
[test-first.md](./test-first.md) and [tasks.md](./tasks.md) for evidence and
remaining work. Native, browser, focus, task, resize and accessibility
behavior have not been verified. The historical fit oracle is not approved.

**Resolution (2026-12-19):** The viewport-only fit concern is resolved as a
specific implementation design in
[architecture.md](./architecture.md#engineering-resolution-of-the-t-02-layout-blocker-2026-12-19).
The active nested child becomes a sibling in a measured viewport composite;
its actual `Node`s are laid out and positioned in the current `Limits`, rather
than inferred from the responsive callback's size. T-01 now passes as a
meaningful production route/state test (`Closed -> Checking -> Closed`) while
preserving invalid input; T-02 must independently test the real measured
layout. This design resolution does not claim layout, native/browser or
accessibility verification. No async request counter is needed unless a real
delayed effect is added later.

**Next gate**: Review the completed bounded event-delegation diff before any
further implementation. Then separately prove operation, overlay and typed
Task routing before wiring viewport composition and production Yes/No
controls. Keep T-01 lifecycle, measured layout and widget-routing evidence
distinct; do not infer fit from a viewport threshold or claim feature completion.

Residual risks are engineering verification items, not unresolved product
approvals: prove Iced/event/routing, resize and modal behavior; verify native
and browser presentation; and run manual/accessibility checks. Record
limitations rather than claiming unsupported behavior. Feature-specific
verification has not been performed on either target. The 17-inch minimum
physical screen diagonal and 1280 x 720-or-larger logical viewport support on
native Windows and browser are separate requirements; record measurements
independently. The former oracle remains historical, unapproved and not a gate;
do not adopt it as an explicit threshold. The core UX and specification
directions are approved. Optional unavailable-help feedback is omitted by
engineering default and is not required.
