# Human Review: File name above menu bar

Feature branch: `013-file-name-above-menu`

Automated implementation is complete. Human review is pending.

## Implementation

- [native_file.rs](C:/Users/stevpet/Documents/Workspaces/wbs-builder/src/app/workspace/native_file.rs)
  — derives a display stem only from the verified file association and adds
  unit coverage for extension removal and preservation behavior.
- [stdwidget_menu_bar.rs](C:/Users/stevpet/Documents/Workspaces/wbs-builder/src/ui/components/stdwidget_menu_bar.rs)
  — passes the document-name row offset into menu overlay positioning.
- [view.rs](C:/Users/stevpet/Documents/Workspaces/wbs-builder/src/ui/components/stdwidget_menu_bar/view.rs)
  — adds the document-row offset to the menu overlay top position and covers
  the calculation with a unit test.
- [view/mod.rs](C:/Users/stevpet/Documents/Workspaces/wbs-builder/src/view/mod.rs)
  — renders the centered, clipped, tooltip-enabled, non-focusable document-name
  row and adds state/layout/interaction coverage.

## Documentation / artifacts

- [013-file-name-above-menu.md](C:/Users/stevpet/Documents/Workspaces/wbs-builder/featurespecs/013-file-name-above-menu.md)
  — records the approved scope, acceptance criteria, UX, and architecture.

## Automated checks

- Focused tests: passed.
- Library tests: 124 passed.
- Binary tests: 270 passed.
- Integration tests: 2 passed.
- Native check: passed.
- WASM check: passed.
- Rustdoc: passed.
- Formatting: passed.
- `git diff --check`: passed.
- Clippy baseline: completed; existing unrelated warnings remain.

## Diff

```powershell
git --no-pager diff -- featurespecs/013-file-name-above-menu.md src/app/workspace/native_file.rs src/ui/components/stdwidget_menu_bar.rs src/ui/components/stdwidget_menu_bar/view.rs src/view/mod.rs
```

Human review is pending.
