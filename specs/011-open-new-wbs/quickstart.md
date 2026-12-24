# Quickstart: Open a new WBS

## Automated

```powershell
cargo test --bin wbs-builder new_wbs
cargo test --bin wbs-builder
cargo check --target wasm32-unknown-unknown --bin wbs-builder
cargo doc --no-deps --document-private-items
cargo fmt --all -- --check
git diff --check
```

## Required scenarios

1. Startup File > New creates one hierarchy-1 root and no definitions.
2. New project is dirty and unassociated.
3. Clean populated project is replaced immediately.
4. Dirty project shows Save / Don't Save / Cancel.
5. Verified Save installs New.
6. Save cancellation, failure, stale completion, and Blob handoff preserve old
   project.
7. Don't Save asks the discard confirmation; Yes installs New; No/Escape
   preserves old project.
8. Valid inline draft commits before protection; invalid draft blocks New.
9. Other modal/import/file operations block New.
10. Open, Close, Save, Save As, Import, and window Close remain unchanged.

## Manual focus

Use one native target and one browser to verify dialog visibility, initial
focus, keyboard cycling, Escape, File-menu focus restoration, successful
Add-attribute focus, screen-reader labels, 1280 x 720 layout, picker
cancellation/failure, FSA, Blob handoff, and console errors.
