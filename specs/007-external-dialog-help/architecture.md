# External dialog help — Stage 3 architecture proposal

**Status: Approved by the user on 2026-12-19; implementation gates remain.**
Inputs: [specification](./spec.md), [UX proposal](./ux-proposal.md), and
[abstract and gates](./abstract.md). This proposal does not decide whether or
how unavailable-help feedback is shown, on either activation or resize.
Neither displaying nor omitting feedback is approved. Constitution v3.2.0,
amended in commit `09a3b0e`, requires a minimum physical screen diagonal of
17 inches and application support at 1280 x 720 logical-pixel viewports and
larger on both native Windows and browser. These are separate requirements:
neither establishes that help fits at 1280 x 720 or defines help-fit
thresholds. Feature-specific verification on both targets has not been
performed. The user approved this bounded architecture despite the open
feedback issue; geometry, event and accessibility feasibility remain
unverified.

## Assumptions and repository evidence

- `Cargo.toml` enables Iced 0.14 `advanced`, `wgpu`, `webgl`, `tokio`, and
  image/font features; `Cargo.lock` resolves `iced` 0.14.0, `iced_widget`
  0.14.2 and `iced_winit` 0.14.1. Native and wasm are supported targets, not
  proven-equivalent implementations.
- `src/main.rs` uses `iced::application`, `App::update`, `view::view` and
  `App::subscription`. `src/view.rs::ShellView::view` already uses
  `responsive` and `shell` stacks modal layers. `modal_overlay` centers the
  parent inside two `opaque` layers. The definitions editor adds its own
  nested modal stack inside a **fixed-width** parent
  (`src/ui/components/stdwidget_attribute_editor.rs::panel`). That nested
  container is not a viewport-sized space; external help for a child cannot
  just be appended inside it and assumed to fit.
- `stdwidget_dialog::panel` fixes width, caps a scrollable content area, and
  keeps actions outside that scrollable; `src/ui/style.rs` owns dimensions
  and styles. `observe_blur`, `collect_blurs`, `focus_first`, `move_focus`
  and `FocusableAction` implement existing focus and validation conventions.
  `FocusableAction` handles Space, while existing Enter navigation is handled
  separately; Enter activation of `?` is not established by this wrapper.
- The user-approved classification in
  [help-inventory.md](./help-inventory.md) covers instructional text in
  Attributes and Yes/No, Choice, Integer, Number and Date settings, including
  shortcuts and staged-save guidance. Preserve the wording and meaning.
  Date's base instructions apply in other settings states; custom-format
  pattern/example instructions remain conditional on `DateFormat::Custom`.
  The classification excludes the entire removal confirmation (including
  cancellation instructions), About, value editors, inline Text/Currency
  settings and native file-picker/import UI. Keep confirmation consequences,
  About content, validation, labels and placeholders visible and unchanged.
  This is approval to migrate the classified text, not evidence that it has
  moved or that help UI exists. For a bounded preparation step, the existing
  Yes/No copy in `stdwidget_boolean_settings.rs::State::view` can be made a
  single component-local source consumed by that same view and eventual help;
  no broader copy registry is proposed. No current reusable help registry
  was found in the inspected components.
- The agreed outcome includes right, left, then separate stacked-below;
  no unsafe panel; close on unsafe resize; long help scrollable with focus
  in the region and Close; preserve initial focus, draft, validation and
  modality. Detailed event/focus recommendations in the UX proposal are
  design targets, **not verified Iced or platform capabilities**. If an
  approved outcome cannot be achieved, return to product/UX; do not silently
  degrade it.

## Component tree and ownership

```text
App (window events, platform subscription)
  WorkspaceState (project; active top-level modal; root coordination)
    definitions_draft / value_editor draft / About
      active dialog's help state and dialog-specific help content
      [definitions: only approved settings children have help; confirmation is excluded]
    viewport-sized modal surface (parent barrier + active dialog + help)
```

