# Feature Abstract: external-dialog-help

**Feature Number**: 007

**Short Name**: external-dialog-help

**Feature Branch**: `007-external-dialog-help`

**Status**: Requirements and inventory classification agreed; architecture
approved; isolated selector and Yes/No copy-source tests green; no
production-connected lifecycle test slice identified; Stage 2 safe-fit oracle
drafted, not approved or verified; unavailable-help feedback unresolved; UI
integration gated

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
the icon implemented. Unavailable-help feedback and safe-fit geometry remain
undecided.

## Progress

- [x] Requirements agreed
- [ ] Specification clarified
- [ ] UX presentation approved
- [x] Architecture approved
- [ ] Plan created
- [ ] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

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
- On 2026-12-19 the user explicitly approved the UX proposal as discussed,
  including the clarifications above. Detailed key/repeat handling, focus
  restoration and pointer behavior elaborate that direction and remain
  unverified.
- On 2026-12-19 the user explicitly approved the stacked-below fallback when
  neither side fits, and clarified that help must not show if even that layout
  cannot fit without hiding validation. The same safe-fit rule applies if an
  open panel becomes too large after a viewport change.
- Unavailable-help feedback is still an unresolved material product/UX
  decision. Neither showing nor omitting feedback is approved, including on
  resize closure. Help safe-fit geometry remains undecided. Constitution
  v3.2.0 separately requires a minimum physical screen diagonal of 17 inches
  and support for 1280 x 720 logical-pixel viewports and larger on both native
  Windows and browser targets. Physical screen diagonal and logical viewport
  dimensions are distinct, and neither requirement establishes that help
  safely fits.
- On 2026-12-19 the user clarified that architecture may proceed within the
  approved no-safe-fit behavior without deciding or implementing optional
  unavailable-help feedback. Neither showing nor omitting feedback is
  approved. The user subsequently approved the architecture and requested
  continuation on 2026-12-19.
- On 2026-12-19 the user reiterated, “if help can not fit: do not show.”
  This is reaffirmation of the already-approved no-safe-fit outcome, not a new
  presentation choice. It does not settle unavailable-help feedback or approve
  the draft safe-fit oracle. The user also requested continuation of
  independent test-first work. An internal lifecycle/state test can be
  separated from those open product decisions when it uses externally supplied
  preclassified safe/unsafe results, tests cancellation and stale-completion
  rejection, and makes no geometry, rendering, or unavailable-status
  assertion. This does not clarify the specification or unblock user-visible
  integration.
- Follow-up repository review on 2026-12-19 found that this permission is
  conditional: no existing production help request/completion ingress or
  dialog-instance identity survives child recreation. A synthetic reducer test
  would therefore be disconnected from production routing and stale-result
  ownership. Do not add it until a concrete ingress and persistent identity
  owner are part of an approved implementation boundary; see the lifecycle
  feasibility review in [architecture.md](./architecture.md).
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
- That classification approval does not settle unavailable-help feedback:
  neither showing nor omitting a status is approved. It does not define or
  approve safe-fit geometry. No 1280 x 720 fit behavior is inferred.
