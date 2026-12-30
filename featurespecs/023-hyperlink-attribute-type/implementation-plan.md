# Feature 023: Hyperlink attribute implementation plan

## Status and inputs

**Reopened at user request on 2026-12-29; implementation is in progress.**
Separate Grid and Tree context-menu link choices are implemented but awaiting
interactive verification. Ctrl+K is implemented with the user's accepted
timing limitations; physical native keyboard interaction remains unverified.
Actual Windows/browser HTTPS navigation, popup behavior, and accessibility
remain unverified.

The user approved the six follow-up product
decisions on 2026-12-29 and subsequently restricted hyperlinks to HTTPS and
2 KB. The architect specified the wire/domain contract and a browser-targeted
validator. An isolated Windows/WASM parser probe passed; application
integration and platform feasibility remain gates in
[architect.md](./architect.md). The package editor can stage hyperlink changes,
and Grid supports direct pointer and Space editing. Tree-card editing is
implemented for the displayed first-visible Hyperlink. Separate open buttons
and the editor's Open link action have platform adapters, but their native and
browser behavior remains unverified.

Inputs, in precedence order:

1. [Approved scope and feasibility gates](./scope.md).
2. [Product-owner review](./product-owner.md).
3. [UX advice and review](./ux.md).
4. [Architect advice](./architect.md), where consistent with the approved
   HTTPS-only scope.

This feature spans domain values, persistence, undo, cross-component routing,
and platform effects. The workflow-triage hard-escalation criteria apply.
Obtain user approval before initializing Spec Kit or its artifacts; this
requested plan is not that initialization.

## Gates before implementation

### Approved product decisions

| Decision | Approved behavior |
| --- | --- |
| Keyboard action | A labeled editor action and separate Grid-row and Tree-card context-menu entries, with a keyboard-navigable choice of attribute names; reuse each menu's Context Menu key or Shift+F10. |
| Minimum viewport | 360 × 320 logical pixels of application content, subject to native/browser testing. |
| Direct Tree-card editor | Save commits one pair and one undo unit; Cancel discards. An editor opened from the package editor still stages in its parent. |
| Older readers and schema | Read schema 1; write schema 2 when a Hyperlink definition is present, even with no packages or only empty values; otherwise retain schema 1 when representable. Old strict readers reject schema 2. |
| Editor Open link | Open the visible URL draft without saving or closing; empty/invalid drafts report errors. Outside the editor use the selected committed value. |
| Grid/Tree activation | Click the description to edit; activate its adjacent open button to open the committed URL. This replaces Ctrl-click. |
| Initial value | An empty description and URL for a new definition and its package values; no configurable default is included. |
| URL policy | Empty or valid HTTPS starting with `https://`, at most 2,048 UTF-8 bytes including its prefix. The editor adds the prefix to scheme-less entries during validation; explicit non-HTTPS schemes are rejected. |

The approvals and HTTPS/length decision are recorded in
[scope.md](./scope.md). The architect's browser-targeted validator is specified
and tested only in an isolated probe; production integration and the platform
feasibility gate remain open. Do not remap Ctrl+K or change launch semantics
without explicit approval.

### Platform and safety feasibility

The user authorized proceeding on 2026-12-29 despite the pending platform
checks. This is not a claim that the checks passed. Before completing the
platform integration or claiming support, run a bounded experiment through
the actual Iced input route on the supported Windows native and browser targets:

- Record OS, browser, and versions; the README identifies current desktop Edge,
  Chrome, and Firefox as browser targets. Check selected and unselected
  open-button activation in Grid/Tree, duplicate events, and Tree
  selection/drag interference.
- Check Ctrl+K interception and clipboard user-activation and permission
  behavior, including valid, empty, invalid, and denied reads. Determine
  whether the clipboard API can report permission failures distinctly.
- Test browser new-window requests from both pointer and keyboard gestures
  with popups allowed and blocked, including opener isolation. Establish
  observable outcomes; do not infer a blocked popup solely from a null handle
  without verifying the chosen isolation mode.
- Test non-shell native HTTPS launch handoff and observable errors with a
  benign, consented target. Reject other schemes without launching them.

Keep experiment artifacts isolated and remove temporary code afterward. Report
results as evidence, including limitations; a successful handoff is not proof
that a destination loaded. If safe activation of an approved scheme, a
shortcut, a new window, or required failure feedback cannot be delivered,
stop and return the evidence and alternatives for an explicit product decision.
Do not silently weaken scope or claim success.

#### Preliminary source inspection

The current browser adapter in `src/startup.rs` intercepts canvas keydown
events in capture phase. When no attribute editor is marked open, it stops
propagation for reserved Ctrl/Alt/Meta shortcuts; while an attribute editor is
marked open, it does not apply that shortcut policy. Existing value and
definition editors synchronize that state. A new hyperlink editor must
coordinate its lifetime with this policy and verify Ctrl+K through the actual
browser and Iced input route. This inspection does not establish browser
shortcut interception or clipboard permission behavior.

