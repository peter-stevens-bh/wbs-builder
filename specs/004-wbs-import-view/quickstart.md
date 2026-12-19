# WBS Import and Hierarchical View Validation Guide

## Prerequisites

- Rust 2024 toolchain
- `wasm32-unknown-unknown` target
- Trunk 0.22.2
- Node.js 24 LTS
- A valid legacy `.xls` file with one worksheet and three columns

## Run Locally

```powershell
trunk serve --locked --address 127.0.0.1 --port 8080
```

Open `http://127.0.0.1:8080`.

## Automated Validation

```powershell
cargo fmt --all -- --check
cargo test --locked
cargo check --locked --target wasm32-unknown-unknown
cargo clippy --locked --all-targets
node --test web\bootstrap.test.js
trunk build --release --locked
```

## Valid Import Smoke Test

Use a worksheet with:

| Hierarchy Code | Abstract | Description |
|---|---|---|
| 1 | Project | Root package |
| 1.1 | Planning | Planning work |
| 1.1.1 | Schedule | Multi-line schedule detail |
| 1.2 | Delivery | Delivery work |

Expected:

- The import completes without a partial-data warning.
- Code `1` is the root.
- Code `1.1` and `1.2` are direct children of `1`.
- Code `1.1.1` is a child of `1.1`.
- Every box shows its hierarchy code and abstract.
- Every child has a visible connector line to its parent.

## Invalid Import Smoke Tests

Verify each case produces no partial import and a clear correction message:

- A workbook with two worksheets
- A workbook missing a required column
- A row with malformed code `1..2`
- A hierarchy code `1.2.3` with parent `1.2` missing
- Duplicate code `1.1`
- A workbook with no code `1`
- An unreadable or corrupted `.xls`
- A file that is not `.xls`
