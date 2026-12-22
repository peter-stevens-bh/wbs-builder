# External dialog help — Stage 3 architecture proposal

**Status: Approved by the user on 2026-12-19; reconciled for implementation planning on 2026-12-19.**
Inputs: [specification](./spec.md), [UX proposal](./ux-proposal.md), and
[abstract](./abstract.md). Optional unavailable-help feedback is omitted as an
engineering default, not a separately approved status behavior. The former
detailed safe-fit oracle remains historical, unapproved and is not a gate.
Constitution v3.2.0,
amended in commit `09a3b0e`, requires a minimum physical screen diagonal of
17 inches and application support at 1280 x 720 logical-pixel viewports and
larger on both native Windows and browser. These are separate requirements:
neither establishes that help fits at 1280 x 720 or defines help-fit
thresholds. Feature-specific verification on both targets has not been
performed. Geometry, event and accessibility feasibility remain engineering
verification items, not requests for further product decisions.

### Engineering resolution of the T-02 layout blocker (2026-12-19)

Use a narrowly scoped **viewport-level measured modal composite**, and lift
the active settings dialog out of the definitions editor's fixed-width nested
`Stack`. This is the recommended implementation, not implemented or tested
code. It replaces the earlier suggestion to discover the child panel by
traversing a nested fixed-width layout.

The local dependency sources confirm the required layout primitives:

- `iced_widget-0.14.2/src/responsive.rs::Responsive::layout` calls its view
  closure with `limits.max()` and then lays out the returned element. That
  `Size` is an available constraint, not the resulting child bounds.
- `iced_widget-0.14.2/src/stack.rs`, `Widget for Stack::layout`, lays out its
  base, resolves the stack size, and then lays each other layer out against
  the same stack-size limits. `Responsive` is not given these resulting
  sibling `Node`s. `Stack::update` dispatches in reverse visual order and
  stops when a child captures the event; `Stack::draw` renders in child order.
- `iced_core-0.14.0/src/widget.rs::Widget::layout` has the exact signature
  `fn layout(&mut self, tree: &mut Tree, renderer: &Renderer,
  limits: &layout::Limits) -> layout::Node`. `iced_core-0.14.0/src/layout.rs`
  exposes `Layout::bounds()` and `Layout::children()` in absolute widget
  coordinates. `iced_core-0.14.0/src/layout/node.rs::Node::move_to` takes an
  `Into<Point>` and returns a positioned node; `Node::with_children` builds
  the composite node. `layout::Limits::max()` provides that widget's
  available maximum. These APIs permit a parent widget to lay out its real
  child elements, inspect the resulting `Node::size()` values, and position
  their child nodes in one returned layout tree. They do not permit the
  existing `responsive` closure to inspect a subsequently created child
  `Layout`.
- `iced_core-0.14.0/src/shell.rs::Shell` exposes `publish` and
  `capture_event`; `Widget::update` receives the actual `Layout`, cursor,
  renderer, shell and viewport. This is sufficient for a custom parent to
  route child events and capture at its own boundary. It is not a license to
  claim automatic bubbling or one-shot pointer handoff.
- The repository already implements `advanced::Widget` for wrappers in
  `src/ui/components/stdwidget_dialog.rs` (`ObserveBlur` and
  `FocusableAction`) and drives layout tests by constructing a `Tree`, calling
  `layout`, and inspecting the returned `Node`/`Layout`; see
  `observed_input_reports_pointer_blur_immediately` and
  `observed_input_reports_programmatic_blur_once_after_focus_operation`.
  `src/ui/components/stdwidget_attribute_editor.rs` also has direct modal
  layout coverage such as `date_dialog_is_modal_and_parent_save_stages_creation`.
  The measured composite should use the same testable pattern, not an
  injected list of “safe” flags.

Composition contract:

1. Change the definitions view seam to expose the definitions parent panel
   and active settings child as separate `Element`s. The child element keeps
   its existing local message type and is mapped with the existing
   `Event::BooleanSettings` (and equivalent mappings for later child types).
   Do not include an active settings child inside the parent panel's
   `Style::DIALOG_DEFINITIONS_WIDTH` stack.