The current Grid `SelectRow` and Tree `CardPressed` mouse-area messages do not
carry modifier state; Tree card presses also start its hold/drag tracking.
Separate edit and open targets replace the former Ctrl-click requirement.
Prevent duplicate edit/open events and broken drag/modal behavior, and verify
how Ctrl+K reaches its owner.

Iced 0.14's `clipboard::read()` returns `Task<Option<String>>`; the inspected
`iced_winit` clipboard adapter converts read errors to `None` and also returns
`None` when unavailable. That API does not expose a distinct error reason.
Do not present `None` as a confirmed empty clipboard or claim permission
denial can be distinguished without testing a different platform adapter.

On the current machine, Rust 1.99.1 and the Windows and WASM targets are
installed. Edge 159 and Chrome 159 were found at standard installation paths;
Firefox was not found at the checked standard paths. Existing native and web
build artifacts were present but their freshness and interactive behavior were
not established. No native or browser interaction, clipboard permission,
popup behavior, or launch outcome was tested; the feasibility gate remains
open.

## Approved behavior and invariants

- One work package can have multiple independent Hyperlink attributes; an
  attribute name is its title. Existing saved definitions cannot be converted
  to Hyperlink, including when values are empty or no WBS exists; new
  definitions can be Hyperlink.
- A value is one description/URL pair. Description is at most 20 Unicode
  scalar values. URL is empty or valid HTTPS starting with `https://`, with
  a nonempty host and at most 2,048 UTF-8 bytes including the prefix. Reject
  other schemes, relative links, plain file paths, and over-limit values
  without truncating them. A nonempty URL requires a non-whitespace
  description. Clearing a URL retains its description.
- Grid shows the description; Tree shows it only when the Hyperlink is the
  first visible attribute. Blank stays blank. Other Tree hyperlinks remain
  reachable via the work-package editor.
- Clicking the description selects an unselected package and opens editing.
  The adjacent open button selects it and opens the URL without opening the
  editor. Ctrl+K in the
  editor replaces the whole URL only for a valid clipboard URL; failure leaves
  the draft unchanged and produces feedback.
- Grid Save commits the pair; Cancel discards it. A child opened from the Tree
  package editor stages to its parent; parent Save commits atomically and
  parent failure retains the draft and leaves committed data unchanged.
- Open link does not save or close an editor. Empty URL and observable launch
  failures receive feedback without project mutation. Preserve JSON/XML/YAML
  round trips, committed-edit undo, and rejection of Excel imports whose
  headers match Hyperlink definitions.

## Proposed ownership and event flow

The following is a design direction, contingent on the gates, not a finalized
API. Reuse the repository's Iced 0.14 `Task` and `.map(...)` conventions.

| Responsibility | Proposed owner |
| --- | --- |
| Validated pair, URL rules and any reversible value representation | Domain model, independent of Iced and persistence DTOs. |
| Definitions, committed package values and atomic edits | Existing `ProjectState` and WBS; existing edit history records a whole pair. |
| Package draft and staged child result | Existing `stdwidget_value_editor::State`; only parent Save commits the package. |
| Hyperlink fields, touched errors, focus and child outcomes | A local hyperlink editor component with typed events and Save/Cancel/Open outcomes; its draft survives validation failure. |
| Cross-view selection, modal guards and external effects | Workspace coordinates stable package/attribute IDs and routes outcomes; Grid and Tree retain separate menu state. |
| Clipboard/open requests | Initiating editor or workspace owns request identity; completions are matched to the active editor, target, and generation before applying results. |

Example Grid path: separate typed edit and open activations carrying
package/attribute IDs travel through table event mapping, `view::route_event`
and `App::update` to workspace. Workspace first coordinates the existing inline
draft and selection, then runs the requested path. The child's
view, focus/blur tasks, and effect completions map back through each owning
parent. A nested child Save returns a complete validated pair to the package
draft, not to the project. Reject or invalidate stale completions after close,
replacement, target change, or a newer request.

## Sequenced implementation increments

Each increment starts with focused failing tests for the specified behavior,
then implementation and the smallest relevant test command. Keep mutually
dependent exhaustive enum and persistence changes in a compilable increment;
do not weaken existing tests. Later increments depend on all prior applicable
gates and increments.

### 1. Finalize the wire and domain contract

**Depends on:** the approved product and compatibility decisions and definitive
architect review. No persistence or model edits until the wire/migration policy
is specified and reviewed.

