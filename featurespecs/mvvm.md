# Iced Elm/MVVM architecture plan

## Findings

- **Medium:** [WorkspaceState](../src/app/workspace.rs) coordinates many
  features, with its implementation spread across several files.
- **Medium:** Components depend on [view.rs](../src/view.rs) for styles and,
  in some cases, widget construction.
- **Medium:** Workbook parsing runs during the workspace update path in
  [platform.rs](../src/app/platform.rs); large files may block interaction.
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

2. **Remove reverse view dependencies.** Move shared styling to a neutral UI
   module and put menu/table-specific view construction with its component.
   **Before -> after:** component -> root view -> component; component ->
   shared styles. Verify rendering, focus and existing component tests.

3. **Consolidate feature boundaries one at a time.** Start with the menu, then
   definitions editor, value editor and table. Keep each feature's state,
   messages, update and view together; leave project commits and sibling
   coordination in the workspace.
   **Before -> after:** workspace helper handles local behavior -> component
   handles it and returns an outcome. Run focused tests after each extraction;
   preserve keyboard, modal and undo behavior.

4. **Clarify workspace routing.** Reduce
   [workspace.rs](../src/app/workspace.rs) to delegation and cross-feature
   decisions. Preserve `Element::map` and `Task::map` at every boundary.
   **Before -> after:** mixed local and cross-feature branches -> explicit child
   update followed by outcome handling. Test focus tasks, stale IDs, atomic
   saves and modal guards.

5. **Isolate import effects.** Keep native and browser adapters separate, route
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
- Components expose local messages/events and outcomes. Their views are separate
  view structs; the menu delegates widget construction back to
  [view/menu.rs](../src/view/menu.rs). Components also import styles from the
  root view, and the WBS table uses [view/wbs_table.rs](../src/view/wbs_table.rs)
  for its model. Domain models do not directly depend on Iced.

### Subscriptions and effects

- [App::subscription](../src/app.rs) batches event listeners, conditional
  captured-key listeners, a 100 ms import poll, browser undo and first-frame
  notifications. Focus, window operations and some component outcomes return
  Iced tasks; browser focus/editor state is synchronized through the startup
  adapter.
- Native import uses a task for the file picker and read; browser import uses
  callbacks stored for polling. Both process the result through
  [platform.rs](../src/app/platform.rs), where parsing currently occurs during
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