- A new [draft safe-fit oracle](./ux-proposal.md#draft-safe-fit-oracle--explicit-approval-required)
  proposes actual-viewport, clipped content-relative validation comparisons,
  non-overlapping panels, reachable pinned actions, and a focusable scroll
  region showing at least one complete rendered line of actual help. It also
  proposes how to compare after scrolling and unavoidable viewport-only
  clipping after resize. These are recommendations requiring explicit user
  approval, not established thresholds, approved UX, implementation evidence
  or a decision on unavailable-help feedback.
- The UX proposal and SVG are design artifacts only, not screenshots or
  implementation evidence. The proposal records the approved fallback and
  too-small/unsafe-fit exception, leaves feedback undecided, and identifies
  feasibility and screen-reader risks. User-visible help behavior remains
  gated on the open feedback decision and applicable specification and UX
  approvals. The isolated placement selector described below is not blocked
  by that feedback decision.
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
| Requirements agreed | User explicitly approved the scope and acceptance outcomes on 2026-12-19, including the right/left/stacked-below placement fallback and not showing help when no safe layout fits without hiding validation. Unavailable-help feedback and help safe-fit geometry remain undecided. Constitution v3.2.0, amended in commit `09a3b0e`, separately requires a minimum 17-inch physical screen diagonal and support for 1280 x 720 logical-pixel viewports and larger on both targets; neither defines help fit. See [Approval](./spec.md#approval). | pass — except unresolved feedback decision |
| Specification consistency review | Updated [spec.md](./spec.md) to state the approved fallback, too-small/validation exception, independent AC-3/SC-003 scenario, unresolved feedback choice, and approval evidence. The feedback recommendation in the specification is not approval. | pass for recorded scope — full clarification and UX/product gates remain |
| User UX approval | User explicitly approved the UX proposal as discussed on 2026-12-19, including the recorded right/left, dismissal, invalid-Save and scrolling clarifications. The stacked-below fallback was not part of that earlier approval and was approved separately in the subsequent scope refinement recorded in [spec.md](./spec.md#approval). | pass — discussed UX only; separate scope refinement recorded |
| UX proposal and illustration | [ux-proposal.md](./ux-proposal.md) records right, left, then stacked-below behavior; visible validation and a usable/dismissible panel; too-small and resize closure; and unresolved feedback. [help-proposal.svg](./help-proposal.svg) describes the approved placement order and non-overlay/no-safe-fit behavior. | pass for bounded proposal; feedback and applicable UX approval remain open |
| Constitutional target support | Constitution v3.2.0, amended in commit `09a3b0e`, requires a 17-inch minimum physical screen diagonal and 1280 x 720-or-larger logical-pixel viewport support on both native Windows and browser. Feature-specific verification has not been performed on either target; record each target's physical diagonal separately from its logical viewport. Neither requirement establishes help safe-fit. | not tested; verify both targets; no help-fit claim |
| Illustration format | PowerShell XML parsing and SVG root/namespace check passed for the revised illustration. | pass |
| Bounded architecture clarification | On 2026-12-19 the user authorized a proposal based on the approved no-safe-fit behavior while leaving unavailable-help feedback unresolved. No approved behavior blocks that bounded proposal; presentation details and feasibility remain for subsequent design and verification. | bounded proposal may proceed; no implementation authorization |
| UX reconciliation | Reviewed approved outcomes and [ux-proposal.md](./ux-proposal.md) against [spec.md](./spec.md) and dialog rules. The isolated pure selector over already-classified candidates (right, left, below, or none) is UX-unambiguous: it does not define geometry, render/change UI, or decide unavailable-help feedback. Placement feasibility, event/focus behavior and native/browser screen-reader support remain unverified. | no UX blocker for the isolated selector; user-visible implementation gates remain |
| User reaffirmation and independent lifecycle-test gate | On 2026-12-19 the user reiterated, “if help can not fit: do not show,” reaffirming the previously approved no-safe-fit outcome. This is not a new presentation choice and does not settle unavailable-help feedback or approve the draft safe-fit oracle. The user requested continuation of independent test-first work. An internal lifecycle/state test using externally supplied safe/unsafe classifications and checking cancellation/stale-completion handling does not require either open decision if it makes no geometry, rendering or status assertion. No code/tests are included in this documentation update. | independent bounded test-first work is not blocked; specification clarification and user-visible integration remain gated |
| Stage 2 safe-fit clarification | [Draft oracle](./ux-proposal.md#draft-safe-fit-oracle--explicit-approval-required) specifies proposed measurable fit, partial-validation preservation, minimum readable content and resize comparison; records conservative rejection and viewport-only clipping tradeoffs. No feasibility or target verification performed. | **draft; explicit user approval required** — feedback still undecided |
| Stage 3 architecture approval and maintenance | User explicitly approved [architecture.md](./architecture.md) on 2026-12-19. This narrow documentation maintenance preserves that approval and the no-safe-fit behavior, records the amended constitutional verification requirements, and distinguishes the independently specified selector from fit classification. No incompatibility or new meaningful architecture decision has been identified. Feedback remains unresolved; geometry, event, focus and accessibility feasibility remain unverified. | approval preserved; implementation gates and target verification remain |
| Stage 4 selector red | [test-first.md](./test-first.md) reconciles the isolated selector scope with remaining gates. At that stage `src/ui/components/stdwidget_dialog_help.rs` contained the focused precedence test and explicitly unimplemented stub, registered only for tests. On 2026-12-19, `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder selects_first_safe_placement_in_approved_order` compiled and ran: 0 passed, 1 failed, 192 filtered out, exit 101; the failure was the deliberate `placement selection is not implemented` panic. Only the first case reached the stub. No selector logic or UI was implemented at that stage. | **red** — executable intended failure; no integration evidence |
| Stage 5 selector green | Replaced the stub with the production-compiled pure selector, without wiring a dialog. On 2026-12-19, `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder selects_first_safe_placement_in_approved_order` passed: 1 passed, 192 filtered out; `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder` passed: 193 passed; `$env:CARGO_INCREMENTAL='0'; cargo check --bin wbs-builder` passed; `$env:CARGO_INCREMENTAL='0'; cargo fmt --check` passed after formatting the selector. See [test-first.md](./test-first.md). | **green** — isolated policy only; no help UI or integration evidence |
| Stage 6 selector review | The code-reviewer reviewed commit `564fc96` against its parent and reran the targeted selector test: 1 passed. No high-confidence correctness findings. Iced routing, Tasks, modal isolation and transactional behavior were not applicable to this isolated unwired selector. | pass — bounded selector review only |
| Product/UX help inventory | On 2026-12-19 the user explicitly approved the classifications in [help-inventory.md](./help-inventory.md): move instructional text—including shortcuts and staged-save guidance—from Attributes and Yes/No, Choice, Integer, Number and Date settings to external help, preserving wording and conditional Date custom-format behavior. Exclude the entire removal confirmation, About, value editors, inline Text/Currency settings and native file picker. Keep confirmation consequences, validation errors and About content visible. The Yes/No view now uses a shared copy source; no content migration is claimed. | classification approved; migration not performed |
| Stage 4 Yes/No copy-source red | On 2026-12-19, the user approved continuation for the bounded test-first step. `$env:CARGO_INCREMENTAL='0'; cargo test --bin wbs-builder instructional_copy_preserves_existing_text_and_order` compiled and ran: 0 passed, 1 failed, 193 filtered out, exit 101; it failed at the deliberate `Boolean settings instructional copy source is not implemented` panic. The test defines the exact two strings and their order for a planned local source; the assertion has not yet compared them. The test-only stub and unchanged production view do not prove displayed text, view/source linkage, widget order, styling or layout. See [test-first.md](./test-first.md). | **red** — intentional stub; no extraction or rendered-view evidence |
| Stage 5 Yes/No copy-source green | Replaced the stub with a production-compiled component-local immutable source and made the existing view use it. On 2026-12-19, the targeted test passed: 1 passed, 193 filtered out; component tests passed: 2 passed, 192 filtered out; binary tests passed: 194 passed. Formatting and diff whitespace checks passed. Exact commands and evidence limitations are in [test-first.md](./test-first.md). The source diff preserves the two inline widgets, their order, size, color and surrounding spacing; no rendered-view test or manual native/browser verification was performed. | **green** — copy preparation only; no UI migration |
| Stage 6 Yes/No copy review | The code-reviewer reviewed commit `4d0db51` against its parent and reran `cargo test --bin wbs-builder instructional_copy_preserves_existing_text_and_order`: 1 passed. No correctness findings; copy, widget order and styling match the prior source, and validation, events and Tasks were unchanged. Native/browser rendered behavior was not verified. | pass — bounded copy-preparation review only |
| Lifecycle slice feasibility review | Repository inspection found no existing help request/completion ingress or persistent dialog-instance identity for a lifecycle state test to exercise. Definitions dialogs and nested settings states are recreated, while their current event routes identify only the event/dialog type. See the lifecycle gate review in [architecture.md](./architecture.md). | no production-connected lifecycle slice identified; no controller/test added |

**Next Gate**: Do not add a disconnected lifecycle controller or test. A
production-connected lifecycle slice first needs a concrete help
request/completion ingress and an instance-identity owner that survives dialog
recreation; the current dialog routes and state do not provide either. For
user-visible integration, obtain an explicit decision on the proposed
measurable safe-fit oracle and its validation/resize tradeoff; separately
resolve unavailable-help feedback and the applicable specification and UX
gates. No help text was migrated, and no icon, mutable help state,
routing/effect behavior or feedback decision was added.
The source test does not establish rendered behavior; native and browser
visual verification remains outstanding. This step does not create a plan
or tasks.

User-visible UI integration remains gated: neither showing nor omitting
unavailable-help feedback is approved, safe-fit geometry and usable-panel
criteria are not approved, and placement feasibility/accessibility remain
unverified. The inventory distinctions must remain exact: migrate the
approved instructional text in Attributes and Yes/No, Choice, Integer, Number
and Date settings; preserve the conditional Date custom-format behavior; and
exclude the entire removal confirmation, About, value editors, inline
Text/Currency settings and native file-picker/import UI. The reviewed selector
is green and production-compiled but not wired to an event or dialog; it does
not classify candidates, define safe-fit geometry, render or change UI, or
decide unavailable-help feedback. Plan created and Tasks created remain
unchecked. The 17-inch minimum physical screen diagonal and 1280 x 720-or-
larger logical viewport support on native Windows and browser are separate
requirements; record the two measurements independently for each target.
Feature-specific verification on either target has not been performed;
neither requirement establishes help safe-fit; the new proposed oracle is not
approved, and no verification pass is claimed. Approval evidence is recorded in
[spec.md](./spec.md#approval); committed product scope evidence is
7879a42d22892b58bf331859f18b353dbdf71d1a; the bounded architecture
clarification was recorded in 413bdcf.
