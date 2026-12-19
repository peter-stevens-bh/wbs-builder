# Quickstart: Common Table Component

## Prerequisites

- Rust 2024 toolchain
- Locked dependencies available in the repository
- `wasm32-unknown-unknown` target
- Trunk 0.22.2

## Validate the Component

```powershell
cargo fmt --all -- --check
cargo test --locked
cargo check --locked --target wasm32-unknown-unknown
cargo clippy --locked --all-targets -- -D warnings
trunk build --locked
```

## Verify Existing WBS Workflows

1. Import a workbook through **File > Import**.
2. Confirm the hierarchy-code column remains read-only.
3. Click an attribute cell and verify the caret follows the click position.
4. Commit by clicking another cell or pressing Enter.
5. Cancel an edit with Escape.
6. Use **Edit > Undo** or Ctrl+Z for a committed edit.
7. Drag each visible separator and verify minimum-width clamping.
8. Scroll horizontally and repeat separator hit-testing.
9. Right-click a root and non-root row and run both context actions.
10. Confirm the table and tree refresh and the inserted node is selected.

## Verify Component Reuse

1. Assemble a non-WBS table using the common component contract.
2. Supply only column definitions, generic rows, widths, and callbacks.
3. Confirm no table-specific border, separator, cursor, or base-size styling is required at the call site.
4. Confirm the second table receives centralized style changes with no local override.
