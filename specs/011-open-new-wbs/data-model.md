# Data Model: Open a new WBS

## Fresh Project

| Field | Value |
|---|---|
| Work packages | One package |
| Hierarchy code | `1` |
| Package ID | Newly generated `WorkPackageId` |
| Attribute definitions | Empty |
| Package values | Empty map |
| Undo history | Empty |

## Native file state

| Field | Value after New |
|---|---|
| Association | None |
| Display name | None |
| Format | None |
| Dirty | true |
| Pending intent | Cleared |
| Active request | Cleared, request counter retained |

## Replacement intent

```text
Close | New
```

The accepted verified save completion performs the currently pending
replacement. Cancellation, failure, handoff, and stale completion perform no
replacement.