Recommend a small reusable **dialog-help controller plus viewport-level modal
composition**, used only for the six approved dialog types. Help belongs to
its active dialog instance, not a global singleton or the project model. Child
dialog state owns child help; the parent routes semantic events and owns modal
precedence. The removal confirmation, About, value editors, inline
Text/Currency settings and native file-picker/import UI remain excluded and
receive no help affordance. Keep domain validation and staged edits in their
current owners. A single shared layout/event adapter can be generic over local
messages; it must not import parent message enums.

| State | Owner and initial value | Mutations / invalidation and reset |
| --- | --- | --- |
| Project data, dialog draft, touched/errors | Existing workspace, editor and child states; existing initialization | Existing edit, blur, dependent validation, Save and Cancel. Help never commits or clears them. Invalid Save closes help and retains errors/draft; parent handles focus. |
| Help content / availability | Approved dialog component; immutable content follows existing conditions (including Date `DateFormat::Custom`) | Read-only view input. The approved six dialog types have help content; excluded dialogs do not. Removing content invalidates open/pending help. |
| Help phase and placement | Each active dialog's help controller: `Closed` initially; proposed `Checking(token)` and `Open(placement, token)` | Request starts a check, valid result opens; Close, qualifying key, outside click, invalid Save, parent/child transition, unavailable content or unsafe layout closes. Parent close/cancel drops controller. No help work mutates project data. |
| Geometry snapshot and visibility | Controller stores only last measured snapshot plus generation; unknown initially | Invalidate on viewport, dialog/validation/content/scroll/layout changes. Snapshot must cover viewport, parent and actions, and the portions of validation actually visible before help; stale/unknown data is never proof of a safe fit. |
| Gesture/focus bookkeeping | Active help controller, empty initially | Track the opening physical key/release and qualifying dismissal gesture as needed; clear on release, focus loss or dialog teardown. Help focus target/scroll position are widget state where possible; IDs are stable and instance-scoped. |
| Window identity / viewport change | App routes relevant window events to active owner, including during modals | Not a second source of truth for widget geometry. Invalidate previous measurements on resize and guard against another window or closed/reopened instance. |

No separate asynchronous content loading is proposed. Do not retain a help
controller after its dialog instance is replaced; give each dialog opening a
fresh instance identity, including nested reopen of the same type.

## Messages and outcomes

Names below describe a proposed contract, not existing Rust APIs.

| Component | Local events | Semantic result / parent action |
| --- | --- | --- |
| Help controller | `Request`, `Measured(instance, generation, result)`, `Close(reason)`, `ViewportChanged`, `LayoutInvalidated`, `Key(...)`, `Pointer(...)` | `None`, `NeedsMeasure`, `Opened`, `Closed(reason)`, `NeedsFocus(target)`, or `NeedsScroll(...)`; return local `Task<Event>` for effects if needed. No Save/Cancel outcome and no feedback behavior. |
| Each dialog | `Help(help::Event)` plus existing edit, blur, Save, Cancel | Delegate to its own help controller; map tasks back. Close help before existing parent action, with invalid-Save and parent/child focus taking precedence. Existing staged Save/Cancel outcomes are unchanged. |
| Definitions editor | Existing `Event::DateSettings`, `IntegerSettings`, etc.; add local help delegation where applicable | Delegate to the active child instance or its own controller, not both. Route child outcomes and tasks explicitly. Preserve its special handling of delayed `NameBlur`. |
| Workspace / App | Existing `workspace::Message::Definition`, `ValueEditor` and `app::Message::Workspace`; proposed typed route for viewport and other top-level help owners | Route to the currently active modal identity, even when existing modal guards block unrelated messages. The App remains responsible for window identity and filtering. |

For measurement, `result` must distinguish complete geometry from
missing/inconsistent geometry or failure. An incomplete result cannot certify
fit. An `Open` panel must be reevaluated after layout-affecting events,
including edits/blur that add validation, child activation, scrolling,
content change, and viewport changes, not just resize.

## Message and task flow

Existing end-to-end example: the Date settings Save button emits
`date_settings::Event::Save`; `editor.view().map(Event::DateSettings)` in
`stdwidget_attribute_editor::panel` maps to the definitions `Event`;
`AttributeEditorView::view().map(view::Event::Definition)` in `src/view.rs`
and `view::route_event` map it to
`app::Message::Workspace(workspace::Message::Definition(...))`.
`App::update` calls `workspace.update`; its modal guard admits Definition;
`update_definitions` calls `draft.update`, which delegates to the active date
child and stages its successful `Outcome::Save` in the definitions draft.
This is explicit dispatch, not event bubbling.

