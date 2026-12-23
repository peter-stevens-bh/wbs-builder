# Quickstart: validate Text settings dialog

## Prerequisites

- Rust 2024 toolchain
- `wasm32-unknown-unknown` target

## Automated checks

```powershell
cargo test --bin wbs-builder stdwidget_text_settings
cargo test --bin wbs-builder stdwidget_attribute_editor
cargo test --bin wbs-builder
cargo check --target wasm32-unknown-unknown
cargo doc --no-deps --document-private-items
cargo fmt --all -- --check
```

## User scenario: valid settings

1. Start from a project containing a Text attribute.
2. Open **Edit > Attributes**.
3. Activate Edit on its row, or select the Text row and press F3.
4. Confirm Minimum and Maximum match the existing definition.
5. Enter `3` and `5`.
6. Select Save.
7. Confirm the child closes and the parent remains open.
8. Select parent Save.
9. Confirm the saved definition contains minimum 3 and maximum 5 and has no
   default value.

## User scenario: invalid length

1. Reopen Text settings.
2. Enter `bad` in Minimum and leave the field.
3. Confirm an actionable error appears below Minimum.
4. Select Save.
5. Confirm the child remains open and no parent row change is staged.
6. Correct Minimum and Save.
7. Enter `161` in either length field and confirm it is rejected.

## User scenario: invalid relationship

1. Enter Minimum `5` and Maximum `3`; blur or Save.
2. Confirm the range relationship is rejected.
3. Correct Minimum to `3` and Maximum to `5`.
4. Save successfully.

## User scenario: cancellation

1. Open Text settings and change both fields.
2. Select Cancel, or press Escape.
3. Confirm the child closes and reopening shows the pre-open values.
4. Confirm the parent draft and persisted definitions are unchanged.

## Manual verification

On native and browser targets at 1280x720 or larger:

- verify initial focus and focus cycling;
- verify Save/Cancel pointer and keyboard activation;
- verify modal containment while the child is open;
- verify red border plus visible error text;
- verify long error values remain readable and actions remain visible;
- verify help text behavior is consistent with the approved help classification.

## Existing value safety

When a legacy Text definition has a configured default, save the parent
definitions and confirm the definition default is cleared while existing
work-package values remain unchanged. Add a new work package and confirm the
Text value starts blank.

## Verification record

- Formatting: `cargo fmt --all -- --check` passed after applying rustfmt.
- Automated application suite: `cargo test --bin wbs-builder` passed with 210 tests.
- WebAssembly: `cargo check --target wasm32-unknown-unknown` passed.
- Rustdoc: `cargo doc --no-deps --document-private-items` passed with warnings
  denied.
- Native interactive verification: the user reported checking all quickstart
  scenarios, including focus, modality, keyboard, overflow, and readability,
  with no issues.
- Browser interactive verification: the user reported checking all quickstart
  scenarios, including focus, modality, keyboard, overflow, and readability,
  with no issues.
- Evidence status: user-reported on 2026-12-23; this run did not independently
  witness the manual sessions.