2. At `src/view.rs::shell`, compose the definitions parent, active child,
   optional help panel and barriers in one viewport-level widget inside the
   existing `modal_overlay`'s padded content area. The existing outer opaque
   overlay remains full-window and blocks the application background; the
   composite receives its actual available `Limits` (conservatively inset by
   `Style::DIALOG_PADDING`). Its `layout` measures the actual parent and
   child panel nodes and the help panel node under candidate-available
   limits. It then positions the nodes and returns their bounds in the same
   root-local coordinate space. The runtime `Layout` offsets these to
   absolute coordinates. The fit decision comes from those resulting node
   sizes and their actual assigned rectangles, not from `responsive(Size)`,
   dialog constants alone, or a remembered viewport.
3. Keep the existing child panel at its measured dimensions. For right then
   left, place the help rectangle in the free viewport region beside the
   child panel; for below, center the unchanged child panel above a separate
   help rectangle. A candidate is rejected unless both complete panel
   rectangles are inside the actual available bounds and do not intersect.
   Use `Style::DIALOG_SECTION_SPACING` (16 logical pixels) between panels and an
   initial preferred `Style::DIALOG_HELP_WIDTH` of 320 logical pixels; cap help
   height at `Style::DIALOG_SETTINGS_HEIGHT` (520) and at the candidate's actual
   available height. These are modest component sizing defaults, not viewport
   thresholds or fit evidence. Measure the resulting candidate help node
   under those constraints; verify from its returned child `Layout`s that
   the reading viewport is non-zero and the Close action bounds remain inside
   the panel and viewport. If no candidate can lay out a non-zero, in-bounds
   usable help node, return a zero-sized help node and render no help. Do not
   shrink the active settings panel to manufacture a fit. Because the
   complete settings panel remains the same size and disjoint, this preserves
   the same visible portion of its scrollable validation and keeps its action
   row reachable; it does not promise to reveal errors that were already
   outside the existing scroll viewport.
4. The parent settings panel, active child and help are peers in the
   viewport-local composite. Keep render order:
   application base → definitions modal barrier → definitions parent →
   nested-child barrier → active child → help panel.
   When there is no settings child, retain the existing definitions and
   removal-confirmation behavior. The nested-child barrier remains full
   viewport and opaque to input, so it blocks the parent and background;
   the adjacent help panel is above it and interactive. A help click cannot
   hit the active child because their rectangles are disjoint. A click on the
   child while help is open must close help and dispatch to the child exactly
   once; a click outside the child remains consumed by its modal barrier.
   Implement this routing in the composite, not with a full-viewport
   `mouse_area` that captures the click before the child.
5. The composite is generic over the app's normal `Theme` and `Renderer`.
   `iced_core::Widget` requires `Renderer: iced_core::Renderer`; the existing
   text/layout wrappers in `stdwidget_dialog.rs` use
   `iced::advanced::text::Renderer` where text operations need it. Keep the
   composite renderer-generic and use only core layout/draw delegation so
   the same implementation compiles with this repository's native
   `wgpu` and browser `webgl` renderer configurations. Do not add a
   backend-specific renderer or native-only layout branch.

   `layout::Node::bounds()` is local to the node (the installed
   `Node::with_children` constructor initializes its origin at `(0, 0)`);
   `Layout::bounds()` and `Layout::children()` apply the parent offsets and give
   the absolute coordinate space used by event cursors and clipping. The
   composite must position returned nodes relative to its own origin, then use
   the resulting `Layout` bounds for hit testing. It must keep its `Tree`
   children aligned with its Elements and delegate `diff`, `operate`, `update`,
   `draw`, `mouse_interaction`, and `overlay` to the children that are visible
   for the chosen placement. For draw, preserve the order above. For update,
   visit the topmost help first when the cursor is in its bounds; otherwise
   close help as required and dispatch an active-child click once, or let the
   full-screen child barrier capture it. Stop lower-layer dispatch when
   `Shell::is_event_captured()` is true. Do not put an event-capturing
   full-viewport `mouse_area` above the child. `overlay` delegation matters for
   future settings children that contain popup widgets; it must not be silently
   dropped by this custom composite.

