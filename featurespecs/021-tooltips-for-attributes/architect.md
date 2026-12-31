# D021 lightweight architecture plan

## Assumptions

- The approved D021 brief and completed specialist discussion remain the
  product contract. This revision applies the user's direction dated
  2026-12-30: optional help text supplied by a dialog is the sole source for
  both the base-dialog `?` affordance and F1 availability.
- The seven in-scope dialogs remain Attributes and Text, Integer, Number,
  Currency, Choice, and Date Settings. Yes/No Settings, attribute value
  dialogs, other dialogs, and user-authored help remain out of scope.
- Existing settings-dialog explanatory text moves into help. The Date
  Settings custom-pattern example remains derived from the current draft.
- Repository Iced is 0.14 with `advanced` enabled. Existing `Task`,
  `Element::map`, and `Widget` patterns apply.

## Existing Architecture and Feasibility

- `src/ui/components/stdwidget_dialog.rs` supplies the shared `panel`,
  `reading_panel`, save/cancel actions, focus/blur helpers, and modal layout.
  Its panel currently has no help API.
- `DialogStyleExt::dialog_help` in `src/ui/style.rs` currently appends text
  inline to a content column; `into_save_cancel_panel` calls the help-agnostic
  `stdwidget_dialog::panel`. Replace the in-body use for D021 with optional
  help data passed to the base dialog, not another support/capability flag.
- `stdwidget_dialog_help.rs` is empty and `stdwidget_dialog_help/measured.rs`
  is unmounted experimental code. Its measured side/below candidates and
  bounded scrolling conflict with D021's fixed placement and clipping.
  `components/help/` is a separate full help dialog, not a tooltip.
- `SettingsDialog` in
  `src/ui/components/stdwidget_attribute_editor/settings_dialog.rs` maps
  child views with `.map(...)`, delegates updates, maps focus `Task`s, and
  delegates keys to the component's handler or shared `DialogAction` logic. Emoticon has
  its own picker-aware key handler. All eight current configurable kinds use
  `ComponentAdapter<S>` via the fixed `SettingsComponent` contract and
  object-safe `SettingsAdapter`. `SettingsDialog` contains only `Closed` or
  one active adapter with its row index. The `AttributeType` construction and
  initial-focus-ID match in `mod.rs` remains the fixed compile-time factory,
  not runtime event dispatch or a help-support registry.
- `App::subscription` in `src/app.rs` forwards ignored events, captured
  Escape for editor cancellation, and selected captured definitions keys.
  `forward_definitions_key` uses
  `stdwidget_attribute_editor::forwards_captured_key`. In
  `src/app/workspace.rs`, an open Attributes modal routes keys through
  `State::key_event`; that routes first to the active `SettingsDialog`, so an
  unhandled key cannot fall through to the obscured Attributes editor.
- The shared panel can render a conditional trigger/popover and receive
  typed local callbacks while keeping each dialog's draft and key routing in
  its existing state. Its optional help value can be passed to both view
  composition and local key handling; no duplicated `supports_help` boolean
  or centralized list is needed.

## Component Tree

- `App` (`src/app.rs`)
  - `WorkspaceState` (`src/app/workspace.rs`)
    - Active Attributes modal: `definitions_draft`
      - Attributes editor, or one active nested settings dialog
        (`SettingsDialog`)
          - Settings component supplies optional help content to the shared
            `stdwidget_dialog` base panel.
- The Attributes editor uses the same base-dialog help contract.
- The base panel renders the icon and help presentation when given content.
  The owning dialog state owns whether that supplied help is currently open.
  The base panel does not identify settings types or decide which ones
  provide content.

## State Ownership

| State | Owner | Initial state | Mutations | Reset/cancel |
| --- | --- | --- | --- | --- |
| Optional help content | Each participating dialog state; Date content is derived from its current draft | `Some(content)` for the seven in-scope dialogs; `None` for all others | Settings component constructs/provides its content; Date's custom example changes with the pattern | Discarded with the owning dialog; no shared registry |
| Help visibility | Attributes editor or active settings state | Closed | Local icon toggle, F1 open, Escape/outside dismiss; F1 is idempotent | Reset when dialog closes or child is replaced; does not alter draft or validation |
| Attribute collection draft and staged settings | Attributes editor and active settings child, respectively | Existing cloned drafts | Existing editor/settings events only | Existing save/cancel contract; help alone never commits or discards draft |
| Focus | Existing active dialog controls and focus operations | Existing dialog-open behavior | Existing focus/navigation and blur `Task`s; the conditional help trigger joins the existing dialog focus order | Opening/dismissing help does not move focus; outside clicks keep normal target focus/blur behavior |

