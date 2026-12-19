# Implementation plan — external dialog help

**Status:** Implementation in progress. T-02 has a tested, unwired measured
layout/draw slice; viewport composition and event/Task routing remain pending.
The approved architecture and UX are retained. The historical detailed fit
oracle is not an input, and optional unavailable-help feedback is omitted by
engineering default.

**T-02 layout resolution (2026-12-19):** The old blocker is resolved as an
implementation design, not as verified code. The viewport `responsive`
closure is not the measuring surface. Lift the active settings child out of
the definitions editor's fixed-width nested `Stack` and use a small
viewport-level `advanced::Widget` composite. Its `Widget::layout` lays out
the actual parent/child/help Elements with the current `layout::Limits`,
selects right → left → below from resulting `layout::Node` sizes, positions
the nodes, and returns them in a shared viewport-local coordinate space.
Keep the settings panel at its measured size; reject candidates that would
shrink it, overlap it, clip it, hide its visible validation/actions, or leave
the help Close/body unusable. A no-fit result returns no visible help node.
Exact Iced APIs, child coordinate spaces, stacking order, root resize route
and focus/Task boundary are documented in
[architecture.md](./architecture.md#engineering-resolution-of-the-t-02-layout-blocker-2026-12-19).
The separate layout slice now measures and positions real panel Elements,
checks the reading and Close regions, and has actual-node tests for right,
below and no-fit cases. It is not wired to the application; event routing,
resize behavior and target verification remain to be implemented and proved.

## Outcome and boundaries

Implement the approved move of instructional copy for Attributes, Yes/No,
Choice, Integer, Number and Date settings. Preserve copy, Date custom-format
conditions, modal/draft/validation/focus behavior, and exclusions. Start with
a production-connected Yes/No vertical slice; do not spend the first step on
another selector, a detached controller, or a copy-only refactor.

The first slice is complete only when an actual Yes/No `?` request reaches
the active child through the application route, its existing copy is
displayed in a separate viewport-level panel, Close returns to that dialog,
and the draft/validation/modal behavior is unchanged. The placement decision
uses the current available layout and the approved right → left → stacked
below order. If no usable separate panel fits while keeping visible
validation and parent actions available, help stays closed; resize into an
unsafe layout closes it. Do not infer fit from the 1280 × 720 platform
baseline, physical screen diagonal, or the pre-existing pure selector.

## Component tree and state ownership

```text
App
  window/event routing and active-window filtering
  WorkspaceState
    active definitions draft
      stdwidget_attribute_editor::State
        active settings child
          stdwidget_boolean_settings::State (pilot)
            help phase/focus state; immutable existing copy
    viewport-level modal composition
      existing definitions modal and modal barrier
      active child's external help panel (sibling layer, not nested in fixed-width panel)
```

| State | Owner and initial state | Mutations and reset |
| --- | --- | --- |
| Project definitions and staged draft | Existing `WorkspaceState`/definitions editor | Existing Save commits; Cancel discards. Help never commits or resets either. |
| Help phase | Active settings child; `Closed` on every child open | Request → `Checking` request intent; the measured viewport layout draws help only for a safe current candidate. Close, invalid Save, parent/child transition and any resize → `Closed`. Preserve all dialog draft/error state. |
| Placement and geometry | Measured viewport composite; no stored snapshot | Derived synchronously from current `layout::Limits` and actual child `Node`s on every pass; no-fit returns no visible help node. No async generation or completion. |
| Help focus and scroll | Help widget while mounted; stable widget IDs | Focus and scroll only while the measured help panel is present; Close restores `?` if still active; parent actions and child modal transitions take focus precedence. No help state survives child recreation. |

Use the nearest existing owner; do not add a global help event bus or let
siblings mutate one another. Keep the existing immutable Yes/No copy source
and make the help body consume it after removing the same text from the inline
view.

## Typed event and Task route

For the Yes/No pilot, use the actual local help-control event and existing
component route:

```text
? button / Close / help keyboard or pointer event
  -> boolean_settings::Event::Help(...)
  -> .map(stdwidget_attribute_editor::Event::BooleanSettings)
  -> .map(view::Event::Definition)
  -> view::route_event
  -> app::Message::Workspace(workspace::Message::Definition(...))
  -> App::update
  -> WorkspaceState::update (modal guard admits active help events only)
  -> WorkspaceState::update_definitions
  -> definitions_editor::State::update
  -> active boolean_settings::State::update
  -> state transition / semantic outcome / local Task
```

The widget mappings exist in the view tree; routing is explicit, not bubbling.
The current source route is `stdwidget_attribute_editor.rs::panel` →
`src/view.rs::shell` and `route_event` → `src/app.rs::App::update` →
`src/app/workspace.rs::WorkspaceState::update` →
`src/app/workspace/definitions_editor.rs::update_definitions`.

The help panel is composed as a sibling layer beside the modal at the
viewport-sized shell in `src/view.rs::shell`, not inside the fixed-width
nested stack. Its local events use the same Boolean → definitions → view →
workspace mappings. `WorkspaceState::update` continues blocking background
table/menu/value-editor input while allowing only the active help event and
the scoped viewport-change message needed to close it on resize.

Resize ingress is explicit as well:

```text
iced::Event::Window(window::Event::Resized(size))
  -> app::Message::Event(event, window_id) [forward_event subscription]
  -> App::update -> App::handle_event
  -> workspace::Message::HelpViewportChanged(window_id, size)
  -> .map(app::Message::Workspace)
  -> WorkspaceState::update (active-help-only modal exception)
  -> active definitions/child help owner invalidates or closes
```

The current app handles resize only under the Windows cfg and its workspace
modal guard rejects window messages; both are scoped changes for this path.
Keep the existing Windows `window::is_maximized` task alive by chaining or
batching it with the routed help resize message, rather than replacing it.

### Effects

- Prefer a synchronous current-layout fit decision if the view/composite can
  establish it without mutation or an unsafe intermediate frame. Do not add a
  fake preclassified-result event just to exercise a reducer.
- Focus is an Iced `Task`, not a side effect in `view`. For help-region or
  Close restoration focus, collect blur using the Boolean child event type,
  then map every message boundary:

  ```text
  Task<boolean_settings::Event>
    -> .map(definitions_editor::Event::BooleanSettings)
    -> .map(workspace::Message::Definition)
    -> .map(app::Message::Workspace)
  ```

  Match the existing `MoveBooleanFocus` path in
  `src/app/workspace/definitions_editor.rs`; do not drop the task. Parent
  Save/Cancel, invalid-Save validation focus, and child-dialog focus take
  precedence over help restoration.
- Geometry is measured synchronously in the composite's `Widget::layout`;
  do not query `window::size` or add completion messages, generations or
  stale-result plumbing. If a later implementation adds a genuinely delayed
  effect, map it through the same typed boundaries and add a real active-child
  stale-result guard then.
- Route window resize events on both native and browser targets to the active
  help owner. The current root handles resize only in the Windows branch and
  the workspace modal guard rejects window messages; update both explicitly.
  Close requested/open help on any resize (a conservative policy), and keep
  the measured layout gate so no unsafe panel is drawn before that update.
  Preserve the existing Windows maximization Task.

## Placement and interaction implementation

1. Use a viewport-level measured composite, not `responsive(Size)`, to lay
   out the active child and help siblings. The current child settings panel
   has fixed width and content-sized, scrollable content; retain its actual
   measured bounds. Layout the help body as independently scrollable with a
   reachable Close. Select right, then left, then a separate below stack
   from actual resulting nodes. A panel must not cover or shrink the child,
   visible validation, or reachable child actions.
2. Use the smallest fit approach that can prove the chosen candidate and
   current visibility. It may use current panel/layout dimensions and a
   reasonable help width/scroll-area default. Do not hard-code a viewport
   threshold, use the 1280 × 720 baseline as proof, or revive the historical
   fragment-level oracle. Incomplete geometry means do not show help.
3. Keep the existing modal barrier effective. Help-panel input stays within
   the active modal. Outside click closes help; a click on an active parent
   control may perform that control's action once, but no event reaches the
   background. The opening gesture must not immediately dismiss the panel.
4. Preserve the agreed interaction: pointer and keyboard request, named
   scrollable reading region, reachable Close, Escape/outside/non-navigation
   key dismissal, scrolling/navigation exceptions, and focus restoration.
   Invalid Save closes help and retains the draft/errors. Verify that key and
   pointer handling does not duplicate parent actions or leak text/shortcuts.
5. On any resize, close help; before the close update is processed, current
   `Widget::layout` still suppresses an unsafe candidate. Never hide
   validation or alter the draft to make it fit. Do not show status feedback
   for unavailable help.

## Incremental delivery

1. **TDD pilot (T-01/T-02):** first make the existing app-level red test
   green at its genuine boundary: the real Boolean Help Request/Close route
   changes only the active child's phase (`Closed` → `Checking` → `Closed`),
   retains its invalid draft/errors, and leaves that child active. `Checking`
   means “requested; the viewport layout decides whether it is rendered,”
   not an async measurement or proof of visibility. Then implement the
   production `?`/Close controls and measured viewport composite using the
   existing Yes/No copy. Add an actual `Tree`/`layout::Limits` regression for
   the real composed Elements: right/left/below node placement, no-fit
   suppression, unchanged child-panel bounds and reachable help Close. Do
   not use synthetic candidate booleans or claim the T-01 app test proves
   visual fit. No async generation is needed for synchronous layout; do not
   add one unless a real delayed effect is introduced.
2. **Pilot resize and interaction (T-03/T-04):** verify unsafe/no-fit and
   resize closure using actual layout behavior; verify errors/actions remain
   available, modal isolation, focus/blur Task mapping and single-delivery
   pointer/key behavior. Add asynchronous generation guards only if the
   selected real geometry path is asynchronous.
3. **Copy migration (T-05):** migrate Attributes and Choice, Integer, Number,
   Date using their current content owners. Preserve exact copy, conditional
   Date `Custom` content, validation, focus, staged save/cancel and child
   routing. Keep all excluded content unchanged.
4. **Regression and target verification (T-06):** add inventory coverage,
   run native/browser checks and documented manual/accessibility scenarios.
   Record actual target and logical viewport; record physical diagonal
   separately. Do not claim help fit based on the constitutional minimum.

## Acceptance and manual verification map

| Acceptance | Automated evidence | Manual evidence |
| --- | --- | --- |
| AC-1 / FR-001, FR-002, FR-006 | Per-dialog view/content tests: icon only on six approved dialogs, exact copy, hidden inline copy, Date custom content conditional, validation and excluded content retained. | Visit all six help dialogs plus confirmation, About, value editors, Text/Currency, and native picker boundary. |
| AC-2 / AC-4 / AC-5 | App-level request→open→close test through typed path; help initially closed for each newly opened child; draft unchanged. Assert emitted focus Task messages are mapped/handled by the expected owner where test surface permits. | Pointer and keyboard request, named region, scroll, Close/Escape, focus return, outside click, opening gesture, and no background input. |
| AC-3 / AC-6 / SC-003 | Actual layout test for right→left→below, no-fit has no help node, unchanged panel bounds preserve visible validation, and resize closes requested/open help without draft/error mutation. | Right/left/below and small/unsafe viewport; resize while open; confirm visible validation and parent controls remain accessible. Record actual viewport, not inferred threshold. |
| Save/cancel and nested behavior | Invalid Save closes help but preserves the invalid draft/errors and existing validation focus; valid child Save stages in definitions draft; Cancel discards child edits exactly as before. | Exercise invalid/valid Save, child Cancel, parent Cancel, and reopening same child type. |
| SC-004 / platform and accessibility | `cargo check` plus wasm target check where installed; automated route/layout tests do not establish assistive-tech behavior. | Native Windows and browser at supported logical viewport sizes; separate physical-diagonal evidence. Keyboard-only and screen-reader checks on both targets, with limitations recorded. |

## Decision

Smallest useful first step is the production-connected Yes/No help vertical
slice above. The previously completed selector and copy-source test remain
useful preparatory work, not the feature itself. Rejected: isolated reducer
scaffolding with no widget ingress, further copy-only extraction, global event
bus, external panel nested inside the fixed-width child stack, overlays that
cover validation, and relying on a viewport baseline as fit evidence.

The approved behavior and inventory are sufficient to proceed. No additional
product decision is requested. Escalate only a concrete implementation
incompatibility with an approved outcome; do not return for speculative
threshold or unavailable-feedback choices.
