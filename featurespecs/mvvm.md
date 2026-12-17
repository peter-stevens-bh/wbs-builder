# Iced Elm/MVVM architecture plan

## Findings

- **Medium:** [WorkspaceState](../src/app/workspace.rs) coordinates many
  features, with its implementation spread across several files.
- **Medium:** Components depend on [view.rs](../src/view.rs) for styles and,
  in some cases, widget construction.
- **Medium:** Workbook parsing runs during the workspace update path in
  [import.rs](../src/app/workspace/import.rs); large files may block interaction.
- **Investigate:** Browser picker cancellation and callback lifetime need
  verification; [bootstrap.js](../web/bootstrap.js) handles selection through
  `onchange`.
- **Already aligned:** The domain model has no direct Iced dependency, and
  child messages are explicitly routed. The project uses Iced 0.14.

## Target

```text
App - window lifecycle and root routing
+-- Workspace - shared project and cross-feature coordination
    +-- Menu bar
    +-- WBS table / tree
    +-- Definitions editor
    +-- Value editor
    +-- Import - explicit platform effects
```

Each feature owns its local state and messages. The workspace owns shared
project changes and coordinates outcomes. Keep synchronous outcomes where a
task is unnecessary; do not introduce a ViewModel for every widget.

## Incremental plan

1. **Done - establish the baseline.** Inventory state, subscriptions and
   effects; run existing tests. Record the still-unverified native and browser
   interactions.

2. **Done - remove reverse view dependencies.** Move shared styling to a neutral
   UI module and put menu/table-specific view construction with its component.
   **Before -> after:** component -> root view -> component; component ->
   shared styles. Verify rendering, focus and existing component tests.

3. **Done - consolidate feature boundaries one at a time.** Start with the
   menu, then definitions editor, value editor and table. Keep each feature's state,
   messages, update and view together; leave project commits and sibling
   coordination in the workspace.
   **Before -> after:** workspace helper handles local behavior -> component
   handles it and returns an outcome. Run focused tests after each extraction;
   preserve keyboard, modal and undo behavior.

4. **Done - clarify workspace routing.** Reduce
   [workspace.rs](../src/app/workspace.rs) to delegation and cross-feature
   decisions. Preserve `Element::map` and `Task::map` at every boundary.
   **Before -> after:** mixed local and cross-feature branches -> explicit child
   update followed by outcome handling. Test focus tasks, stale IDs, atomic
   saves and modal guards.

5. **In progress - isolate import effects.** Keep native and browser adapters separate, route
   completion and errors as messages, and investigate non-blocking parsing and
   picker cancellation. Preserve existing behavior unless a demonstrated defect
   requires a change. Test success, failure, cancellation and stale completions
   on both platforms.

6. **Verify and close.** Run formatting, tests, native and WebAssembly
   Clippy/builds, then exercise focus, dialogs, undo, resizing and import where
   possible. Record any remaining interactive limitations.

**Migration risks:** dropped tasks, changed focus or widget state, asynchronous
races, subscription identity and browser callback lifetime.

## Step 1: baseline

### State and ownership

| Owner | State and responsibility |
| --- | --- |
| [App](../src/app.rs) | Workspace, first-frame readiness and Windows window ID/maximized state. |
| [WorkspaceState](../src/app/workspace.rs) | Shell, project, optional definitions draft, value editor, table state, import status/errors and focus synchronization. Coordinates saves, undo, insertion and modal guards. |
| [ProjectState](../src/app/project.rs) | Optional WBS, attribute definitions and committed edit history. The WBS also stores its own definitions. |
| [Menu state](../src/ui/components/stdwidget_menu_bar.rs) | Open menu and focused target; the enclosing [ShellState](../src/ui/mod.rs) tracks dialogs and view mode. |
| [Definitions editor](../src/ui/components/stdwidget_attribute_editor.rs) | Draft rows, selection, drag/removal state and validation errors. |
| [Value editor](../src/ui/components/stdwidget_value_editor.rs) | Optional edit draft and draft undo. |
| [WBS table](../src/ui/components/stdwidget_wbs_table.rs) | Column widths, selection, context menu, cursor and resize state. |

### Messages, views and updates

- [view.rs](../src/view.rs) constructs the shell and maps menu, table, tree and
  editor events into `view::Event`. `route_event` routes workspace events to
  `app::Message::Workspace`; menu and window events go through `Message::View`.
- `App::update` delegates workspace messages and maps returned tasks.
  `WorkspaceState::update` enforces modal guards, delegates component events
  and coordinates cross-feature outcomes. For example, a table cell event maps
  through `view::Event::Table` and `workspace::Message::Table`, then table and
  value-editor updates; focus tasks are retained through the parent.
- At baseline, component view structs depended on root-view styles; menu
  widget construction and the WBS table model were also under the root view.
  Their new locations are recorded in step 2. Domain models do not directly
  depend on Iced.

### Subscriptions and effects

- [App::subscription](../src/app.rs) batches event listeners, conditional
  captured-key listeners, a 100 ms import poll, browser undo and first-frame
  notifications. Focus, window operations and some component outcomes return
  Iced tasks; browser focus/editor state is synchronized through the startup
  adapter.
- Native import uses a task for the file picker and read; browser import uses
  callbacks stored for polling. Both process the result through
  [import.rs](../src/app/workspace/import.rs), where parsing currently occurs during
  update. Import status prevents a second request while reading.
