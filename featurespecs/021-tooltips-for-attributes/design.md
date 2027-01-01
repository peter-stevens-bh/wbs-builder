# D021 — dialog help design

## Outcome and constraints

Attributes and the Text, Integer, Number, Currency, Choice and Date Settings
dialogs supply built-in help. The shared dialog renders `?` and handles help
only when that dialog supplies `Some` content. There is no central list or
separate capability flag. Yes/No, Emoticon, attribute values, removal
confirmation and other dialogs remain help-free.

Help opens on `?` or F1, closes on `?`, outside click or Escape, and never
changes a draft or validation by itself. F1 opens rather than toggles. Outside
clicks close help without activating the underlying target; a second click
performs the normal action. While help is open, descendant overlays are
hidden and cannot receive pointer input. Escape closes help before cancelling
the dialog. This dismissal behavior supersedes earlier click-through and
overlay-priority decisions in the feature records. Preserve the UX document's
focus, accessibility, placement and clipping requirements.

## Existing integration points

- `stdwidget_dialog::panel` wraps its content in a scrollable reading area;
  `reading_panel` pins actions below it. `style.rs`'s
  `into_save_cancel_panel` calls `panel`. Titles currently live inside each
  content column; `.dialog_help` appends inline detail text.
- The Attributes view stacks an opaque child settings modal over the parent;
  removal confirmation has its own panel. `State::key_event` routes to an
  active settings child first and returns even if it did not handle the key.
  `SettingsDialog` maps typed child views and updates and currently translates
  keys through one active adapter; Emoticon handles its picker keys itself.
  All eight current configurable kinds wrap their typed events in the generic
  opening-identified `ComponentAdapter<S>` / `SettingsAdapter` boundary.
  `SettingsDialog` has only `Closed` and one active adapter with a row index.
  The `AttributeType` state-construction and initial-focus-ID enum match in
  `mod.rs` remains the fixed compile-time factory, not runtime routing.
- `App::subscription` forwards ignored events, captured editor Escape and
  selected captured definitions keys. `WorkspaceState::handle_key` confines
  definitions keys to the Attributes modal. The existing text input can
  consume Escape to unfocus; `ObserveBlur` can then emit validation.
- `stdwidget_dialog_help.rs` is empty. The unmounted `measured.rs` is not
  suitable: its fallback placement and scrolling contradict D021.

## Proposed implementation

### Shared dialog and presentation

In `stdwidget_dialog.rs`, retain the existing `panel` and
`into_save_cancel_panel` behavior for all existing no-help callers. Add a
help-capable panel entry point accepting the existing scope, width, maximum
height, reading content and actions, plus a title and an optional help
configuration:

```text
HelpContent { accessible_name, lines: Vec<String> }
HelpConfig<Message> { content: HelpContent, open: bool,
                      toggle: Message, dismiss: Message }
panel_with_help(..., title, reading, actions, Option<HelpConfig<Message>>)
```

Each owner constructs its `Option<HelpContent>` via one `help_content()`
method; use that method both to build the optional panel configuration and as
the input to shared F1/Escape key logic. `None` renders no trigger and F1
produces no help event. The separate `open` value is transient visibility,
not another availability decision. A small shared `HelpEvent` enum
(`Toggle`, `Open`, `Dismiss`) and helper for F1/Escape may be reused by
owners; map events to each owner's typed message. A help event returns
`DialogOutcome::None` or editor `Outcome::None` immediately, without entering
the field-edit path that clears errors or refreshes validation.

Move each participating title out of its reading column into a shared header
row: title left, focusable `?` right. Keep the header and actions fixed and
the reading area scrollable within the existing maximum height; account for
header height and spacing. Use the existing focusable action behavior for
Space and visible focus, and preserve Enter navigation. Keep the existing
explicit initial field focus IDs; ensure the Attributes `focus_first` fallback
still selects the first editable control or action, not the new header button.
The trigger joins the active dialog's cyclic focus order; help content is not
a focus stop or modal.

Implement the small positioning/input wrapper in `stdwidget_dialog_help.rs`,
mounted only by the help-capable panel. Put the popover above the active
dialog's reading and action layers without affecting their layout. Anchor its
right edge to the trigger's right edge and its top 6 px below the trigger;
use a 300 px width and central style constants. Clip drawing and hit testing to
the available viewport: no flip, shifting, resizing to fit or help scrolling.
The dialog itself retains its existing overflow and pinned actions. Do not
mount the experimental measured helper.

On a pointer press outside both trigger and popover, publish one dismiss
message and forward the original press to the active dialog; forward the
release normally even if dismissal rebuilds the view. Do not capture either
half solely for dismissal. Presses inside help do not dismiss it. Treat the
trigger as inside so its own toggle is the only message for that click.
Preserve the existing opaque child-modal boundary: never forward to the
obscured Attributes panel or workspace. Preserve normal field blur and target
activation, including Save and Cancel.