Typed route and resize contract:

```text
Boolean ? / Close
  -> boolean_settings::Event::Help
  -> .map(stdwidget_attribute_editor::Event::BooleanSettings)
  -> .map(view::Event::Definition)
  -> view::route_event
  -> app::Message::Workspace(workspace::Message::Definition(...))
  -> App::update -> WorkspaceState::update -> update_definitions
  -> definitions::State::update -> active Boolean State::update
  -> HelpPhase change; no draft/validation mutation

Window::Resized(size)
  -> existing forward_event / app::Message::Event(event, window_id)
  -> App::handle_event
  -> workspace::Message::HelpViewportChanged(window_id, size)
  -> active definitions/child only, admitted by the modal guard
  -> HelpPhase::Closed before the next view
```

The composite also re-evaluates placement in every `layout` pass using current
`Limits`, so no old geometry can draw an overlapping panel during resize,
including before the root resize message is handled. The simplest
conservative resize policy is to close a requested/open help panel on any
viewport resize; this is stricter than closing only on an unsafe resize, but
does not add an unsafe frame or require a numerical threshold. Route resize
on native and browser targets. Preserve the existing Windows
`window::is_maximized(id)` task by batching/chaining its mapped task with the
scoped workspace resize message. Do not add a geometry `Task`, async
completion, stale-result counter, or subscription for help placement: layout
and placement are synchronous in the composite. The request phase remains
`Checking` as the existing app test's “request accepted, layout decides
visibility” state; it is not an asynchronous operation or a claim that the
panel is visible. `Close`, child transitions, and resize reset it to `Closed`.

Focus remains an update effect. The child update can request focus on the
named help target only after the composite selected a non-zero help node. The
composite records only this current layout selection in its widget `Tree`;
its `operate` method must skip the help subtree when there is no placement,
so `widget::operation::focus(help_id)` cannot focus invisible content.
Close restoration targets the `?` control only while that same child remains
active. For any child-local focus/blur work, preserve the current route:

```text
Task<boolean_settings::Event>
  -> .map(definitions_editor::Event::BooleanSettings)
  -> .map(workspace::Message::Definition)
  -> .map(app::Message::Workspace)
```

Use the existing `WorkspaceState::update_definitions` delegation in
`src/app/workspace/definitions_editor.rs`, and collect blur with the exact
Boolean event type stored by `observe_blur`. The test must execute or inspect
the mapped Task at its intended owner, not merely count mapping calls. The
widget operation runs against the layout tree, so verify that the newly
selected help subtree is available before its focus Task and that a no-fit
layout leaves the existing focus unchanged. Do not focus it from `view` or
from `layout`.

The real layout mechanics resolve the old **viewport-only fit** blocker; they
do not themselves verify native/browser resize delivery, nested barrier
pointer behavior, key capture, focus timing, or screen-reader semantics. T-02
must prove the measured component layout before it is called implemented.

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
  and styles. The Yes/No panel uses `Style::DIALOG_SETTINGS_WIDTH` (440 logical
  pixels) and a maximum height of `Style::DIALOG_SETTINGS_HEIGHT` (520); the
  definitions stack is `Style::DIALOG_DEFINITIONS_WIDTH` (560). These declared
  dimensions are constraints, not evidence of final layout or fit. The outer
  `modal_overlay` uses `Style::DIALOG_PADDING` (24) around its content, which is the
  actual limits region available to the measured composite. `observe_blur`,
  `collect_blurs`, `focus_first`, `move_focus`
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
  no unsafe panel; close on resize; long help scrollable with focus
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