- [startup.rs](../src/startup.rs) forgets the browser picker closures, and
  [bootstrap.js](../web/bootstrap.js) handles selection via `onchange`.
  Callback lifetime and cancellation behavior require investigation; no
  browser cancellation outcome was verified in this step.

### Verification

- `cargo fmt --all -- --check`: passed.
- `cargo test --locked`: passed, 155 tests (48 library, 105 application,
  2 integration; no doc tests).
- `node --test web\bootstrap.test.js`: passed, 4 tests.
- No new interactive checks were run. The prior
  [verification record](./refactor%20to%20skils.md) confirms only native
  startup, opening the File menu and closing it with Escape; native and browser
  focus, keyboard, dialogs, undo, resizing and import remain incompletely
  verified. Automated tests do not establish end-to-end UI behavior.

## Step 2: reverse view dependencies

- Shared colors and styles now live in [ui/style.rs](../src/ui/style.rs).
  Menu construction moved under the
  [menu component](../src/ui/components/stdwidget_menu_bar/view.rs), and the
  WBS table model moved under the
  [table component](../src/ui/components/stdwidget_wbs_table/model.rs).
  Component modules no longer depend on `crate::view`.
- Existing view composition and message routing are unchanged. Table model
  tests moved with their implementation; existing style, focus, menu and table
  tests remain in place.
- `cargo fmt --all -- --check`, `cargo test --locked` (155 tests), strict native
  and WebAssembly Clippy, and native and WebAssembly builds passed.
- The native app launched and rendered its initial workspace. An automated menu
  click did not visibly open the menu, so interactive menu/focus and table
  rendering remain unverified; browser rendering was not rechecked. The
  automated focus and style tests do not replace those checks.

## Step 3: feature boundaries

- **Menu:** Moved its reducer and trait into the menu component and delegated
  keyboard interpretation to it. The workspace still handles cross-feature
  commands and window outcomes. Thirteen focused menu tests passed.
- **Definitions editor:** Its state, events, keyboard interpretation, update
  and view were already local. The workspace retains save, focus and modal
  coordination. Nineteen definition-related and nine component tests passed;
  no additional extraction was needed.
- **Value editor:** Keyboard interpretation now returns local actions; the
  workspace still performs commits and coordinates cell or widget focus.
  Twenty-one editor-related tests and the cell-tab regression passed.
- **WBS table:** Escape is interpreted and the context menu dismissed through
  the table component; project edits and modal checks remain in the workspace.
  Fifteen table-related tests and the context-menu regression passed.
- Final validation: formatting, 159 Rust tests, strict native and WebAssembly
  Clippy, and the WebAssembly build passed. Interactive native and browser
  verification remains outstanding, as recorded in step 2.

## Step 4: workspace routing

- The value editor canonicalizes its own locale-aware drafts. The workspace
  translates those drafts into UI-independent project edits, then delegates
  saving, atomic insertion and committed undo to
  [ProjectState](../src/app/project.rs). It retains selection, draft-undo and
  cross-feature coordination. A failed insertion still leaves the WBS and
  history unchanged.
- Table input, toggle and choice outcomes now share one workspace coordination
  path. A table event maps through `view::Event::Table` and
  `workspace::Message::Table`, reaches the table update, and then routes its
  outcome to the value editor; focus and save tasks remain chained and mapped
  back through `App::update`. Modal guards and stale-ID checks remain in place.
- Existing tests cover atomic saves, insertion, undo, stale events and modal
  dispatch. Added task-unit assertions for successful toggle and choice saves
  and for a rejected cell switch; these verify that focus operations reach the
  app, not that focus is visually correct.
- `cargo fmt --all -- --check`, `cargo test --locked` (159 tests), strict native
  and WebAssembly Clippy, and native and WebAssembly builds passed. No new
  interactive verification was performed; the limitations in step 2 remain.

## Step 5: import effects (in progress)

- [ImportState](../src/app/workspace/import.rs) owns import status, errors and
  request identity. Native picker tasks and browser callbacks return identified
  completions; stale or duplicate completions cannot replace a newer project.
  The workspace installs successful imports and coordinates table and editor
  state. Completion messages are not dropped by the definitions-modal guard.
- The browser picker now reports the file input's `cancel` event, clears its
  handlers after completion and retains Rust callbacks only until the result is
  polled. JavaScript guards against late reader callbacks. Cancellation remains
  an error message, matching the native behavior. A browser that does not emit
  the file input's `cancel` event may leave the import in progress.
- Workbook parsing still runs in the update path on both platforms. Native
  file selection and reading use `spawn_blocking`, but the parsed WBS contains
  `tree-struct` nodes with `NonNull` parent pointers, so moving the finished
  tree between threads is not a straightforward `Send` task. A future change
  could parse into a transferable intermediate representation before building
  the tree on the UI thread; browser workers would require a separate adapter.
  Neither approach was implemented or benchmarked here.
- Formatting, `cargo test --locked` (161 tests), strict native and WebAssembly
  Clippy, the WebAssembly build, and eight Node bootstrap tests passed. The
  Node tests simulate picker events and late callbacks; they do not execute the
  compiled WebAssembly or a real browser file dialog. Native and browser
  interactive success, cancellation and repeated-import checks remain open, so
  this step remains in progress.
