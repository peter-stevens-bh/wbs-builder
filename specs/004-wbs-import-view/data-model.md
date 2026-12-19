# Phase 1 Data Model: WBS Import and Hierarchical View

## WorkPackage

The existing `WorkPackage` trait contract remains the public model abstraction.

| Field | Type | Validation |
|---|---|---|
| `id` | `WorkPackageId` | Existing UUID-backed strongly typed identifier |
| `hierarchy_code` | `HierarchyCode` | Valid positive dot-separated code with root `1` |
| `name` / abstract | `String` | Required and non-empty after trimming |
| `description` | `String` | Required or optional per final importer validation; multi-line text preserved |
| `parent_id` | `Option<WorkPackageId>` | Present for every code except root |
| `children` | collection of `WorkPackageId` | Ordered by hierarchy code |

The existing `WorkPackage` trait should gain only presentation-neutral fields needed to
represent hierarchy and import data. Raw `Uuid`, raw strings, and integers must not replace
`WorkPackageId` as identifier values.

## HierarchyCode

`HierarchyCode` is a strongly typed value stored as a vector in `model.rs`, per the project
specification.

Required semantics:

- It represents a sequence of positive integers.
- The serialized text contains dot-separated segments.
- `1` is the root.
- A code's parent is formed by removing its final segment.
- All intermediate parent codes must exist.
- Duplicate codes are invalid.
- Sibling order is deterministic and follows numeric segment order.

## ImportedWorkbook

| Field | Type | Validation |
|---|---|---|
| `worksheet_count` | integer | Exactly one |
| `rows` | work-package candidate collection | Header row excluded; at least one data row |
| `hierarchy_codes` | hierarchy-code collection | Unique and complete |

## ImportError

An import produces either a complete work-package collection or a single user-facing error.

Error categories:

- Unsupported or unreadable file
- Workbook read failure
- Worksheet count violation
- Missing or malformed required column
- Empty required cell
- Malformed hierarchy code
- Missing hierarchy code `1`
- Missing parent code
- Duplicate hierarchy code

## State Transitions

1. Idle: no imported work packages.
2. Reading: browser is reading selected file bytes.
3. Validating: Rust candidate rows are validated as a complete hierarchy.
4. Imported: one atomic collection replaces the previous in-memory collection.
5. Error: previous imported collection remains unchanged and an explicit error is shown.

## Relationships

- One root work package has no parent.
- Every non-root work package has exactly one direct parent.
- Every work package has zero or more ordered child work packages.
