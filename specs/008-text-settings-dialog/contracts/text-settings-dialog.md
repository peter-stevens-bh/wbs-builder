# Contract: Text settings child dialog

## Input contract

`stdwidget_text_settings::State::new(definition: AttributeDefinition)`

Requirements:

- `definition.kind` must be `AttributeType::Text`.
- The definition is cloned for staging; the caller's value is not mutated.
- Existing minimum and maximum values initialize the draft.
- A legacy Text default is not displayed and is cleared on child Save.
- Missing bounds display as blank optional fields.
- Configured bounds cannot exceed 160.

## Local event contract

```rust
enum Event {
    Minimum(String),
    Maximum(String),
    Blur(Field),
    Dialog(DialogAction),
}
```

Field updates preserve raw input. Blur performs local validation without
staging. `DialogAction::Save` validates the complete draft.

## Output contract

```rust
type Outcome = DialogOutcome<AttributeDefinition>;
```

- `None`: no terminal action.
- `MoveFocus(bool)`: move focus through the Text dialog scope.
- `Save(definition)`: complete updated Text definition, including unchanged
  identity, name, and visibility.
- `Cancel`: no definition is returned.

## Parent adapter contract

`SettingsDialog` adds a `Text(usize, text_settings::State)` variant.

It must:

- render the child and map `text_settings::Event` to the parent event enum;
- route key actions to `text_settings::Event::Dialog`;
- dispatch focus to the Text dialog scope;
- return the child row index and normalized outcome;
- replace that row's complete definition only for `Save`.

## UI contract

- Title: `Text settings`.
- Field order: Minimum, Maximum.
- Initial focus: Minimum.
- Save left of Cancel.
- Help text explains optional bounds, Unicode scalar length counting, Save
  staging, and Escape/Cancel behavior according to the existing external-help
  classification and current dialog conventions.
- Field errors appear below the corresponding input.
- The dialog remains open on invalid Save and preserves all raw input.

## Compatibility contract

Child Save does not validate or modify existing work-package values. It clears
the definition-level Text default. Parent Save applies the existing
project-level compatibility check against the staged complete definition.
