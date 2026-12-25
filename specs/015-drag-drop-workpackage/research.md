# Research: Drag/drop workpackage

## Stable identity

**Decision**: Use `WorkPackageId` for source and target.

**Rationale**: hierarchy codes change during movement and cannot safely identify
state across hover, release, or stale events.

## Domain mutation

**Decision**: Clone the WBS, detach the source subtree, append it to the target,
rebase its subtree, and replace the committed tree once.

**Alternatives considered**: In-place mutation was rejected because failures
could expose partial hierarchy and draft changes.

## Existing-parent behavior

**Decision**: Dropping on the current parent is a no-op. If already the final
child it remains invalid/non-mutating.

## Old-parent renumbering

**Decision**: Preserve gaps and do not renumber the old parent's siblings.
Hierarchy validation already supports gaps.

## Undo

**Decision**: Structural movement is not recorded. Pending/prior cell edits
are recorded and remapped using moved-code mappings.

## Pointer hit testing

**Decision**: Use per-row `mouse_area` enter/exit/release events rather than a
global coordinate-to-row registry.

**Rationale**: Iced layout owns translated/scrolled hit testing.
