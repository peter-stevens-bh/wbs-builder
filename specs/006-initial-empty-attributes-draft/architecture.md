# Architecture: initial-empty-attributes-draft

**Branch**: `006-initial-empty-attributes-draft` | **Date**: 2026-12-19

## Assumptions

- The product scope, acceptance criteria, and [UX specification](./ux.md) are approved.
- The repository uses Iced 0.14 `Task` APIs (`Cargo.toml`); no Iced `Command` or legacy
  `Application` API is involved.
- The existing attribute component remains the owner of staged definitions. This
  feature does not introduce a ViewModel, event bus, service, or new dialog.
- `AttributeDefinitions::default()` means zero saved definitions. Saved definitions
  may not be inferred from WBS row content or from the editor's current row count.
- An empty-name row is valid as draft state but invalid as committed project data.
- There is no asynchronous work on this path, so no request identity or
  stale-result guard is required. Existing asynchronous import work remains
  independently guarded and does not change the definitions draft.
- The existing native/browser modal and keyboard-navigation conventions remain in
  force. Screen-reader behavior remains a manual-verification requirement, as
  stated in `ux.md`.

## Component Tree

- `App`
  - `WorkspaceState`
    - `ShellState` (modal/open state and shell focus target)
    - `ProjectState` (saved `AttributeDefinitions`)
    - `stdwidget_attribute_editor::State` in `definitions_draft`
      - staged `DraftRow` values and name validation
      - existing nested type-settings dialogs
    - `AttributeEditorView` (declarative definitions dialog view)
      - existing table/name/type/settings controls
      - Save and Cancel actions

`src/app.rs`, `src/app/workspace.rs`, and
`src/app/workspace/definitions_editor.rs` retain orchestration ownership.
`src/ui/components/stdwidget_attribute_editor.rs` retains draft, row, validation,
and child-dialog ownership.

## State Ownership

| State | Owner | Initial state | Mutations | Reset/cancel |
| --- | --- | --- | --- | --- |
| Saved definitions | `ProjectState` / `AttributeDefinitions` | Existing saved rows, possibly empty | Only `WorkspaceState::apply_definitions` after a valid editor `Save` outcome | Unchanged by open, edit, blur, invalid Save, or Cancel |
| Dialog open state | `WorkspaceState::shell.attributes_open` | `false` | Existing shell action opens; close action closes after Cancel or committed Save | Set `false` without touching saved definitions on Cancel/Escape |
| Active definitions draft | `WorkspaceState::definitions_draft: Option<State>` | `None`; fresh `State` is installed on each permitted open | Editor events mutate only this draft | Drop the whole `State` on close; a later open constructs a fresh draft |
| Original definitions snapshot | `definitions_editor::State::original` | Clone of saved definitions at open | Never mutated as draft fields change | Dropped with the draft |
| Draft rows | `definitions_editor::State::rows` | Exactly the saved rows; when the snapshot is empty, insert exactly one `DraftRow` at index 0 | Existing `Name`, `Kind`, settings, Insert, Remove, reorder, and validation events | Replaced by a new snapshot on the next open; Cancel does not merge into project state |
| Automatically staged row | `definitions_editor::State::rows[0]` | `id: None`, `name: String::new()`, `name_touched: false`, `name_error: None`, `visible: true`, `kind: DraftKind::Text`, and the same defaults as existing `Event::Insert` | User edits the staged row; normal Save promotes it by the existing insert-text path | Dropped on Cancel/Escape; recreated only when a later open snapshot has zero saved rows |
| Selected row | `definitions_editor::State::selected` | `Some(0)` for the automatic row; existing `None` behavior for saved-only drafts | Select, insert, remove, move, edit, and reorder events | Dropped with draft |
| Name-validation state | Each `DraftRow.name_touched` / `name_error` | Untouched, no error for the auto row | `NameBlur`, name revalidation, or Save validation | Draft discard removes it; typing a corrected value revalidates using existing duplicate/empty logic |
| Nested settings modal and draft | Existing optional settings states in `definitions_editor::State` | `None` on editor open | Existing child type events | Child Cancel keeps the parent draft; parent Cancel drops all drafts |
| Shell focus fallback | `ShellState::menu.focused_target` | Existing `AttributesClose` while the dialog is open; `Menu(MenuId::Edit)` after close | Existing `ShellState` actions | Restored by the existing close action |
| Focus-return location | `WorkspaceState` (minimal new internal value, only if both Edit-menu and Add-attribute-button entry remain supported) | Set by the opening route before the draft is installed | Not changed by field events | Read and cleared on Save/Cancel; unnecessary for the primary Edit-menu-only path if that control is always the fallback |

