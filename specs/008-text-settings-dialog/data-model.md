# Data Model: Text settings dialog

## TextSettings

Normalized settings stored by a Text definition.

| Field | Type | Rule |
|---|---|---|
| `min_length` | `Option<usize>` | Non-negative whole number, maximum 160 |
| `max_length` | `Option<usize>` | Non-negative whole number, maximum 160; >= minimum |

Text definitions do not have a configurable default. The shared
`AttributeDefinition.default_value` remains available to other types and is
cleared for Text definitions.

## TextSettingsDraft

Editable, temporarily invalid UI-independent draft.

| Field | Type | Notes |
|---|---|---|
| `min` | `String` | Blank means unconfigured; otherwise parsed as `usize`, maximum 160 |
| `max` | `String` | Blank means unconfigured; otherwise parsed as `usize`, maximum 160 |

`validated()` returns `TextSettings` or an actionable field/domain error.

## TextType

Implements the existing `AttributeDefinitionType` contract:

- `settings()`: exports normalized `TextSettings`;
- `load_settings(...)`: validates and replaces Text settings;
- `edit_settings()`: creates a `TextSettingsDraft`;
- `normalize_value(...)`: validates a Text value against bounds;
- stable type name: `text`.

## Child dialog state

`stdwidget_text_settings::State` owns:

- original complete `AttributeDefinition`;
- editable `TextSettingsDraft`;
- dialog-level error;
- touched flags;
- per-field errors.

Save produces a cloned complete `AttributeDefinition` with:

```rust
kind = AttributeType::Text {
    min_length,
    max_length,
}
default_value = ""
```

ID, name, and visibility remain unchanged.

## State transitions

```text
Closed
  -> Open(definition)
  -> Editing(draft)
  -> Invalid(draft + errors)
  -> Saved(updated definition)
  -> Closed

Editing/Invalid
  -> Cancel
  -> Closed without a returned definition
```

Parent transition:

```text
Text row definition
  -> child Open(cloned definition)
  -> child Save(updated definition)
  -> staged parent row replacement
  -> parent Save -> persisted definitions
```

## Validation dependencies

- Minimum field: independent numeric parse.
- Maximum field: independent numeric parse.
- Range relationship: evaluated when both parses succeed.
- Parent compatibility: existing work-package values are checked only during
  parent Save.
- Clearing a Text definition default does not alter existing work-package
  values.