The help-content `Option` is the only capability decision: `Some` makes the
base panel show `?` and permits F1 open; `None` makes neither possible. Open
versus closed is ordinary transient visibility state, not a second capability
flag. No help-specific Task, subscription, async work, or stale-result
identity is needed.

## Messages and Outcomes

| Component | Event | Outcome | Parent action |
| --- | --- | --- | --- |
| Attributes editor | `HelpToggle`, `HelpOpen`, `HelpDismiss` | Local visibility change; no domain outcome | Redraw editor; no collection-draft mutation |
| Active Settings child | Equivalent local help events | Local visibility change; existing `DialogOutcome::None` | `SettingsDialog::update` delegates to active child; do not stage settings |
| Base dialog panel | Trigger, help-content interaction, outside press/release | Emits the owning dialog's typed local event; dismissal does not consume the outside target click | Forward press and release to the active dialog exactly once, never to the obscured parent |
| Settings child | Existing Save / Cancel | Existing `DialogOutcome::Save` / `Cancel` | Existing settings staging/close behavior; transient help state is discarded on close |
| Attributes editor | Existing Save / Cancel | Existing editor `Outcome::Save` / `Cancel` | Existing `WorkspaceState::update_definitions`; close modal and discard help state |

## Message and Task Flow

**Settings help trigger (Text example)**

```text
Base-panel `?` -> text_settings::Event::HelpToggle
  -> generic component adapter: map to opening-identified Event::Settings
  -> .map(ViewEvent::Definition) -> .map(route_event)
  -> Message::Workspace(Definition(...))
  -> App::update -> WorkspaceState::update_definitions
  -> DefinitionsEditor::update -> SettingsDialog::update
  -> text_settings::State::update -> DialogOutcome::None -> Task::none
```

The base panel receives the Text state's optional help content and local
callbacks; it owns presentation, not content selection. Existing typed
`.map(...)` boundaries and explicit update delegation remain in place.
Existing child focus `Task`s still map through `SettingsDialog::move_focus`
and the workspace; preserve child-typed blur collection.

**F1, including when a field captured the key**

```text
Keyboard F1
  -> forward_definitions_key for a captured key
     (or existing forward_event when ignored)
  -> App::handle_event -> App::handle_key
  -> WorkspaceState::handle_key (Attributes-modal guard)
  -> definitions_draft.key_event
  -> active SettingsDialog.key_event -> active child's key handler
  -> shared dialog key logic checks that same optional help content:
       Some(content) => local HelpOpen
       None          => no child help event; do not fall through to Attributes
  -> child update -> Task::none
```

Add F1 to `forwards_captured_key`, under the existing
`listens_for_definition_keys()` subscription only. Route it through the active
dialog, not a separate global help path. The optional content used to
configure the base panel is also the input to its F1 decision; do not add a
help-capability query or match in `SettingsDialog`. The active child guard
consumes the no-help case. Removal-confirmation precedence and modal-only
subscription boundaries remain unchanged.

**Escape and existing navigation**

```text
Captured Escape
  -> existing forward_editor_escape
  -> active dialog key route
  -> if supplied help is open: HelpDismiss -> Task::none
  -> otherwise: preserve existing Cancel route
```

The child checks open help before normal Escape-to-cancel. Attributes does
likewise, after nested Settings and removal-confirmation guards. A second
Escape preserves existing cancellation. Preserve current Tab/Shift+Tab,
Enter, Space, arrow-key, Emoticon picker, and focus/blur behavior; the
conditional help trigger is focusable and Space-activatable, while Enter
retains existing dialog navigation.

**Outside pointer press/release**

```text
Pointer press outside help, then release
  -> active base panel emits HelpDismiss
  -> forward the same press/release sequence to the active dialog
  -> target control performs its normal action once
  -> neither event reaches the obscured Attributes/workspace layer
```