When help is open, intercept Escape at the active panel's event boundary
*before* a focused input or its choice overlay can consume it or unfocus.
Capture it without publishing a second local event; the existing captured
Escape subscription delivers it once to the active dialog's key route, which
emits `Dismiss`. This avoids `ObserveBlur` validation from help-only Escape.
Do not intercept Escape when help is closed. Make the obscured parent wrapper
inactive while a child or confirmation is active. Verify overlay event ordering
in Iced 0.14; the implementation must cover a focused choice overlay as well
as a text input and must not dispatch duplicate Escape messages.

Give the trigger a dialog-specific accessible name and associate/announce the
guidance where supported by the target's Iced accessibility facilities.
Clipped guidance must remain completely accessible to assistive technology
without falsely describing it as visually visible. Do not claim support until
verified; record any platform or framework limitation.

### Dialog owners and routing

1. In `stdwidget_attribute_editor/{mod.rs,view.rs}`, add local closed-by-default
   visibility and typed help events. Supply brief content, for example: “Enter
   a Name, choose Show and Type, and use Settings for type-specific options.
   Save Attributes to apply changes.” Keep the existing keyboard-shortcut
   detail in the body. Mount the help panel only for the Attributes panel, not
   its confirmation. Preserve the existing active-child and confirmation
   guards and typed blur collection.
2. In each of `stdwidget_{text,integer,number,currency,choice,date}_settings.rs`,
   add local visibility and a `Help(HelpEvent)` message; create
   `help_content()` from that component's existing `.dialog_help` lines and
   move those lines out of the body. Preserve labels, errors and non-help
   instructions, including Date's bounds detail. Date combines its general
   lines with the existing custom-pattern instructions and `example()` only
   when Custom is selected; recompute from the current draft, retaining the
   existing “Example unavailable” error text. Opening/closing help must not
   validate the pattern.
3. Keep `SettingsDialog` as a typed adapter, not a help registry. Delegate F1
   and help-first Escape to the active child's key handler, which calls the
   shared helper with its own `help_content()` and visibility before existing
   navigation/save/cancel translation. Preserve Emoticon's picker-first
   behavior and Boolean's existing behavior; both have no help content, so F1
   does not reach Attributes. Map child messages and focus/blur tasks through
   the single production `Event::Settings(SettingsMessage)` route. Check opening
   identity and typed payload downcast before update; report and ignore
   stale/invalid messages. Test-only typed setup events wrap the active opening
   and use this same checked update; read-only state inspection replaces
   old kind-variant assertions. Construct new child states with help closed;
   discard visibility on close or replacement.
4. Add F1 to `stdwidget_attribute_editor::forwards_captured_key`; retain the
   existing modal-only captured-key subscription in `app.rs`/`app/events.rs`
   and the ignored-event path. In Attributes key handling, check active child
   and removal confirmation first, then the shared help key helper, then
   existing shortcuts. Keep `workspace.rs` and
   `workspace/definitions_editor.rs` modal, staging, save/cancel and focus
   routing intact except for necessary integration. Ensure a physical key
   produces one routed message, not one from each subscription.

## Implementation order and verification

1. Add the shared panel contract, header and presentation/input wrapper; keep
   old callers unchanged. Test `None` versus `Some`, fixed geometry and
   clipping, trigger toggle, idempotent F1, Escape interception, and a complete
   outside press/release including trigger and Save.
2. Integrate Attributes and then the six settings children and typed routes.
   Test help-only events against snapshots of draft, errors and staged values;
   verify initialization/reset, Date custom/invalid examples and moved text.
3. Test captured and ignored F1, and Escape from focused text and choice
   controls: active child only, no-help child and confirmation block parent,
   first Escape dismisses without blur/validation, second retains existing
   cancellation. Check F1 outside Attributes is not newly intercepted.
4. Test outside clicks on a field, Save and Cancel for one normal action and
   blur where appropriate, no parent activation, no `?` reopen, and unchanged
   focus, Enter/Tab/arrow/Space and Emoticon picker behavior. Regression-check
   save, cancel, validation and staged settings.
5. On native and browser, use the existing `manual-tester.md` plan for all
   seven dialogs, constrained viewport clipping, focus and screen-reader
   checks. Run targeted dialog/editor/app tests, then `cargo fmt --check`,
   `cargo check`, `cargo test` and available native/wasm checks.

## Decisions and limitations

No product or architecture decision remains open. Iced overlay ordering,
browser F1 delivery, pointer pass-through, clipping and accessible naming,
announcement and complete access to clipped text are verification dependencies.
Source was inspected for this design; no application code was changed and no
tests or manual checks were run.