The row-insertion rule belongs in `definitions_editor::State` construction, not in
the workspace or view. `State::new` (and test-only `State::with_locale`, through
the same constructor path) should use one shared empty `DraftRow` factory. The
normal `Event::Insert` arm should use that factory too, so the automatic row and
manually inserted Text rows cannot acquire different defaults.

Do not represent the automatic row as a saved `AttributeDefinition` and do not
mutate `ProjectState` during open. Its `id: None` plus the unchanged original
snapshot ensures the normal Save path inserts it only on commit.

## Messages and Outcomes

No new application or view message is needed for the opening case. The existing
`Message::View`, `workspace::Message::OpenAddAttribute`,
`workspace::Message::Definition`, and `definitions_editor::Event` boundaries are
retained.

| Component | Event | Outcome | Parent action |
| --- | --- | --- | --- |
| View / menu | Attributes activation | Existing `Action::Execute(CommandId::Attributes)` | `WorkspaceState::handle_action` opens the modal and constructs the draft |
| View | Add Attribute button | `ViewEvent::OpenAddAttribute` | Existing route to `workspace::Message::OpenAddAttribute` and `WorkspaceState::add_attribute` |
| `definitions_editor::State` construction | No event; zero saved rows | Exposes whether the opening focus belongs at row 0 | Workspace schedules the opening focus Task after installing the rendered draft |
| Name input | `definitions_editor::Event::Name(index, value)` | `Outcome::None` | Keep only the staged name; clear/revalidate existing errors |
| Name input blur | `Event::NameBlur(AttributeId)` | `Outcome::None` | Mark the stable row touched and set/remove its inline error |
| Save action / key | `Event::Save` | `Outcome::Save(definitions, removed)` when valid | `WorkspaceState::update_definitions` applies the commit, announces `Attributes saved.`, then closes |
| Save with invalid name | `Event::Save` | Existing `Outcome::FocusName(first_invalid_index)` after validation (instead of losing that distinction as `None`) | Parent focuses the first invalid name and collects resulting blur events; dialog and draft remain open |
| Save with another field/domain failure | `Event::Save` / workspace commit failure | `Outcome::None` plus existing editor `error` | Keep the full draft open; show existing inline or dialog-level feedback. Do not report a success or clear the draft |
| Cancel action / parent Escape | `Event::Cancel` or child `key_event` result | `Outcome::Cancel` | Announce `Attribute changes cancelled.`, close, discard draft, return focus |
| Row Insert | `Event::Insert` | `Outcome::FocusName(index)` | Existing workspace focus task; this remains normal manual insertion behavior |
| Navigation keys | Existing local `Move`, `MoveFocus`, and child settings events | Existing focus outcomes | Existing typed focus Tasks remain unchanged |
| Nested-dialog Escape | Child Cancel event | Child Cancel outcome, then editor `FocusName(index)` | Close only child; preserve parent row/draft |

`Outcome::FocusName` is an existing semantic focus outcome and is sufficient for
invalid-name Save. A new broad outcome enum or event is not justified. The editor
should expose a small read-only opening-focus query (for example an
`initial_focus_index() -> Option<usize>`), so workspace orchestration does not
inspect private `rows` or reconstruct row content.

## Message and Task Flow

### Open through Edit > Attributes

1. The menu command emits `Action::Execute(CommandId::Attributes)`.
2. `WorkspaceState::handle_action` applies the shell action, which sets
   `attributes_open = true` and `focused_target = AttributesClose`.
3. `open_definitions_draft` synchronously creates one fresh
   `definitions_editor::State` from `project.definitions`.
4. `State::new` copies saved rows. If and only if the source is empty, it adds one
   untouched Text `DraftRow`, selects index 0, and reports opening focus index 0.
5. The Iced update returns a `Task<Message>` for
   `operation::focus(definition_input_id(0))`. Iced mounts the state represented
   by the update before the operation is executed. It must be a single direct
   focus operation; no menu/action-button focus is scheduled first.
6. For non-empty saved definitions, the existing `focus_first(DEFINITIONS_SCOPE)`
   Task remains in use, preserving the no-auto-row behavior and established
   first-editable-control focus.
7. `App::apply_action_outcome` maps the workspace Task's message type to
   `Message::Workspace`; `app.rs` performs no second draft construction.

The direct `ViewEvent::OpenAddAttribute` path converges on the same construction
method. It must not call `Event::Insert`, because that would produce an extra
row on subsequent updates if the opening code ran more than once. Construction
is the exact location of the one-time open invariant.

If pending inline-editor commit work precedes opening from the menu, preserve the
existing sequence:

`save_attribute Task -> successful state install -> name focus Task`.

Never replace the pending Task with the focus Task; chain the required work.