Proposed Date `?` follows the same chain:

```text
? -> help::Event::Request -> date_settings::Event::Help
  -> .map(definitions::Event::DateSettings)
  -> .map(view::Event::Definition) -> view::route_event
  -> app::Message::Workspace(workspace::Message::Definition(...))
  -> App::update -> WorkspaceState::update -> update_definitions
  -> definitions::State::update -> active date State::update
  -> help controller update -> measurement/focus Task or semantic outcome
```

Any `Task<help::Event>` must map through `date_settings::Event::Help`,
`definitions::Event::DateSettings`, `workspace::Message::Definition`, then
`app::Message::Workspace`; the **completion** returns along the same explicit
update path to the same active instance. For top-level definitions omit the
date boundary; for a package dialog use its own
`view::Event::ValueEditor -> workspace::Message::ValueEditor` path. If
effects remain orchestrated by `update_definitions` rather than returned by
child `update`, preserve the same types and all mappings. Current
`MoveDateFocus` already maps date -> definitions -> workspace, then App maps
workspace -> app (`src/app/workspace/definitions_editor.rs`, `src/app.rs`).
Blur collection must use the exact local message type stored by
`observe_blur`, then map at the enclosing boundary, as existing child focus
tasks do.

Resize currently reaches `App::handle_event` through
`events::forward_event`; only the Windows branch responds to resize, by
querying maximization. Extend routing conceptually for all supported targets,
without losing that Windows task: route `(window id, size)` to active modal,
invalidate geometry and reevaluate. `WorkspaceState::update` modal guards
must admit the narrowly scoped event/completion for the active identity;
they must still block background table, menu, and other modal messages.
Do not install duplicate captured-key listeners: existing
`forward_editor_escape` and `forward_definitions_key` can otherwise duplicate
help handling. Route keys to help before parent shortcuts while it is active.

**Cancellation and stale effects:** tag a measurement with window, modal
instance, and monotonically changing layout/request generation. Increment on
every invalidation, new request, close, child replacement and teardown; accept
completion only for the active window, same active dialog and generation,
expected phase, and current content/validation revision. Stale success *and*
failure do nothing. Check again before issuing delayed focus/scroll effects;
avoid queuing a focus effect before the matching panel exists. A focus effect
already dispatched may not be retractable: prove scheduling/order and prevent
it targeting a replacement instance by unique widget IDs; test teardown races.
Drop pending work or use an abort handle only if an actual cancellable task is
introduced; identity guards remain necessary. No timer or external stream is
needed for help itself. The existing import request identity pattern in
`src/app/workspace/import.rs` is a useful precedent, not a guarantee of
widget-operation ordering.

## Lifecycle slice feasibility gate — repository review

The previously permitted independent lifecycle/state test was conditional on
using an actual production ingress and owner. Inspection does not find that
seam today:

- `src/ui/components/stdwidget_boolean_settings.rs::Event` currently has
  `Default`, `Blur`, `MoveFocus`, `Save`, and `Cancel`; its `State::update`
  has no help request, classification result, or completion event. The other
  settings components likewise have no help ingress or help state.
- The nested production route does exist for ordinary dialog events:
  Boolean widget event -> `stdwidget_attribute_editor::Event::BooleanSettings`
  -> `view::Event::Definition` -> `workspace::Message::Definition` ->
  `WorkspaceState::update_definitions` -> the active Boolean settings
  `State::update`. But no production widget emits a help event on that route,
  and adding one solely to exercise a controller would invent the ingress
  this test gate forbids.
- The definitions owner creates a fresh `stdwidget_attribute_editor::State`
  in `WorkspaceState::open_definitions_draft`; `Event::OpenTypeSettings`
  creates a fresh child settings `State`, and child Save/Cancel clears that
  child option. These routes carry no dialog-instance identity. A local
  generation counter would therefore restart on recreation, and a delayed
  completion addressed only by the existing event variant could be delivered
  to a newly opened child of the same type.
