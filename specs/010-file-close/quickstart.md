# Quickstart: File Close validation

## Automated

```powershell
cargo test --bin wbs-builder file_close
cargo test --bin wbs-builder
cargo check --target wasm32-unknown-unknown --bin wbs-builder
cargo doc --no-deps --document-private-items
cargo fmt --all -- --check
git diff --check
```

## Required scenarios

1. Empty project: Close is a no-op.
2. Clean populated project: Close clears immediately.
3. Dirty project: Save / Don't Save / Cancel appears before mutation.
4. Save: verified save clears automatically.
5. Save cancellation, failure, and Blob handoff: project remains available.
6. Don't Save: discard confirmation appears.
7. Yes: project clears.
8. No and Escape: project remains unchanged.
9. Invalid inline draft: Close is blocked and validation remains visible.
10. Another modal or active file operation: Close is unavailable/no-op.
11. Stale save/open completion cannot clear or resurrect state.

## Manual platform checks

Native: picker cancellation/failure, atomic close, focus and keyboard behavior.

Browser: File System Access verified save, Blob handoff, Save As validation,
Escape/focus, screen-reader announcement, and console errors.
