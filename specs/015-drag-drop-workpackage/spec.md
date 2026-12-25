# Feature Specification: Drag/drop of selected workpackage

**Feature Branch**: `015-drag-drop-workpackage`

**Feature Number**: `015`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-25

**Status**: Requirements agreed

**Input**: [../../featurespecs/015-drag-drop-workpackage.md](../../featurespecs/015-drag-drop-workpackage.md)

## Outcome

Users can move a non-root work package and its complete subtree beneath another
work package. Pointer and keyboard interactions are supported. The moved
package becomes the target's last child.

## Scope

### In scope

- Dedicated move grip in the hierarchy-code area.
- Pointer drag and keyboard pickup/drop.
- Valid, invalid, cancelled, and failed move behavior.
- Atomic reparent plus active inline edit commit.
- Stable package IDs, values, hierarchy remapping, dirty state, and persistence.

### Out of scope

- Moving the root.
- Moving between documents.
- Touch drag/drop.
- Structural undo.
- Dragging in org-chart view.
- Multi-selection.

## Acceptance criteria

### AC-1: Start drag

Given a movable non-root package is visible in Grid view,  
When the user presses its hierarchy grip or keyboard-equivalent move command,  
Then the source is selected and visibly identified as moving.

### AC-2: Valid reparent

Given a valid source and target,  
When drop is completed,  
Then the source becomes the target's last child, hierarchy codes update, and
package IDs and values are preserved.

### AC-3: Subtree

Given the source has descendants,  
When reparent succeeds,  
Then its complete descendant subtree moves with it and remains contiguous in
preorder.

### AC-4: Invalid targets

Given the root, source itself, a descendant, the current parent, a stale target,
or outside-table drop,  
When drop is attempted,  
Then no WBS or draft state changes and drag/cursor state is cleared or retained
according to the cancellation contract.

### AC-5: Atomic editor commit

Given a valid active inline edit and a valid move,  
When drop succeeds,  
Then the edit and move commit together.

Given an invalid active edit or move failure,  
Then both remain uncommitted and the draft/focus is preserved.

### AC-6: Selection, focus, and feedback

Given a successful move,  
When it completes,  
Then the moved row remains selected and receives focus.

Valid and invalid targets show text plus non-color visual feedback. Escape,
outside release, focus loss, or pointer cancellation restores prior selection
and draft state.

### AC-7: Keyboard move

Given a movable row grip has focus,  
When Enter/Space starts move mode, Up/Down selects a visible target, and Enter
drops,  
Then the same validation, transaction, selection, and feedback as pointer drag
apply. Escape or Tab cancels.

### AC-8: Undo, dirty state, and persistence

Given a move succeeds,  
Then the document is dirty and Save/Open round trips the new hierarchy through
JSON, XML, and YAML.

The structural move itself is not undoable. A committed cell edit remains
undoable at remapped hierarchy codes while the structure remains moved.

## Approval

- [x] User approved recommended scope and AC-1 through AC-8.
- [x] User approved both pointer and keyboard move interaction.
