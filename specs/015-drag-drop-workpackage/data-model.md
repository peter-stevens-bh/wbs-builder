# Data Model: Drag/drop workpackage

## DragState

Owned by `stdwidget_wbs_table::State`:

| Field | Type | Rule |
|---|---|---|
| session | monotonic token | Reject stale events |
| source | `WorkPackageId` | Immutable for session |
| target | `Option<WorkPackageId>` | Current hovered/keyboard target |
| selection_before | `Option<HierarchyCode>` | Restored on cancellation/failure |

## ReparentResult

| Field | Type |
|---|---|
| moved_code | `HierarchyCode` |
| changed_codes | old-code → new-code map |

## ReparentError

Unknown package, root source, self, current parent, descendant target, invalid
hierarchy, and code overflow.

## Transaction

One project transaction contains:

1. optional validated pending cell edit;
2. atomic reparent;
3. WBS commit;
4. cell-edit history record;
5. hierarchy-code remap.

No structural undo entry is created.