Use the smallest **per-child help phase plus viewport-level measured modal
composition**, used only for the six approved dialog types. Help belongs to
its active dialog state, not a global singleton or the project model. Child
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
| Help phase and placement | Active settings child; `Closed` initially, `Checking` after Request | `Checking` is a synchronous request intent, not an async measurement. The measured viewport widget decides on every current layout whether to place the panel. Close, key/outside dismissal, invalid Save, child transition and any viewport resize set `Closed`. Help does not mutate draft or validation. |
| Geometry and visible panel | Measured viewport composite; no geometry snapshot in application state | Re-measure actual child Nodes and candidate help Node in each `Widget::layout`. A no-fit candidate has no visible help node. Since the complete settings panel is not resized or overlapped, its existing scroll viewport and visible validation remain unchanged. |
| Gesture/focus bookkeeping | Active help widget/state, empty initially | Track opening/dismissing key or pointer state only where event tests require it; clear on release, focus loss or dialog teardown. Help focus target/scroll position are widget state where possible; stable IDs are unique within the one active modal. |
| Window identity / viewport change | App routes `(window::Id, Size)` resize to active owner, including during the definitions modal | Window ID filters the event; it is not a geometry source or an async result identity. Resize closes requested help; the composite independently measures the new layout before drawing. |

No separate asynchronous content loading or geometry Task is proposed. Help
state is already owned by the active child State and is reset when that child
is replaced. Do not add a monotonic dialog/request counter unless a later
implementation introduces an actual delayed effect that could target a
replacement child.

## Messages and outcomes

Names below describe a proposed contract, not existing Rust APIs.

| Component | Local events | Semantic result / parent action |
| --- | --- | --- |
| Help state / measured composite | `Request`, `Close(reason)`, current `Layout` | `Checking`/`Closed`; actual placement is the returned layout, not a preclassified message or stored stale placement. Return a focus `Task` only after a visible target is confirmed. No Save/Cancel outcome and no unavailable-help feedback. |
| Each dialog | `Help(help::Event)` plus existing edit, blur, Save, Cancel | Update its own help phase; map focus tasks back. Close help before existing parent action, with invalid-Save and parent/child focus taking precedence. Existing staged Save/Cancel outcomes are unchanged. |
| Definitions editor | Existing `Event::DateSettings`, `IntegerSettings`, etc.; add local help delegation where applicable | Delegate to the active child State and route its outcomes/tasks explicitly. Preserve its special handling of delayed `NameBlur`. |
| Workspace / App | Existing `workspace::Message::Definition`, `ValueEditor` and proposed scoped viewport-change message | Route only to the active definitions modal while allowing its resize close; other modal/background guards remain. The App remains responsible for filtering the window ID. |

The composite's own `layout::Node`s are the fit evidence. If any panel or
candidate bounds are incomplete, zero-sized, clipped, outside the available
viewport, or overlapping, no help node is drawn. The active child panel is
laid out without changed constraints, so a help request does not alter its
scroll offset, errors or available actions.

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

The Yes/No pilot's `?` follows the same chain (later approved child dialogs
use their existing typed parent variants):

```text
? -> boolean_settings::Event::Help(Request)
  -> .map(definitions::Event::BooleanSettings)
  -> .map(view::Event::Definition) -> view::route_event
  -> app::Message::Workspace(workspace::Message::Definition(...))
  -> App::update -> WorkspaceState::update -> update_definitions
  -> definitions::State::update -> active Boolean State::update
  -> HelpPhase transition; layout composite measures independently
```

Any child-local focus `Task<boolean_settings::Event>` must map through
`definitions::Event::BooleanSettings`, `workspace::Message::Definition`, then
`app::Message::Workspace`; its focus operation is not a geometry completion.
If effects remain orchestrated by `update_definitions` rather than returned
by child `update`, preserve the same types and all mappings. Current
`MoveDateFocus` already maps date -> definitions -> workspace, then App maps
workspace -> app (`src/app/workspace/definitions_editor.rs`, `src/app.rs`).
Blur collection must use the exact local message type stored by
`observe_blur`, then map at the enclosing boundary, as existing child focus
tasks do.

