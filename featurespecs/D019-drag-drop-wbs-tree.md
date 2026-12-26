# Abstract

Enable drag/drop reparenting in the Org Chart WBS tree view.

# Outcome

A user can move a work package and its descendant subtree in the Org Chart
view just like in the Grid table, by dropping it beneath another work package.

# Scope

## In scope

- Drag/drop in the Org Chart tree view.
- Pointer and keyboard pickup/drop interactions.
- Drop behavior that reparents the source beneath the target and appends it as
  the target's last child.
- Complete descendant subtree movement.
- Visual valid/invalid target feedback.
- Existing table reparent validation and atomic draft behavior.
- Selection, dirty state, persistence, cancellation, and failure behavior.

## Out of scope

- Before/after-sibling drop positions.
- Moving the root.
- Moving between documents.
- Touch-only interaction.
- Structural undo.
- Grid table behavior changes beyond reusing existing move behavior.
- Multi-selection.

# Acceptance criteria

1. **Given** a non-root work package is visible in the Org Chart, **when** the
   user starts a pointer or keyboard move, **then** the source is selected and
   visibly identified as moving.
2. **Given** a valid source and target, **when** the user drops, **then** the
   source is appended beneath the target and the complete descendant subtree
   moves with it. The root is a valid target, but cannot be moved as the source.
3. **Given** an active valid inline edit and a valid move, **when** drop
   succeeds, **then** the edit and move commit atomically.
4. **Given** the source itself, a descendant, or any invalid/stale
   target, **when** drop is attempted, **then** no hierarchy or draft state
   changes.
5. **Given** cancellation, invalid drop, or move failure, **when** it occurs,
   **then** hierarchy, values, selection, active draft, and existing undo state
   remain unchanged unless an existing draft commit is valid and approved as
   part of the move.
6. **Given** a valid move, **then** the moved row remains selected, the document
   becomes dirty, Save/Open persistence includes the result, and existing table
   reparent/preservation rules remain applicable.
7. **Given** keyboard pickup mode, **when** the user chooses a visible target
   and confirms, **then** the same validation and commit behavior as pointer
   drag applies; Escape or Tab cancels.

# Existing behavior preserved

- Existing table drag/drop behavior.
- Package IDs and attribute values.
- Active inline draft validation.
- Existing modal, file-operation, and import guards.
- Keyboard and focus behavior outside active drag.

# Open questions

None.

# Approval

- [x] The user approved the Org Chart tree view interpretation.
- [x] The user approved append-under-target positioning.
- [x] The user approved pointer and keyboard interactions.
- [x] This feature uses the existing drag/drop implementation and must not
  duplicate reparent or hierarchy-mutation logic.
- [x] Spec Kit is not used for this feature.

# Implementation status

Implementation complete. Org Chart nodes expose pointer and keyboard move entry
points, route move sessions through the existing table drag state, and route
valid drops through the existing `Project::reparent` implementation.
The chart node body is no longer a nested `button`; drag affordances are sibling
interactive elements, and pointer release/drop is handled by the workspace
instead of by each Tree node.
The keyboard move control does not use an invalid button ID; Tree focus remains
coordinated by the workspace shell until a focusable chart grip is added.
Card borders now distinguish default, hover, selected, moving-source,
valid-target, and invalid-target states using the existing accent/error palette.
The Tree card interaction is a click to select, double-click to open attribute
editing, and press-and-hold to start pointer movement. The hold action uses no
separate grip or `[move]` control. Enter/F2 edits the selected card; Space
starts keyboard movement.

Automated verification could not be executed directly because the workspace
terminal tool is unavailable. Existing table move state and reparent tests remain
the underlying coverage for hierarchy mutation, atomic drafts, and invalid
targets.