### Editing and blur

```text
Attribute name TextInput
  -> definitions_editor::Event::Name(index, value)
  -> view.rs .map(Event::Definition)
  -> route_event -> workspace::Message::Definition
  -> WorkspaceState::update_definitions
  -> State::update
  -> Outcome::None
```

On leaving the field, `observe_blur` emits the same local message type:

```text
blur observer
  -> Event::NameBlur(stable AttributeId)
  -> WorkspaceState::update_definitions
  -> State::update
  -> refresh_name_errors
```

The stable `name_key` continues to identify the row after reorder, removal, or a
delayed blur callback. No index-based blur identity should be introduced.

### Invalid Save

```text
Save
  -> Event::Save
  -> State::update
  -> mark every name touched + refresh inline errors
  -> Outcome::FocusName(first invalid name)
  -> workspace maps to operation::focus(definition_input_id(index))
  -> .chain(collect_blurs(DEFINITIONS_SCOPE))
  -> .map(Message::Definition)
  -> root Message::Workspace
```

The unchanged focus-and-blur Task ordering is important: focus the invalid
control, then deliver any resulting blur messages back to the same editor. The
draft remains installed and the project remains untouched.

### Valid Save and Cancel

```text
Save
  -> Outcome::Save(staged AttributeDefinitions, removed IDs)
  -> apply_definitions
  -> feedback "Attributes saved."
  -> close shell
  -> drop definitions_draft
  -> focus return to the opener
```

```text
Cancel/Escape
  -> Event::Cancel
  -> Outcome::Cancel
  -> feedback "Attribute changes cancelled."
  -> close shell
  -> drop definitions_draft without apply_definitions
  -> focus return to the opener
```

Closing must be a deliberate Task after state removal so actual Iced focus is
returned, not merely the visual `focused_target` value. For the primary path,
give the Edit menu button a stable Iced ID and return
`operation::focus(edit_menu_id)` after the modal is removed. If Add Attribute
buttons remain supported as independent entry controls, keep one minimal
`DefinitionOpener`/focus-return value in `WorkspaceState` and give their mutually
exclusive buttons a stable ID; otherwise the Edit menu remains the existing
fallback. This is not a new global focus manager.

Nested settings Escape is consumed first by the existing child branch in
`State::key_event`. It produces child cancel and parent-name focus, so it never
reaches the parent `Outcome::Cancel`.

## Module Layout

- `src/ui/components/stdwidget_attribute_editor.rs`
  - factor the existing inserted-`DraftRow` initialization into a local
    constructor;
  - conditionally append one row during `State::new` for an empty source;
  - expose a read-only opening-focus query;
  - preserve validation and return `FocusName` for an invalid Save's first name;
  - add focused state-unit tests.
- `src/app/workspace/definitions_editor.rs`
  - continue to own dialog open/save/cancel orchestration;
  - choose direct name focus for the automatic row, otherwise existing
    `focus_first`;
  - retain and route every Task/outcome;
  - return actual opener focus on close if implemented with stable control IDs.
- `src/app/workspace.rs`
  - preserve the same modal guard and opening route from menu actions;
  - no new sibling-to-sibling state path;
  - add only a minimal opener/focus-return value if required by the supported
    button entry.
- `src/ui/components/stdwidget_menu_bar/view.rs`
  - add a stable ID for the Edit menu button only if needed for actual close
    focus restoration.
- `src/view.rs`
  - route mappings remain unchanged unless the Add button requires a stable ID.
- `src/app/tests.rs` and the existing inline tests in
  `stdwidget_attribute_editor.rs`
  - add observable state, routing, and Task-count/focus regression tests.

No model, import, table, WBS, type-settings, or dependency-module redesign is
required.

## Incremental Plan

1. Refactor the duplicated `DraftRow` initialization into a private factory,
   without behavior change, and add a test that normal `Insert` still creates
   the expected empty Text row.
2. Make `State::new`/`with_locale` add exactly one factory-created row when the
   saved definitions snapshot is empty, select it, and expose opening focus
   index 0. Add component tests for empty/non-empty construction, untouched
   validation, valid Save, invalid Save, and Cancel.
3. Route the open-time focus in both workspace opening paths. Return the
   operation Task directly for the automatic row and retain `focus_first` for
   saved rows. Add an application test for mapped Task arrival and row count.
4. Preserve first-invalid focus on Save using `Outcome::FocusName`. Verify the
   draft remains present, project definitions remain unchanged, and the focus
   Task reaches root application routing.
5. Add actual opener focus restoration at close if the stable-ID implementation
   is accepted as the smallest portable way to satisfy the UX. Verify Save,
   Cancel, and Escape all use it.
