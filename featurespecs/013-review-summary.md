# Human Review: File name above menu bar

Feature branch: `013-file-name-above-menu`

Automated implementation is complete. Human review is pending.

## Implementation

### [native_file.rs](../src/app/workspace/native_file.rs)

- **Changed:** Adds verified-association display-stem extraction and unit
  coverage for final-extension removal and preservation behavior.
- **Unchanged:** Open/Save request guards, association ownership, dirty state,
  failure/cancellation handling, and Blob handoff semantics remain unchanged.

### [stdwidget_menu_bar.rs](../src/ui/components/stdwidget_menu_bar.rs)

- **Changed:** Passes the optional document-name row offset into menu-overlay
  positioning.
- **Unchanged:** Menu commands, focus targets, enabled state, and bar view
  behavior remain unchanged.

### [stdwidget_menu_bar/view.rs](../src/ui/components/stdwidget_menu_bar/view.rs)

- **Changed:** Adds the preceding-row height to the menu overlay top position
  and unit-tests 0/24 px offset cases.
- **Unchanged:** Existing 40/64 px menu-row dimensions, open-menu positioning
  within that row, commands, and dismiss behavior remain unchanged.

### [view/mod.rs](../src/view/mod.rs)

- **Changed:** Adds the centered 24 px document-name row, `Unsaved`/filename
  derivation, clipping, pointer tooltip, and UI layout tests.
- **Unchanged:** Native/browser title text, menu contents, workspace body,
  overlays, event routing, keyboard activation, drag behavior, and window
  controls remain unchanged.

## Documentation / artifacts

### [013-file-name-above-menu.md](./013-file-name-above-menu.md)

- **Changed:** Records approved filename, placement, truncation, accessibility,
  UX, and architecture behavior.
- **Unchanged:** The feature remains lightweight and creates no persistence,
  schema, or asynchronous workflow contract.

## Automated checks

- Focused tests: passed.
- Library tests: 124 passed.
- Binary tests: 270 passed.
- Integration tests: 2 passed.
- Native and WASM checks: passed.
- Rustdoc: passed.
- Formatting and `git diff --check`: passed.
- Clippy baseline: completed; existing unrelated warnings remain.

## Diff

```powershell
git --no-pager diff -- featurespecs/013-file-name-above-menu.md src/app/workspace/native_file.rs src/ui/components/stdwidget_menu_bar.rs src/ui/components/stdwidget_menu_bar/view.rs src/view/mod.rs
```

Human review is pending.
