# Quickstart: native WBS persistence

## Automated checks

```powershell
cargo test --bin wbs-builder persistence
cargo test --bin wbs-builder
cargo check --target wasm32-unknown-unknown
cargo doc --no-deps --document-private-items
cargo fmt --all -- --check
```

## Round trips

For JSON, XML, YAML, and YML:

1. Create/open a populated WBS.
2. Save As.
3. Open the saved file.
4. Verify IDs, hierarchy order, definitions, settings, defaults, visibility,
   and values.
5. Repeat with an empty WBS.

## Atomic failure

For each format, test unsupported version, duplicate package ID, duplicate
definition ID, invalid hierarchy, missing reference, invalid value, malformed
syntax, and read failure. Verify current project state is unchanged.

## Unsaved WBS

Verify:

1. Cancel keeps current data.
2. Don't Save continues Open.
3. Save then cancel Save As stops Open.
4. Successful Save then Stop After Saving keeps current data.
5. Successful Save then Continue Opening replaces data.

## Platform checks

Native: Open, Save, Save As, path association, overwrite, write failure, and
picker cancellation.

Browser: file input Open, `.yaml`/`.yml`, download fallback, File System Access
API where available, cancellation, and console/runtime errors.