- Specify an unambiguous, versioned, reversible pair representation. The
  architect proposes a typed `HyperlinkValue` with a kind-specific, ASCII-safe
  string codec to preserve the existing string-valued model, drafts, and undo.
  Finalize the exact grammar, empty representation, canonicalization, malformed
  input behavior, and length handling before adopting it. A typed domain-value
  alternative must be reviewed if the codec cannot preserve the contract.
  Never decode other attribute kinds as hyperlinks or expose encoded text in UI.
- Specify domain parsing and validation independently of serialization:
  preserve both entered strings losslessly, count Unicode scalar values,
  enforce the HTTPS-only 2,048-byte limit and reject malformed, relative,
  non-HTTPS and plain-path inputs. Verify the selected parser on native and
  WASM without silently normalizing the stored URL. Select dependencies only
  after compatibility is established.
- For the approved schema policy, define exact schema-2 kind/settings/value
  syntax, schema-specific validation, version selection and error behavior.
  Schema 1 must not silently accept the new kind. Specify legacy reads and
  write selection before changing `CURRENT_SCHEMA_VERSION`; the current reader
  accepts only one version.

**Exit:** reviewed representation and migration contract; tests specified for
empty, description-only, Unicode/control characters, punctuation, malformed
encodings, HTTPS/non-HTTPS/path inputs, and URL length boundaries. Product
answers are recorded. The contract is implemented and automated native and
WASM checks have passed. Interactive platform feasibility remains unverified;
the isolated parser probe does not establish launch or input behavior.

### 2. Domain, definition creation, and conversions

**Depends on:** increment 1.

During this increment, Hyperlink values are read-only and displayed by
description; the editor and Open link actions are not available until later
increments. Do not expose the encoded value as editable text.

- Add the Hyperlink kind and pair validation in
  `src/model/attribute_definition.rs` and a focused type module under
  `src/model/attribute_definition/`, following existing attribute patterns.
  Update exhaustive selectors, formatting, and model exports as required.
- Extend the definitions editor and the project/domain boundary to reject
  converting an existing saved non-Hyperlink ID, including empty values and
  the no-WBS branch of `src/app/project.rs`. Allow a newly created definition
  to select Hyperlink. Apply the approved initial-value decision, not a
  hard-coded unapproved default.
- Validate and normalize at domain boundaries as well as in UI; preserve
  independent pairs and return explicit errors rather than a fallback value.

**Focused tests:** definition creation and uniqueness, saved conversion
rejection with/without WBS and empty/nonempty values, new unsaved definitions,
description lengths 20/21 including non-ASCII, whitespace with nonempty URL,
clearing URL, URL/path validity, reversible codec, malformed values, HTTPS and
other schemes, and 2,048/2,049-byte boundaries including multibyte UTF-8.
Verify that oversized typed, pasted, loaded, and opened values are rejected
without truncation or mutation.

### 3. Native persistence, compatibility, and Excel import

**Depends on:** increments 1–2 and the approved schema policy.

- Add the exact DTO kind/settings in `src/persistence/document.rs` and a
  dedicated bidirectional mapping under
  `src/persistence/attribute_definition/`. Keep both dispatcher matches
  exhaustive; update XML adapters, neutral validation, format fixtures, and the
  native file contract and persistence documentation as required.
- Implement the approved version readers/writer selection and migrations.
  Test schema 2 even for an empty Hyperlink
  definition, schema 1 for representable projects, explicit rejection by a
  baseline old reader, and rejection of unsupported or internally
  inconsistent versions. Preserve IDs, order, existing settings and values.
- Reject a matching Excel column at reconciliation in
  `WorkBreakdownStructure::reconcile_definitions`, before project replacement,
  regardless of whether its cells are empty. Preserve existing header matching.

**Focused tests:** kind DTO/domain mapping; old fixtures; JSON/XML/YAML
round trips for multiple links, both-empty and description-only pairs,
Unicode/control characters and long URLs; invalid/malformed encoded pairs;
atomic native-open failure; Excel matching blank/nonblank columns and
unchanged project, definitions, dirty state, and undo history. Use the existing
`ProjectState::replace_native` candidate boundary.

### 4. Transactions, undo, and hyperlink editor

**Depends on:** increments 2–3 and the approved initial-value and Tree
transaction decisions.

The package-editor child, direct Grid editing, and direct Tree-card editing
are implemented. Direct Tree Save commits one undoable pair and Cancel
discards it. Open actions use platform adapters but still require platform,
keyboard, and accessibility verification.

- Add a local modal hyperlink editor with Description, URL and the
  keyboard-accessible Open link icon beside URL. Use shared dialog
  layout/focus/validation helpers and central styles; initial focus is
  Description. Validate on blur and Save,
  including untouched fields and dependent description validity; show adjacent
  actionable errors and retain invalid drafts. Fit narrow viewports with
  scrollable content and visible actions.