Resize currently reaches `App::handle_event` through
`events::forward_event`; only the Windows branch responds by querying
maximization. Route the event's `(window id, size)` to the active definitions
help owner on both native and browser targets. The modal guard must admit this
single scoped viewport message while still blocking background table, menu,
and other modal messages. On any resize, the owner closes requested help;
the composite also selects from the new actual layout before drawing, so a
stale placement is never rendered. Preserve the existing Windows
maximization `Task` by batching/chaining it with the workspace resize task.
Do not install duplicate captured-key listeners: existing
`forward_editor_escape` and `forward_definitions_key` can otherwise duplicate
help handling. Route keys to help before parent shortcuts while it is active.

**Cancellation and stale effects:** layout selection is synchronous and
produces no completion message, so there is no request counter or stale
geometry result to guard. A child replacement drops its help phase as part of
the child State already owned by `stdwidget_attribute_editor::State`. Close,
child transition and resize set the phase to `Closed`; the next layout cannot
draw help. Do not schedule focus/scroll Tasks before the panel is actually
present. If implementation later adds a genuinely asynchronous effect, add
active-child/request identity checks and stale success/failure tests then.
The existing import request counter in `src/app/workspace/import.rs` is not
needed for synchronous layout.

## Lifecycle ingress review

The previously permitted independent lifecycle/state test was conditional on
using an actual production ingress and owner. Inspection does not find that
seam today:

- `src/ui/components/stdwidget_boolean_settings.rs::Event` currently has
  `Help`, `Default`, `Blur`, `MoveFocus`, `Save`, and `Cancel`; its current
  `State::update` deliberately leaves Help unchanged. This is the existing
  red production-route seam; the other settings components likewise have no
  help ingress or help state.
- The nested production route does exist for ordinary dialog events:
  Boolean widget event -> `stdwidget_attribute_editor::Event::BooleanSettings`
  -> `view::Event::Definition` -> `workspace::Message::Definition` ->
  `WorkspaceState::update_definitions` -> the active Boolean settings
  `State::update`. No production widget emits a help event on that route yet.
  The first implementation slice adds the real `?` widget ingress there; the
  absence of that feature event is an implementation task, not an approval
  gate.
- The definitions owner creates a fresh `stdwidget_attribute_editor::State`
  in `WorkspaceState::open_definitions_draft`; `Event::OpenTypeSettings`
  creates a fresh child settings `State`, and child Save/Cancel clears that
  child option. This is sufficient ownership for the synchronous layout
  decision; no delayed measurement is routed by event type.
- `src/app/workspace/import.rs::ImportState` demonstrates a request counter
  for genuinely asynchronous import work; it is unrelated to synchronous
  help placement. `App::handle_event` currently acts on resize only in the
  Windows branch, and `WorkspaceState::permits_window_message` rejects
  window messages while a modal is open. Those are concrete resize-routing
  changes for T-03.

Do not add a disconnected controller/test or an instance counter for work
that does not exist. The first implementation slice must introduce the real
`?` widget event on the Boolean child, carry it through the existing typed
route, and render the requested help outside the child dialog. The workspace
modal guard admits active help and resize messages only; there are no
geometry completion messages. Add identities/generations only if a real
delayed effect is introduced later. The already-green selector remains only
a policy over preclassified candidates and is not the measured composite.

The specific production-connected Yes/No vertical slice and observable
acceptance checks are in [plan.md](./plan.md) and [tasks.md](./tasks.md).
The already-approved no-show behavior does not require unavailable-help
feedback or a numeric fit threshold. Use an actual current layout decision;
do not treat injected candidate flags or a viewport baseline as proof that
help fits.

## Fit, viewport and layout proposal

The measured composition is defined in the addendum above. Its fit proof is
deliberately simple: keep the complete active settings panel at the size its
real child layout produced, and accept a candidate only if the actual help
node and unchanged settings node occupy disjoint rectangles fully inside the
current root widget bounds. For below, reposition the unchanged settings node
above the help node; do not constrain it to a shorter height. The whole
settings rectangle includes the scrollable validation region and external
action row, so help cannot cover any of its visible content. The panel's
existing scroll clipping remains unchanged; do not compare text fragments or
revive the historical fit oracle. The help candidate is not usable unless its
actual node retains the Close row and a scrollable reading region.

