# Quickstart: drag/drop workpackage

## Automated

```powershell
cargo test reparent
cargo test drag
cargo test
cargo check --target wasm32-unknown-unknown
cargo fmt --all -- --check
git diff --check
```

## Required scenarios

1. Pointer move to root and valid non-root target.
2. Whole subtree remains contiguous.
3. Self, descendant, root-source, current-parent, outside, and stale target
   reject without mutation.
4. Valid inline edit commits atomically; invalid edit blocks.
5. Cancel/Escape/focus loss restores selection and draft.
6. Keyboard grip pickup, Up/Down target, Enter drop, Escape/Tab cancel.
7. Structural move remains after undo; remapped cell edit can undo.
8. JSON/XML/YAML reopen preserves IDs, values, hierarchy, and dirty result.

## Manual

Verify native and one representative browser at 1280 x 720 or larger:
grip hit area, cursor state, target feedback, source/subtree visual, keyboard
focus, screen-reader labels, scrolling near edges, menu/modal isolation, and
console/runtime errors.