- `src/app/workspace/import.rs::ImportState` demonstrates a request counter
  and active-request guard, but it belongs to a distinct import owner and
  cannot identify a definitions/settings dialog instance. Window resize is
  not a substitute for help ingress: `App::handle_event` only acts on resize
  in its Windows branch, and `WorkspaceState::permits_window_message`
  rejects window messages while a modal is open. No current path produces
  externally preclassified help-fit results.

Thus a reducer test fed synthetic Request/Measured events could test an
abstract state machine without geometry, rendering, or feedback, but it would
not verify production ingress, parent mapping, active-instance ownership, or
stale completion rejection after recreation. Do not add that disconnected
controller/test or a standalone instance counter with no production
completion guarded by it. The approved safe/unsafe selector remains a
separate, already-green policy test.

The smallest useful next production-connected slice, **after the applicable
product/UX/specification gates**, is one nested Yes/No lifecycle integration:
use the existing Boolean -> definitions -> workspace event path for
request/result events, allocate a monotonically increasing settings-instance
identity in the longer-lived workspace/definitions owner when opening that
child, include it and a request generation in results, and accept a result
only while that exact child instance and request are active. A focused
observable test would open Yes/No, request help, close/cancel the child,
reopen Yes/No, deliver the old safe and unsafe results, and assert the new
child remains closed while its draft and validation are unchanged; then
deliver a current preclassified safe result and assert only the current
instance transitions. This defines neither classification geometry nor view,
feedback, or a help widget; these events should be wired only along with a
real approved request ingress, not exposed as an artificial test hook.

## Fit, viewport and layout proposal

1. Keep a single viewport-sized modal surface inside the existing shell's
   `responsive` area, above the background barrier. Compose active parent and
   external help as siblings in that surface; for nested dialogs, lift the
   active child's external surface to viewport level while preserving the
   parent and its barrier. This is a proposed restructuring, not proof it
   compiles or preserves all current hit testing and focus traversal.
2. Measure the actual dialog, actions, relevant validation and clipping
   regions, not just width constants. Carry coordinates in one logical
   coordinate space and account for scroll offsets, nesting and viewport
   intersections. Capture the **already visible portions** of validation
   before a request or layout change; a candidate must retain those portions
   visible, not merely keep error state populated. Re-check visible errors
   after edits, blur and any scroll; parent actions and help Close must remain
   reachable. Do not assume all errors are simultaneously visible before the
   request.
3. A future fit evaluation may assess candidate rectangles against actual
   viewport, dialog, validation, action and panel geometry. Candidate
   rectangles must be in bounds, separated from the dialog and not cover
   validation/actions, with a genuinely usable scroll region and accessible
   Close; preserve the current parent content and visible validation. Keep
   that evaluation separate from the independently specified pure placement
   selector: given candidates already classified as safe or unsafe, the
   selector chooses the first safe candidate in right/left/below order, or
   none. It does not measure or classify fit, define usability or validation
   visibility, or choose unavailable-help feedback. Final sizing and
   usable-area criteria require UX/product agreement and target tests. The
   constitutional 17-inch physical-screen minimum and 1280 x 720-or-larger
   logical-viewport support requirement are distinct; neither is a help-fit
   threshold or proves help fits at 1280 x 720.
   The stacked candidate may constrain the parent's independently scrollable
   content only if the visibility comparison proves the requirement.
4. Treat unknown or stale geometry conservatively: it cannot justify rendering
   an open panel. Evaluate safety against the **current** layout in the
   viewport-level rendering path, not only after an asynchronous resize
   message; an unsafe panel must not be drawn while waiting for the update
   that closes it. The view stays read-only; state transition/cleanup happens
   in update. If current safety cannot be established without a transient
   unsafe or validation-hiding frame, this architecture is not yet feasible.
   Do not assume a `responsive` closure can mutate state or emit messages.