The trigger is inside the active dialog. Clicking it while help is open
toggles closed once and must not be interpreted as an outside dismiss plus a
reopen. Preserve field blur collection and ordinary focus on the clicked
target. Do not create a click shield or swallow only one half of the click.

## Module Layout

- `src/ui/components/stdwidget_dialog.rs` — add optional help presentation to
  the shared panel contract; render `?` and help only for supplied content;
  provide typed callbacks and reuse the same supplied `Option` for help
  keyboard eligibility. Preserve clipping, modal input ownership, and
  existing focus/blur operations.
- `src/ui/components/stdwidget_dialog_help.rs` — implement only the small
  presentation/input helper needed by the base panel; do not add a supported
  settings list or help-specific subscriptions. Do not mount
  `measured.rs` unchanged.
- `src/ui/components/stdwidget_attribute_editor/{mod.rs,view.rs}` — own
  Attributes help content and transient visibility; provide brief table
  guidance to the base panel and keep nested modal routing unchanged.
- `src/ui/components/stdwidget_{text,integer,number,currency,choice,date}_settings.rs`
  — each component provides its help content and local visibility/events;
  move existing `.dialog_help(...)` paragraphs into that content. For Date,
  compose the general guidance, custom-pattern guidance, and the
  draft-dependent example into one optional help value. Keep validation,
  labels, and actions in the dialog.
- `src/ui/components/stdwidget_attribute_editor/settings_dialog.rs` —
  envelope every typed child view/key/focus event in an opening-identified
  `Event::Settings(SettingsMessage)`; check opening identity and payload
  downcast before local update, explicitly reporting stale/invalid messages.
  Test-only typed injections use the same checked path. Delegate key handling
  to the active child or shared help-agnostic key logic without querying a
  support registry.
- `src/ui/components/stdwidget_boolean_settings.rs` and
  `src/ui/components/stdwidget_emoticon_settings.rs` — provide no help
  content. Preserve Boolean's current behavior and Emoticon's picker-first
  key handler.
- `src/app/events.rs`, `src/app.rs`, and
  `stdwidget_attribute_editor::forwards_captured_key` — extend the existing
  definitions-modal captured-key route for F1; keep Escape on its existing
  route.
- `src/app/workspace.rs` and
  `src/app/workspace/definitions_editor.rs` — preserve active-modal routing,
  help-first Escape precedence, and explicit local update delegation.
- `src/ui/style.rs` — retain shared visual styles; remove the old
  in-column `.dialog_help(...)` use from the D021 dialogs rather than treating
  that method as the new capability source.

## Incremental Plan

1. Extend the shared base panel with `Option<HelpContent>` and local typed
   toggle/open/dismiss callbacks. Derive both trigger visibility and F1
   eligibility from that same value; keep open/closed state separate and
   transient. Implement fixed below-icon/right-aligned placement, clipping
   without repositioning or scrolling, and outside press/release pass-through.
   Add focused panel tests for `None` (no icon and no F1), `Some` (icon and
   F1), placement/clipping, trigger toggle, and click-through.
2. Integrate Attributes content and local state, then update its captured F1
   and help-first Escape handling. Verify nested settings and removal
   confirmation still exclude the obscured editor, with no changes to
   collection save/cancel or focus/navigation behavior.
3. Integrate the six in-scope settings children through the same base-panel
   contract and existing typed mappings. Move existing inline explanatory
   text into each help value. Keep Boolean/Yes-No and Emoticon content absent;
   ensure an active no-help child consumes F1 without opening Attributes help.
   Verify Date content follows a changed custom pattern and reports an
   unavailable example for an invalid pattern.
4. Verify full modal pointer, keyboard, focus, validation, and staged-save
   behavior on native and browser targets, then run targeted and full tests.

## Risks

- **High — divergent availability:** if icon rendering and F1 routing receive
  separately maintained flags, a no-help dialog can expose an icon or open
  nonexistent help. Pass the same optional content value to the base view
  and key decision; test both `None` and `Some`.
- **High — dropped or duplicated click:** incorrect outside press/release
  handling can suppress or double-activate Save, or reach the dimmed parent.
  Test the full sequence against a field, Save, Cancel, and `?`.
- **High — wrong Escape route:** missing help-first handling can cancel a
  dialog while its help is open. Preserve captured Escape routing and test
  focus in text inputs and choice controls.
