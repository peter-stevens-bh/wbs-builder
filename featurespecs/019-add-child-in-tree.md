# User Story
As a user a can add a child workpackage to the selected workpackage so that I can expand the WBS

# User Journey
1. User selects any workpackage in the tree view
2. User right clicks
3. Context menu opens, showing "Add child"
4. User clicks "Add child"
5. Child node is added

# Scope

## In scope
- Add a child to any work package from a Tree context menu.
- Provide pointer and keyboard access to the menu.

## Out of scope
- Other Tree menu actions.
- Structural undo.

## Existing behavior preserved
- Existing Grid behavior and undo rules.

# Acceptance criteria

1. **Given** any Tree card, **when** the user right-clicks it, **then** it is
   selected and a context menu containing "Add child" opens.
2. **Given** a selected Tree card, **when** a keyboard user opens and operates
   the menu, **then** "Add child" is available. Escape dismisses the menu
   without changing project data.
3. **Given** an open context menu, **when** the user activates "Add child",
   **then** a last child with the existing attribute defaults is inserted and
   selected. For a leaf, it is the first and only child. Grid's first-child
   insertion behavior is unchanged.
4. **Given** existing children, **when** a child is inserted, **then** the
   existing children, their order, identities, codes, descendants, and values
   are preserved. The project is marked dirty and the change persists through
   Save/Open. If the last child segment cannot be incremented, insertion fails
   without changes.
5. **Given** an insertion failure, **when** insertion is attempted, **then**
   the project and any draft remain unchanged and an actionable error is shown.
6. **Given** an open context menu, **when** insertion succeeds, **then**
   keyboard focus moves to the new child. **When** the menu is cancelled or
   insertion fails, **then** focus returns to the originating card.

# Open assumptions
- None.

# Deferred
- Other Tree menu actions and structural undo.

# Approval
- [x] The user approved this scope and these acceptance criteria.
- [x] The user approved the focus behavior following the UX review.

# Implementation strategy
1. Avoid use of speckit
2. Check UX
3. Check Architecture
 
# Architectural guidance
Prevent duplicate code