6. Run focused and full verification, then perform native/browser keyboard and
   screen-reader manual checks.

## Risks

- **Blocker | `State::new` used for all editor openings**: inserting the automatic
  row outside the constructor could be bypassed by one opening route. Keep the
  rule in the component constructor and verify both open routes.
- **High | save/validation Task dropped**: `Outcome::FocusName` must be mapped
  through `WorkspaceState::update_definitions` and `App` to the root Task. A
  `Task::none()` replacement would leave focus on Save after an invalid submit.
- **High | saved data changed on open/Cancel**: writing a new saved definition
  to make an input visible would violate AC-1/2. The auto row must remain
  `id: None` in the draft snapshot.
- **High | extra row on existing projects**: the condition must inspect saved
  definitions, not draft emptiness and not a WBS's absence. A clone with one or
  more definitions must not add a row.
- **High | focus task before widget availability**: direct focus is returned
  from the update that installs the modal; it must not be dispatched from view
  or before state installation.
- **Medium | focus restoration differs from visual shell target**: setting
  `Menu(MenuId::Edit)` only updates shell navigation state. A stable Iced ID and
  returned operation are required to assert actual DOM/native control focus.
- **Medium | validation error mismatch**: `Save` must distinguish an invalid
  field from `Outcome::None` so the parent knows to move focus. Avoid changing
  unrelated type-specific validation presentation.
- **Medium | duplicate ID/name-key assumptions**: blur messages must continue to
  use `name_key`; focus IDs may remain index-based because they are generated
  by the current render and are used immediately after that state.
- **Low | test impact**: component tests that construct an empty definition set
  may now observe one row; update assertions to distinguish draft creation from
  saved definition persistence.

## Tests

Focused unit tests in `stdwidget_attribute_editor.rs`:

- empty `AttributeDefinitions` produces exactly one row with empty name, Text
  kind, existing Text defaults, `id: None`, `name_touched == false`, and no error;
- non-empty definitions produce exactly the saved row count and no new row;
- Save of an untouched automatic row is rejected, sets the inline empty-name
  error, and returns/requests focus for row 0;
- blur of the empty auto row shows `Attribute name cannot be empty.`;
- entering a valid name produces a `Save` outcome with exactly one Text
  definition and no removed IDs;
- Cancel emits `Outcome::Cancel` and leaves the original empty definitions
  unchanged;
- constructing a fresh state after cancellation creates a fresh row with a new
  draft `name_key`;
- normal Insert still inserts exactly one row with the same Text defaults.

Application/routing tests in `src/app/tests.rs`:

- opening an empty project through the menu and through the direct Add Attribute
  route installs one draft row and returns the expected focus Task;
- no saved definition exists until Save;
- Cancel and Escape close, clear `definitions_draft`, leave the project empty,
  report cancellation, and restore the opener focus target;
- reopening after Cancel produces one fresh untouched row;
- opening a saved project creates no extra row and uses the existing first-focus
  path;
- valid Save closes and persists one Text definition; invalid Save remains open
  and returns the focus/blur Task;
- background workspace events remain blocked and nested settings Escape remains
  child-only;
- returned Task units/mappings continue to reach `Message::Workspace`.

Verification commands:

- `cargo fmt --check`
- `cargo check`
- targeted attribute-editor/application tests
- `cargo test` (full suite when practical)
- native and WebAssembly/Trunk checks when supported
- manual native and browser checks from `ux.md`, including keyboard containment,
  visible focus/error after scroll, Cancel/Escape/reopen, and supported
  screen-reader announcements

No compilation, test, or accessibility pass is claimed by this architecture
artifact. Screen-reader verification remains explicitly pending.

## Decision

Use the existing definitions editor as the sole draft owner and make the
empty-row rule part of its state construction. Reuse the existing
`Outcome::FocusName`, local Events, validation, Save/Cancel orchestration, modal
scope, and Task mapping. Schedule the initial focus only after the modal state is
installed, and restore actual focus to the entry control on close.

Rejected alternatives:

- inserting a project-level saved placeholder on open (violates staging and
  cancel);
- sending `Event::Insert` from the workspace (couples open orchestration to a
  row-management event and risks duplicate insertion);
- creating a second `InitialDraft`/ViewModel wrapper (duplicates ownership with
  no needed behavior);
- focusing the first generic modal control (violates the required name focus);
- storing focus/visibility/errors in the view or parent shell (breaks
  component ownership);
- adding subscriptions, timers, or asynchronous completion state (the path is
  synchronous and requires no stale-response machinery).

## Handoff

This architecture is ready for software engineering and test-driven
implementation. Generate implementation tasks only in a separate task phase
after the architecture is approved.