The existing pure selector remains separate: it chooses from already
classified safe candidates, but the measured composite supplies candidate
geometry and rejects invalid candidates before selection. Neither
constitutional viewport support at 1280 × 720 nor a 17-inch physical diagonal
is a fit threshold. `window::size` is not used as a substitute for the shell's
actual layout limits.

Concrete Iced 0.14 source paths and signatures are documented in the
[engineering resolution](#engineering-resolution-of-the-t-02-layout-blocker-2026-12-19).
They establish implementable layout mechanics, not verified compilation,
target resize behavior, pointer/focus correctness, or accessibility.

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
  and a click on an active child control should reach that control **once**.
  Clicking `?` closes rather than reopening. Background clicks remain blocked
  by the existing modal barrier; drag and scrolling are not clicks. Parent
  focus and blur validation win on parent action, and invalid Save uses the
  parent's error/focus path rather than restoring `?`. Close/Escape/unsafe
  resize can request restoration to `?` only if still present, active and
  enabled; parent close, child modal and explicit parent focus take precedence.
  Any viewport resize closes help under the conservative T-02 policy.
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
- Existing/proposed `src/ui/components/stdwidget_dialog_help.rs`: retain the
  pure selector over already-classified candidates; implement the measured
  viewport widget here only if its ownership is appropriate. Keep its API
  generic over child `Message`; do not import workspace/parent message enums.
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

The already-completed isolated selector and Yes/No copy-source work are
preparatory evidence only. They are not the first implementation slice and do
not implement visible help. The actionable plan and task IDs are in
[plan.md](./plan.md) and [tasks.md](./tasks.md).

1. **Complete:** the independently specified pure placement selector chooses
   right, then left, then below, or none for preclassified candidates. It does
   not measure/classify fit or render UI.
2. Implement one production-connected Yes/No slice: actual `?` request and
   Close events, the measured viewport composition, external help using the
   existing copy, real right/left/below node placement, typed routing and
   focused request/close behavior. First make the existing app-level red test
   green for the genuine owner transition/draft-preservation boundary. Then
   add layout tests over the actual composed Elements and `layout::Limits`;
   prove placement, no-fit suppression, unchanged child-panel bounds and a
   reachable Close action. No injected safe flags or async stale-result test.
3. Use the same slice to prove dialog and help are separate, visible
   validation/actions remain unobscured, focus Tasks are mapped, background
   input stays blocked, and opening/outside gestures are delivered at most
   once. The required measured composite has been identified from the
   installed Iced API; implementation and tests must still prove it. Route
   resize on both targets and close help on resize before it can reappear.
4. Migrate one remaining dialog at a time, keeping source copy, existing
   conditions, save/cancel and focus behavior. Date custom-format help remains
   conditional. Extend the integration tests to each owner and mapping.
5. Verify the removal confirmation, About, value editors, inline Text/Currency
   settings and native file picker remain unchanged and have no help icon.
   Verify all six help dialogs, native, browser and accessibility.

## Risks and open decisions

- **High — measured composite correctness:** the required Iced 0.14 `Widget`
  and `Node` APIs exist, but no composite has yet been implemented. Verify
  child-tree order, panel sizes, candidate positioning, clipping and no
  unsafe frame with real layout tests; fail-safe suppression alone is not
  proof that an actually safe layout opens.
- **High — event capture and focus:** global listeners observe after widget
  dispatch; duplicate subscriptions, repeat/release, focus effects and browser
  Ctrl+Z handling may leak events or run a parent action twice. A custom
  composite and platform checks may be necessary.
- **Medium — resize/message timing:** active layout is synchronously
  recomputed, and root resize closes requested help. Verify that native and
  browser events reach the modal owner and that a current viewport layout
  never draws an unsafe candidate; no async geometry result is planned.
- **High — accessibility:** a focusable painted widget is not proof of a
  named, scrollable screen-reader region, accessible `?`, or announcements.
  Validate native and browser assistive technology; escalate unsupported
  approved behavior.
- **Medium — fit implementation and copy preservation:** exact panel
  dimensions and visual treatment use reasonable engineering defaults based
  on actual available layout, not the historical oracle or a fixed viewport
  threshold. The inventory classification is approved, but migration must
  preserve its exact copy, exclusions and conditional Date behavior.
- **Low — unavailable-help feedback:** optional feedback is omitted as an
  engineering default. This is not an approved status design and does not
  block the approved no-show outcome.
- **Medium — constitutional target verification:** support at 1280 x 720
  logical-pixel viewports and larger must be verified on native Windows and
  browser, with physical screen diagonal recorded separately against the
  17-inch minimum. This feature-specific verification has not been performed;
  passing viewport support would not prove help safe-fit.
- **Medium — interaction verification:** focus order, Tab exits, repeat,
  scroll-boundary behavior, pointer handoff, platform reserved keys, and
  accessible semantics require implementation and native/browser verification.
  Return to UX only if a concrete tested implementation cannot meet an
  approved behavior; do not seek speculative threshold/status decisions.

## Acceptance-to-test handoff

Tests below are proposed, not executed.

| Acceptance | Automated evidence to add | Manual target evidence |
| --- | --- | --- |
| AC-1 / SC-001 | Inventory-driven view tests: exact confirmed content, conditional help, no `?` for absent help, initially unchanged non-help. | Every help/no-help dialog including nested confirmation and settings. |
| AC-2, AC-3 / SC-003 | Existing selector test covers only candidate precedence. Production-connected `Tree`/`Limits` tests must exercise the actual composite, actual resulting bounds, no-fit suppression, unchanged active-panel bounds and resize closure; use observed geometry, not injected fit flags. | Native and browser: verify right/left/below and no-fit/resize outcomes on actual layouts. Separately verify constitutional 1280 x 720 logical viewport support and record physical diagonal; neither establishes help fit. |
| AC-4–AC-5 | Widget/event and routing tests for pointer, Enter, Space, repeat/release, exceptions, Close, Escape, opening gesture, outside click exactly once, parent actions and background isolation; ensure help starts closed for each newly opened child. | Keyboard, pointer, touch, scroll boundaries and browser shortcuts as enumerated in UX proposal. |
| AC-3, AC-6 | State/layout tests for validation visibility before/after request, blur/dependent revalidation, invalid Save, draft preservation, child transitions and resize. Test `collect_blurs` with child-local event type and mapped Tasks. | Visible errors and actions stay in view; draft retained; focus restoration or parent focus takes precedence; screen-reader access recorded separately. |
| All / regression | Existing `stdwidget_dialog.rs` layout/focus/blur tests, `stdwidget_attribute_editor.rs` modal/staging tests, and `src/app/tests.rs` modal and mapped-task tests; add direct root-dispatch and measured-layout tests. | Native and browser screen readers: names, discovery, reading order, scrolling, focus, error access and limitations; no accessibility pass from keyboard tests alone. |

Suggested checks are `cargo fmt --check`,
`cargo check`, targeted dialog/editor/routing tests, `cargo test`, and
`cargo check --target wasm32-unknown-unknown` when the target is installed,
plus documented native/browser/manual accessibility sessions. None was run
for this document-only proposal. The constitutional viewport requirement has
not been feature-verified on either target; no physical-screen or viewport
measurements, help-fit results, or accessibility pass are claimed here.

## Decision and alternatives

Recommend the smallest **per-child help phase plus one renderer-generic
measured viewport composite**, implemented first as a production-connected
Yes/No slice. Preserve current domain and validation ownership; do not add a
separate controller, instance counter, async measurement or result event.
The pure candidate-order selector remains a policy helper, not the fit
evaluator. Recompose the active nested settings child as a viewport sibling
rather than traversing through the fixed-width nested stack. Reject a
global help bus, parent/sibling mutation, a viewport-only fit threshold, and
a help layer that can cover validation. The measured composite design is
implementable from checked Iced 0.14 APIs but remains unimplemented; its
event delivery, focus timing, resize behavior and accessibility need tests.
