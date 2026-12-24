# Data Model: native WBS persistence

## NativeDocument

| Field | Type | Rule |
|---|---|---|
| `schema_version` | `u32` | Required; current supported version only |
| `attribute_definitions` | ordered list | Definition IDs and names unique |
| `work_packages` | ordered preorder list | Package IDs and hierarchy codes unique |

## AttributeDefinitionDocument

| Field | Type | Rule |
|---|---|---|
| `id` | string UUID | Valid and unique among definitions |
| `name` | string | Trimmed, nonempty, unique |
| `kind` | tagged union | Text, YesNo, Integer, Number, Currency, Choice, Date |
| `settings` | kind-specific fields | Normalize through model type logic |
| `visible` | bool | Required |
| `default_value` | string | Must validate against the definition |

## WorkPackageDocument

| Field | Type | Rule |
|---|---|---|
| `id` | string UUID | Valid and unique among packages |
| `hierarchy_code` | string | Valid, unique, and parent relationship valid |
| `attributes` | list of ID/value entries | Exactly one valid entry per referenced definition policy |

## AttributeValueDocument

| Field | Type | Rule |
|---|---|---|
| `definition_id` | string UUID | Must reference an included definition |
| `value` | string | Must satisfy the referenced definition |

## NativeFileState

Workspace-owned:

| Field | Type |
|---|---|
| `format` | `Option<NativeFileFormat>` |
| `display_name` | `Option<String>` |
| `dirty` | `bool` |
| platform association | native path or browser handle/name |

## Validation phases

1. Parse selected format.
2. Validate schema version and structural fields.
3. Parse UUIDs into typed IDs.
4. Build and validate definitions.
5. Validate package IDs, hierarchy, and sibling structure.
6. Validate all values and definition references.
7. Build candidate `WorkBreakdownStructure`.
8. Atomically replace project state.