5. Candidate mechanism: use `responsive`'s current available `Size` for the
   shell viewport and an `advanced::Widget`/widget `Operation` to query
   identified container, scrollable and validation bounds and clipping;
   geometry traversal and prospective layout may require a dedicated composite
   widget measuring both children in one layout pass. Existing layout APIs
   do **not** by themselves prove that all visible text, scroll clipping,
   prospective candidate layout, and render/update synchronization can be
   reliably measured. Prototype these in a later authorized stage before
   relying on them. `window::size` is only a window-size query, not proof of
   the canvas/content viewport; resize delivery and scaling must be verified
   on browser and native.

Concrete checked APIs in the locally installed dependency sources:
`iced_widget-0.14.2/src/helpers.rs::responsive` supplies maximum available
space at layout; `iced_core-0.14.0/src/widget/operation.rs::Operation`
exposes `container`, `scrollable` (including bounds and translation),
`focusable`, `text`, `custom`, traversal and `finish`; the repository uses
`iced::advanced::widget::operate` and scoped operations in
`stdwidget_dialog.rs`. `iced_runtime-0.14.0/src/window.rs` supplies
`resize_events()` and `size(id) -> Task<Size>`.
`iced_core::Layout::bounds` and `layout::Node::bounds` exist. These APIs
are evidence for possible building blocks, **not verified fit or
accessibility support**.

## Events, focus and modal isolation

- Keep initial parent focus and order unchanged when opening the parent.
  The `?` must be separately focusable and support pointer, Enter and Space.
  On safely opening help, propose focus to a named focusable help region and
  an independently scrollable body with pinned Close. Current
  `FocusableAction` is not itself proof of focusable scroll-region semantics,
  Enter activation or screen-reader names. A suitable wrapper/custom widget
  and/or platform adaptation requires verification.
- While help is open, process the UX proposal's navigation/scroll exceptions,
  Tab transitions, Close activation and modifiers before generic dismissal.
  Other key presses close help and are consumed; do not type into the parent
  or trigger parent shortcut. Escape closes help first. Protect the opening
  key's repeat and release and suppress a dismissal gesture's repeat/release
  from reaching the newly focused parent. The checked
  `iced_core-0.14.0/src/keyboard/event.rs` exposes `physical_key`, `repeat`
  on `KeyPressed`, and `KeyReleased`; actual platform delivery, OS/browser
  reserved keys and repeat/release suppression remain unverified.
- Pointer/touch inside help is handled there; an outside click closes it,
  and a click on an active parent target should reach that target **once**.
  Clicking `?` closes rather than reopening. Background clicks remain blocked
  by the existing modal barrier; drag and scrolling are not clicks. Parent
  focus and blur validation win on parent action, and invalid Save uses the
  parent's error/focus path rather than restoring `?`. Close/Escape/unsafe
  resize can request restoration to `?` only if still present, active and
  enabled; parent close, child modal and explicit parent focus take precedence.
- `iced_futures-0.14.0/src/event.rs::listen_with` observes runtime event
  status; it is not an interception mechanism that consumes an event before
  widget dispatch. `iced_widget-0.14.2/src/stack.rs::update` visits children
  in reverse and stops on capture; `iced_core::Shell::capture_event` is
  available during widget update. Therefore a viewport-level event wrapper
  may be needed to classify before child dispatch, consume keys, or forward
  an outside press once without capture; this interaction is **unverified**.
  A subscription alone cannot guarantee single delivery or prevent shortcuts.
- `iced_widget-0.14.2/src/scrollable.rs` captures wheel input when scrolling
  succeeds or a scroll transaction exists; boundary behavior cannot be
  assumed to prevent propagation. `iced_runtime::widget::operation` provides
  `scroll_by`, `scroll_to`, `snap_to`, and `focus`; explicit keyboard scrolling,
  wheel/touch boundary containment, and ensuring parent/browser page does not
  scroll require tests. `src/startup.rs` has a browser capture-phase keyboard
  adapter, including a separate Ctrl+Z path; reconcile it with modal help and
  avoid duplicate handling. Screen-reader names, expanded state, reading
  order, announcements, focus and scroll access are unverified on both targets.

## Module layout

- Existing `src/ui/components/stdwidget_dialog.rs`: shared panel, focus, blur
  and modal conventions; extend narrowly if proven sufficient.