- **High — modal/key regression:** F1 must reach only the active modal;
  removing child-modal guards could expose Attributes help behind a no-help
  child or removal confirmation. Preserve the existing modal-only key
  subscription and explicit active-child delegation.
- **Medium — base-panel integration:** `panel` currently returns a standard
  container and `.dialog_help` appends inline text. Adding the optional help
  composition may interact with the panel's scrollable reading area, focus
  order, or blur collection; preserve pinned actions and run focused panel
  tests.
- **Medium — Date content drift:** its current help is in two `.dialog_help`
  calls, one of which computes an example from the custom pattern. Combine
  them without freezing a stale example or moving field errors into help.
- **Medium — platform/accessibility assumptions:** F1 capture, click-through,
  clipping, and screen-reader exposure differ by target and require
  verification; do not claim untested accessibility support.

## Tests

- Base-panel tests: no supplied content means neither `?` nor F1 help; supplied
  content enables both from the same value; F1 opens idempotently; icon
  toggles; Escape dismisses before Cancel; clipping and placement remain
  fixed; trigger click does not reopen; outside press/release activates the
  active dialog target once.
- State tests: initial help closed; help-only events preserve draft, errors,
  staged settings, and save/cancel outcomes; close/replacement resets
  visibility; Date help example changes with its draft pattern and handles
  invalid patterns.
- Routing tests: captured F1 reaches only the open Attributes modal and
  active child; an active `None` child opens neither help nor underlying
  Attributes help; F1 outside the definitions modal is not newly intercepted;
  Escape dismisses open help before the existing cancel route; removal
  confirmation keeps precedence.
- Integration tests: outside clicks on fields retain normal blur/validation;
  Save and Cancel happen once; no click reaches the obscured Attributes
  parent; help opening/closing alone does not change drafts or dialog
  visibility; all existing keyboard navigation and Emoticon picker behavior
  remains intact.
- Manual native and browser checks: F1 while text and choice controls are
  focused; Escape at each modal level; constrained viewport clipping;
  click-through sequences; keyboard focus order, Space activation, accessible
  name, and help announcement. Screen-reader behavior remains unverified
  until checked.
- Run targeted tests for dialog help, settings state, editor routing, and app
  event forwarding, followed by `cargo fmt --check`, `cargo check`,
  `cargo test`, and available native plus `wasm32-unknown-unknown` checks.
  These are planned checks, not claims that they have run.

## Decision

Use the shared base dialog as the sole renderer of the optional help trigger
and content. Each participating dialog supplies its own optional help value
and owns its transient open/closed state. Derive icon presence and F1
availability from that same optional value, route events through existing
typed child mappings and modal key forwarding, and keep all existing draft,
validation, focus, navigation, Save/Cancel, clipping, and outside-click
semantics.

Do not add a centralized supported-settings list, a separate capability
boolean, help state in `App`/`WorkspaceState`, a global event bus, async
Tasks/subscriptions, or a nested help modal. Do not reuse the full-screen
`HelpDialog` or mount the experimental measured helper unchanged. No product
or architecture blocker is unresolved; native/browser focus, event capture,
clipping, and screen-reader behavior remain verification dependencies.

## Implementation progress — Choice and Date

Choice and Date Settings now supply dialog-specific help through the shared
panel. Their existing explanatory text moved out of the body; Date's custom
pattern example is recomputed from the current draft and reports unavailable
examples without changing validation or draft state. Both components route
F1 and help-first Escape through the active settings adapter. The obsolete
in-column `dialog_help` extension was removed after its final callers moved.

Focused component and adapter tests, a headless app-level test that drives the
real Choice/Date help trigger through the active adapter and root dispatch,
the full 493-test binary suite, native and WebAssembly checks, formatting, and
diff checks passed. The user reported manual tests passed on 2026-12-31;
scenario-by-scenario results and platform details were not supplied, and this
session did not independently verify them. Screen-reader support is not
independently confirmed.

## Help visibility refactor

Each participating dialog owns a `DialogHelpState` that applies the shared
open, toggle, and dismiss transitions. Content, key precedence, and event
routing remain with the existing dialog owners. Automated verification passed
after the refactor: 494 binary tests, native and WebAssembly checks,
formatting, and diff checks. The user's earlier manual-test report predates
this refactor; manual behavior on the updated code has not been reverified.