- Route typed child events, focus/blur tasks and outcomes through their actual
  parent message boundaries. Keep the active child modal. Tab/Shift+Tab and
  Enter navigate; Space activates focused actions; Escape cancels the active
  level and focus returns to the initiating control when available.
- Grid Save commits one pair. Child Save from the package editor stages a
  complete pair; parent Cancel discards staging and parent Save commits all
  fields atomically. Implement direct Tree behavior only as approved. Keep
  draft and committed history/dirty state unchanged on failed commits.

**Focused tests:** invalid-to-valid and untouched-invalid Save; dependent
validation; child Save/Cancel and parent Save/Cancel/failure; Grid Save/Cancel;
approved direct-Tree boundary; one undo restores both fields; grouped package
undo and intervening-edit guards; mapped focus/blur and modal routing; draft
undo precedence. Do not add or claim committed redo support.

### 5. Grid, Tree, and accessible link choice

**Depends on:** increment 4 and the approved keyboard placement/binding.

- Extend `src/ui/components/stdwidget_wbs_table.rs`,
  `src/app/workspace/table/events.rs`, `src/view/org_chart.rs`, and
  `src/app/workspace/chart.rs` at their existing boundaries. Decode only the
  description for display. Provide a usable hit target even for a blank
  description without inventing display text.
- Preserve selection coordination and invalid inline drafts. Route description
  and open-button activation separately, without duplicate edit/open actions;
  prevent Tree hold/drag events from leaking through hyperlink activation.
  Preserve the first-visible rule and package-editor access to other links.
- Implement the approved keyboard route and named choice for multiple
  attributes. Keep the Grid and Tree menus
  separate; Tree's existing single-action menu needs real multi-item keyboard
  navigation, not just reused event names.

**Focused tests:** selected/unselected description and open-button activation, invalid
inline draft, blank display and hit target, first-visible Tree behavior,
multiple named links including empty values, menu keyboard navigation and
focus return, no duplicate events, selection/drag/modal guard regressions.

### 6. Clipboard and platform launch integration

**Depends on:** successful feasibility gate, increments 4–5, and the approved
Open link URL-source decision.

- Implement the verified platform-specific adapters with explicit success,
  failure, and asynchronous completion messages where observable. Preserve
  user activation for browser opening; a Task boundary must not be assumed
  gesture-safe. Do not use shell interpolation or navigate the application
  window. Do not report destination load as established from handoff.
- Ctrl+K reads clipboard through the verified route, validates the complete
  URL, and replaces the draft only on a valid result. Report empty, invalid,
  denied, or otherwise observable read failure without changing the URL.
  Ignore completions from a stale or closed editor.
- Open link uses the approved source and preserves draft, committed project,
  selection semantics, and modal state. Report empty URL and observable launch
  failures. If the platform cannot support an approved scheme or feedback
  guarantee, stop for a product decision rather than silently restricting it.

**Focused tests:** valid/empty/invalid/denied clipboard, stale completion after
close or new request, unselected open-button activation, launch failure and unchanged
project, empty URL, repeated requests, and Open without save/close. Test the
approved draft-versus-committed behavior explicitly.

### 7. Integration, documentation, and completion

**Depends on:** increments 1–6.

- Review the complete diff for model/DTO parity, lossless string handling,
  saved IDs and ordering, modal guards, mapped tasks, error visibility, and
  unchanged unrelated attribute behavior. Update user-facing documentation
  and native format documentation to reflect the *approved and verified*
  behavior, including any old-reader limitation.
- Run the focused tests first, then the relevant repository checks below.
  Use `CARGO_INCREMENTAL=0` for Windows Cargo commands where appropriate:

  ```powershell
  cargo fmt --all -- --check
  cargo test --locked
  cargo check --locked --target wasm32-unknown-unknown
  cargo clippy --locked --all-targets
  cargo doc --locked --lib --bins --no-deps --document-private-items
  git diff --check
  ```

  Run `trunk build --release --locked` for the supported browser build; run
  `node --test web\bootstrap.test.js` if browser bootstrap code changes. Report
  missing prerequisites or failures rather than treating a skipped check as a
  pass.
- Manually verify Windows and supported browser targets at the approved
  minimum **content** viewport and normal sizes: both views, selected and
  unselected items, multiple/empty links, Save/Cancel/undo, keyboard-only
  navigation, focus restoration, Ctrl+K, popup/clipboard denial, long URL,
  and error feedback. Record browser/OS versions and results. Separately test
  screen-reader roles, announcements and modal behavior before claiming
  accessibility compliance.

**Original completion gate:** all approved acceptance criteria pass; product and
architecture gates are resolved; platform limitations and manual verification
gaps are explicitly reported. This gate was not met when the feature was
previously closed; the outstanding work is listed in the status above.
