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
3. Select the Text row and activate Edit or press F3.
4. Confirm Minimum, Maximum, and Default match the existing definition.
5. Enter `3`, `5`, and `Good`.
6. Select Save.
7. Confirm the child closes and the parent remains open.
8. Select parent Save.
9. Confirm the saved definition contains minimum 3, maximum 5, and default
   `Good`.

## User scenario: invalid length

1. Reopen Text settings.
2. Enter `bad` in Minimum and leave the field.
3. Confirm an actionable error appears below Minimum.
4. Select Save.
5. Confirm the child remains open and no parent row change is staged.
6. Correct Minimum and Save.

## User scenario: invalid relationship/default

1. Enter Minimum `5` and Maximum `3`; blur or Save.
2. Confirm the range relationship is rejected.
3. Enter Minimum `3`, Maximum `5`, and Default `x`.
4. Confirm the Default error identifies the minimum-length violation.
5. Enter `Good` and Save successfully.

## User scenario: cancellation

1. Open Text settings and change all fields.
2. Select Cancel, or press Escape.
3. Confirm the child closes and reopening shows the pre-open values.
4. Confirm the parent draft and persisted definitions are unchanged.

## Manual verification

On native and browser targets at 1280x720 or larger:

- verify initial focus and focus cycling;
- verify Save/Cancel pointer and keyboard activation;
- verify modal containment while the child is open;
- verify red border plus visible error text;
- verify long error/default values remain readable and actions remain visible;
- verify help text behavior is consistent with the approved help classification.