- Proposed `src/ui/components/stdwidget_dialog_help.rs`: local controller,
  typed events/outcomes and the pure selector over already-classified
  placement candidates; keep rendering/advanced composite here or in a
  neighboring module only if complexity warrants it.
- Existing `src/ui/components/stdwidget_attribute_editor.rs` and settings
  components: own dialog-specific help and child mappings. Existing
  `src/view.rs`, `src/app.rs`, `src/app/events.rs`, and
  `src/app/workspace/definitions_editor.rs`: viewport composition, typed
  routing, event ordering and Task mapping. Other dialogs change only if
  they are among the six approved dialog types; the removal confirmation,
  About, value editors, inline Text/Currency settings and native file-picker
  remain excluded.
- Existing `src/ui/style.rs`: approved shared styles and layout inputs; no
  fabricated help-fit threshold in this proposal. Constitutional viewport
  support remains a separate requirement to verify on both targets.

## Incremental independently verifiable boundaries

These are architectural sequencing boundaries, **not a generated plan or
task list and not authorization to implement**.

1. Implement and test the independently specified pure placement selector
   over candidates already classified as safe or unsafe: choose right, then
   left, then below, or none. This selector does not measure/classify fit,
   render UI, or decide unavailable-help feedback; that unresolved feedback
   decision does not block this isolated policy step.
2. Prepare one approved dialog's copy without changing its UI: for Yes/No,
   add a component-local immutable source for the two existing instructional
   strings in `stdwidget_boolean_settings.rs::State::view`; keep rendering
   both strings inline, in their current order and style, from that source.
   The component module owns this immutable copy; the existing view and
   eventual help view consume the same source, not duplicates. Test-first
   contract: assert the source returns those two exact strings in order, and
   keep the existing view's text-widget order, styling and layout while
   switching it to consume that source. This adds no mutable state, messages,
   Tasks, subscriptions or routing boundary. It does not remove visible text,
   add an icon, or decide unavailable-help feedback. This step is independently
   useful because it creates an immediately used single source of truth for
   approved copy without requiring the gated help UI; it does not require a
   new generic content registry or unverified widget-tree test API.
3. Separately, after the applicable UX/product gates, agree on safe-fit and
   usable-panel criteria. Verify unchanged copy, excluded dialogs, validation
   and focus baseline. Then validate any fit evaluator using agreed measured
   geometry; prove viewport measurement and prospective layout, including
   resize and visible validation, on both targets before adopting them.
4. Verify one nested settings dialog end to end: own controller, rendering,
   typed mappings, blur/focus task preservation, active-instance guards,
   modal barrier and invalid Save. Separately exercise event capture and
   single pointer delivery; return infeasible UX details for decision.
5. Extend only to the six approved help-bearing dialogs, retaining each
   existing save/cancel and focus path. Verify the removal confirmation,
   About, value editors, inline Text/Currency settings and native file-picker
   remain unchanged and have no help icon. Verify native, wasm/browser and
   accessibility.

## Risks and open decisions

- **Blocker — fit/visibility proof:** existing nested stack is fixed width;
  measurement, prospective layout, clipping and no unsafe intermediate frame
  have not been proven. Fail-safe suppression and close must not be mistaken
  for proof that an actually safe layout opens. Test before implementation.
- **High — event capture and focus:** global listeners observe after widget
  dispatch; duplicate subscriptions, repeat/release, focus effects and browser
  Ctrl+Z handling may leak events or run a parent action twice. A custom
  composite and platform checks may be necessary.
- **High — stale geometry/completion:** resize, validation changes, scrolling,
  child reopen or late effects could obscure an error or focus a different
  instance. Use generations and instance IDs, and test actual operation timing.
- **High — accessibility:** a focusable painted widget is not proof of a
  named, scrollable screen-reader region, accessible `?`, or announcements.
  Validate native and browser assistive technology; escalate unsupported
  approved behavior.
- **Medium — fit criteria and copy preservation:** exact panel dimensions,
  usable region and visual treatment remain UX/product decisions. The
  inventory classification is approved, but migration must preserve its
  exact copy, exclusions and conditional Date behavior; no arbitrary
  help-fit threshold, missing wording or extra icon may be assumed.
