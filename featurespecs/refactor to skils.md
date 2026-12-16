Target: App handles window controls and delegates to a workspace; components own their UI state and expose their own traits. The shared project owns the WBS and undo history.

1. **Done — establish boundaries.** Define component traits, dependency injection, and semantic outcomes. Check identifier contracts against the constitution; work packages currently use hierarchy codes rather than UUID-backed IDs.

2. **Done — extract the workspace.** Move project coordination and cross-component workflows out of App, retaining modal and import safeguards.

3. **Done — extract the menu bar.** Give it its own state, message enum, view and update; map messages to the workspace. Preserve keyboard navigation and focus.

4. **Done — extract the value editor and table.** Move editing state and behavior to their respective components. Keep commits, validation and undo coordinated through the project; preserve resize, selection and insertion behavior.

5. **Done — complete the definitions editor boundary.** Keep its existing draft and outcomes, but move its remaining controller behavior out of App. Preserve atomic saves and cancellation.

6. **Done — route events and tasks.** Explicitly delegate updates and map child tasks at every boundary. Review currently discarded tasks and preserve native and browser import completion paths.

7. **Done — verification closed with limitations.** Run focused tests after each extraction; finish with formatting, full tests, Clippy, and a WebAssembly build. Exercise focus, keyboard, dialogs, undo, resizing and import on native and browser where possible.

Each step should leave the app usable without intentional UI changes.

## Step 1: boundaries

- The composition root constructs the shared project and injects it into App.
  The future workspace owns that project; components receive only the access
  they need and do not own separate copies of the WBS or undo history.
- The definitions editor handles its local events through `DefinitionsEditor`
  and returns its existing `Outcome`: focus, save, cancel, or no action. The
  workspace will apply save outcomes through the project and coordinate other
  components.
- The table exposes its existing state operations through `WbsTable`. Selection,
  editing and insertion workflows remain in App until their planned extraction.
- The existing `MenuBar` and `Project` traits remain the starting interfaces.
  Later component traits should be defined against actual local messages and
  behavior as each component is extracted, rather than as unused placeholders.
- Views map local messages into their parent; stateful component updates are
  explicitly delegated, and returned tasks are mapped through each boundary.
  Cross-component actions use semantic outcomes at the shared owner.

### Identifier constraint

`AttributeId` and `WorkPackageId` are distinct UUID-backed types.
`HierarchyCode` remains mutable ordering and import data; internal tree and
undo operations still use it, but workspace-facing table and tree messages use
stable IDs. Step 1 did not change identity; the migration was made in step 2.

### Work-package identity lifecycle

- Each work package in a newly constructed or successfully imported WBS gets a
  distinct UUID-backed `WorkPackageId`. Reimport creates a new set of IDs, as
  importing already replaces the WBS and clears selection and undo history.
- Cloning a WBS for transactional edits preserves IDs. Inserting a parent or
  child allocates an ID only for the new package; existing packages retain their
  IDs even when their hierarchy codes change. Undo must continue to affect the
  same package after insertion.
- A failed import or edit preserves the existing WBS and IDs. An event carrying
  an ID from a replaced WBS must never act on a different package with the same
  hierarchy code; it must report that the package is unavailable.
- Hierarchy codes remain user-visible ordering and import data, not stable
  identity. No workbook schema or import matching semantics change.
- `WorkPackage` now exposes `id()` rather than `hierarchy_code()`; concrete
  `WorkPackageData` retains a hierarchy-code accessor. Trait consumers using
  the old method must migrate.

## Step 2: workspace extraction

- The workspace owns the injected project, editor drafts, import state, and
  table and shell state. Definition application, import reconciliation, saving
  values, tree insertion, and undo are delegated through its trait.
- Workspace-local messages now dispatch definition, table, tree and value-editor
  events. Returned tasks are mapped back through the App boundary. The workspace
  also owns the existing editor, table and definition workflows, modal and
  keyboard coordination, pointer tracking, and import orchestration. Native
  import completion and browser polling return through workspace messages.
- The shell view reads workspace state rather than reaching into App.
- The shell maps workspace events into the workspace message variant; native
  window actions remain in App. App's implementation is consolidated in its
  defining file, with menu and keyboard behavior delegated to the workspace.
- The workspace owns modal decisions, including whether window messages are
  permitted; App delegates keyboard outcomes and performs window operations.
- `WorkPackageId` lifecycle is implemented and tested. Tree and table messages
  use stable IDs, and package-editor input uses `AttributeId`; stale package
  and attribute events report an error rather than editing replacements.
  Existing undo history continues to remap hierarchy codes.
- Workspace update is exposed through its trait, with returned tasks mapped
  into App messages. Subscription and modal decisions belong to the workspace.
- Remaining component extraction, message routing review and interactive
  validation are tracked in steps 3–7.

## Step 3: menu bar extraction

- The menu component owns its open-menu and focus state, local messages, view
  and reducer. It receives a narrow context for workspace-owned modal and view
  state; the workspace retains command validation and cross-component work.
- The bar and dropdown emit menu messages mapped into shell events. App
  delegates these to the workspace trait, which invokes the menu update after
  its safeguards and returns window-control outcomes to App.
- Existing keyboard, modal and browser focus coordination is preserved.
  Further event and task routing review and interactive verification remain in
  steps 6 and 7.

## Step 4: value editor and table extraction

- The value editor owns its draft, local input messages and draft undo; it
  emits save, cancel and error outcomes for the workspace to coordinate.
- The table component owns column sizing, pointer and resize state, selection
  and its context menu. Its update handles local dismissal and emits outcomes
  for operations requiring the workspace or project.
- The workspace still coordinates validation, commits, project undo,
  insertion, focus and modal safeguards. Further task-routing review and
  interactive verification remain in steps 6 and 7.

## Step 5: definitions editor boundary

- The definitions editor interprets its own keyboard shortcuts, including
  removal-confirmation keys, and determines which captured shortcuts must be
  forwarded. The workspace delegates keys and local events through its trait.
- Both opening paths share draft initialization. The workspace applies save
  outcomes through the project and reports rejected saves back to the draft;
  cancellation discards the draft without changing project data.
- Modal coordination and focus tasks remain with the workspace. A broader
  event and task-routing review and interactive verification remain in steps
  6 and 7.

## Step 6: event and task routing

- Menu, definitions, table, tree and value-editor events are mapped into shell
  events and explicitly delegated by App to the workspace and relevant
  component. Components return synchronous outcomes; workspace tasks are
  mapped into App messages.
- Selection and save tasks are retained when subsequent editor updates or
  focus operations are required rather than being discarded.
- Native file selection returns `ImportSelected` through the workspace task;
  browser callbacks are consumed by `PollImport`. Both use the same import
  result handler. Browser interaction still needs manual verification in
  step 7.

## Step 7: verification

- Formatting, all 155 Rust tests, strict native and WebAssembly Clippy,
  native and WebAssembly builds, and all four browser bootstrap tests passed.
- The locked Trunk release build succeeded after the missing `wasm-bindgen`
  tool was downloaded. The resulting isolated bundle was served locally and
  returned HTTP 200; rendering and browser interactions remain unverified.
- The native app launched and displayed its initial workspace. The File menu
  opened and Escape closed it. Subsequent import and dialog clicks did not
  visibly complete through the UI automation, so they are not counted as
  successful interactive tests.
- The spec was closed with native and browser focus, keyboard, dialogs, undo,
  resizing and import still requiring interactive verification. Automated tests
  cover related behavior but do not establish that real UI interactions work.
