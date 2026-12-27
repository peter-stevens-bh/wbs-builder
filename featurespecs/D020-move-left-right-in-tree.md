# Abstract

move left and right in tree

# User story

A user wants to reposition a work package horizontally among siblings and
promote or demote it vertically in the Tree view.

# User Journey
1. The user selects a work package.
2. The user holds and drags it, or uses keyboard movement.
3. Horizontal movement reorders the work package among siblings.
4. Vertical movement promotes or demotes the work package in the hierarchy.
5. After commit or drop, hierarchy codes and sibling positions are adjusted.

# Acceptance criteria

1. A work package with no movable sibling or hierarchy position remains
   unavailable for reordering.
2. A work package with siblings can move before or after any sibling,
   including the extreme left and extreme right positions.
3. Horizontal movement preserves the work package's parent and moves its
   complete descendant subtree with it.
4. Vertical movement can promote or demote the work package according to the
   visible Tree position.
5. The root cannot be moved.
6. Descendants of the source cannot be used as horizontal or vertical targets.
7. Pointer and keyboard movement use the same validation and commit rules.
8. Escape, Tab, release outside a valid position, invalid drop, or move failure
   restores the original selection and leaves hierarchy, values, active draft,
   dirty state, and undo state unchanged.
9. A successful move updates hierarchy codes, sibling order, selection, and
   dirty state and remains reflected by Save/Open.
10. The affected parents' children are numbered consecutively from 1 in
    sibling order. Unrelated branches are unchanged.

# UX behavior

- Horizontal boundary feedback shows "Before" or "After."
- Vertical feedback shows "Promote" or "Demote" when the target position is
  structurally valid.
- Valid targets use accent feedback; invalid targets use red feedback.
- Text feedback accompanies border/connector changes.
- The hold gesture is available in addition to keyboard controls.
- Keyboard Left/Right changes sibling position.
- Keyboard Up/Down changes hierarchy position for approved promote/demote
  behavior.
- Enter commits; Escape or Tab cancels.

# Architecture

- Reuse the existing package reparent and sibling insertion model operations.
- Do not duplicate hierarchy-code, subtree, attribute, or undo logic.
- Define horizontal sibling reorder and vertical promote/demote as explicit
  model operations or atomic transaction stages.
- Validate source, target, sibling boundary, and hierarchy position before
  changing the in-memory WBS.
- Route pointer and keyboard outcomes through the same workspace commit method.


# Open questions

No open product decisions.
Visible sibling and promote/demote feedback is in scope.

# Approval

- [x] The user approved both sibling reorder and hierarchy promotion/demotion.
- [x] The user approved hold/drag and keyboard movement.
- [x] On cancel or failure, the original state is preserved.
- [x] Spec Kit is not used for this feature.

# Implementation status

In progress. Added atomic model operations for sibling reorder, promote, and
demote with hierarchy-code remapping and undo mappings. Wired Left/Right
sibling movement and Up/Down promote/demote to selected Tree keyboard actions.
Tree pointer sibling drops now route sibling reorder; child/root drops retain
reparent behavior. Focused model tests and integration verification remain to
be executed by the repository terminal.

# Architecture
This may require new methods on the model of the WBS.