- **Open product decision — unavailable-help feedback:** whether/how to
  present it remains unresolved for both activation and resize closure.
  This proposal designs no feedback and endorses neither option. Obtain the
  explicit decision and applicable specification/UX approvals before
  user-visible help implementation. This does not block the isolated pure
  selector over already-classified candidates.
- **Medium — constitutional target verification:** support at 1280 x 720
  logical-pixel viewports and larger must be verified on native Windows and
  browser, with physical screen diagonal recorded separately against the
  17-inch minimum. This feature-specific verification has not been performed;
  passing viewport support would not prove help safe-fit.
- **Open UX/engineering verification:** focus order, Tab exits, repeat,
  scroll-boundary behavior, pointer handoff, platform reserved keys, and
  accessible semantics are recommendations requiring proof and, where
  necessary, UX/product resolution.

## Acceptance-to-test handoff

Tests below are proposed, not executed.

| Acceptance | Automated evidence to add | Manual target evidence |
| --- | --- | --- |
| AC-1 / SC-001 | Inventory-driven view tests: exact confirmed content, conditional help, no `?` for absent help, initially unchanged non-help. | Every help/no-help dialog including nested confirmation and settings. |
| AC-2, AC-3 / SC-003 | Selector tests use already-classified candidates and assert right, left, below, or none. Separate future fit/layout tests require agreed criteria and cover visible-error clipping, pinned actions, unknown geometry, resize and no transient unsafe draw. | Native and browser: constitutional viewport support at 1280 x 720 logical pixels and larger; record physical diagonal independently. Separately verify measured help placements, stacked, unsafe/too-small cases and resize only after safe-fit criteria are agreed. Viewport support does not establish that help fits. |
| AC-4–AC-5 | Widget/event and routing tests for pointer, Enter, Space, repeat/release, exceptions, Close, Escape, opening gesture, outside click exactly once, parent actions and background isolation; ensure help starts closed per instance. | Keyboard, pointer, touch, scroll boundaries and browser shortcuts as enumerated in UX proposal. |
| AC-3, AC-6 | State/renderer tests for validation visibility before/after request, blur/dependent revalidation, invalid Save, draft preservation, child transitions and stale completion/teardown. Test `collect_blurs` with child-local event type and mapped Tasks. | Visible errors and actions stay in view; draft retained; focus restoration or parent focus takes precedence; screen-reader access recorded separately. |
| All / regression | Existing `stdwidget_dialog.rs` layout/focus/blur tests, `stdwidget_attribute_editor.rs` modal/staging tests, and `src/app/tests.rs` modal, mapped-task and stale-import tests; add direct root-dispatch and stale-instance tests. | Native and browser screen readers: names, discovery, reading order, scrolling, focus, error access and limitations; no accessibility pass from keyboard tests alone. |

Once implementation is authorized, suggested checks are `cargo fmt --check`,
`cargo check`, targeted dialog/editor/routing tests, `cargo test`, and
`cargo check --target wasm32-unknown-unknown` when the target is installed,
plus documented native/browser/manual accessibility sessions. None was run
for this document-only proposal. The constitutional viewport requirement has
not been feature-verified on either target; no physical-screen or viewport
measurements, help-fit results, or accessibility pass are claimed here.

## Decision and alternatives

Recommend the smallest **reusable per-dialog controller with a viewport-level
modal surface**, conditional on proving measurement, event and accessibility
feasibility and receiving the remaining approvals. Preserve current domain
and validation ownership. The pure candidate-order selector is independently
specified and does not expand this architecture into fit classification.
No new meaningful architecture decision is currently required: the amended
constitutional requirements introduce target-verification obligations, but
no incompatibility has been established. If verification demonstrates an
actual incompatibility with an approved outcome, return that concrete issue
for an architecture/product/UX decision rather than changing behavior here.
Reject a global help bus or mutating siblings, a panel inside the fixed-width
nested stack, and a floating overlay that may cover errors. A
subscription-only listener cannot guarantee pre-dispatch event suppression.
A separate native window complicates modal isolation, placement and browser
parity; a fully custom widget has more complexity but may be justified if
ordinary composition cannot meet geometry and delivery requirements. None of
these alternatives decides unavailable-help feedback.
