Target: App handles window controls and delegates to a workspace; components own their UI state and expose their own traits. The shared project owns the WBS and undo history.

1. **Done — establish boundaries.** Define component traits, dependency injection, and semantic outcomes. Check identifier contracts against the constitution; work packages currently use hierarchy codes rather than UUID-backed IDs.

2. **In progress — extract the workspace.** Move project coordination and cross-component workflows out of App, retaining modal and import safeguards.

3. Extract the menu bar. Give it its own state, message enum, view and update; map messages to the workspace. Preserve keyboard navigation and focus.

4. Extract the value editor and table. Move editing state and behavior to their respective components. Keep commits, validation and undo coordinated through the project; preserve resize, selection and insertion behavior.

5. Complete the definitions editor boundary. Keep its existing draft and outcomes, but move its remaining controller behavior out of App. Preserve atomic saves and cancellation.

6. Route events and tasks. Explicitly delegate updates and map child tasks at every boundary. Review currently discarded tasks and preserve native and browser import completion paths.

7. Verify each slice. Run focused tests after each extraction; finish with formatting, full tests, Clippy, and a WebAssembly build. Exercise focus, keyboard, dialogs, undo, resizing and import on native and browser where possible.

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

`AttributeId` is UUID-backed. Work-package operations currently address packages
by `HierarchyCode`, which can change during insertion and is not UUID-backed.
The existing `WorkPackage` trait exposes this code, and table messages use it
to identify packages. This needs resolution before exposing work-package
identifiers through new component trait contracts. A stable, distinct
UUID-backed work-package ID is the constitution-compatible direction; its
lifecycle across import, insertion, and undo must be specified and tested
before migration. Step 1 does not change existing identity or import behavior.

## Step 2: workspace extraction progress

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
- Remaining: reduce App's modal guard and shell coupling, and settle the
  workspace update trait contract without exposing hierarchy codes as entity
  identifiers. Do not mark this step complete until those boundaries are in
  place.
