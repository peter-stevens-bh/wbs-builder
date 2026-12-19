# Feature Specification: Main Data Model

**Feature Branch**: `[001-main-data-model]`

**Created**: 2026-12-04

**Status**: Draft

**Input**: User description: "this creates the main datamodel: which has initially two pilllars: the WBS and the functional blocks"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Establish a Main Project Model (Priority: P1)

The top data model has two parts
1. Work Packages, which is a hashmap of WorkPackage-Id,WorkPackage
2. FunctionalBlocks, which is a hashmap of FunctionalBlock-Id, FunctionalBlock

The definition of WorkPackage is
1. WbsId, sequential number
2. Abstract, one line of text
3. Description a multi line string
4. Attributes, which is hashmap of name-value pairs. both strings
5. Dependencies, which is a list of WbsId
A project owner can create and open the main data model for a project. The model provides a stable
top-level structure that contains the two initial pillars: the work breakdown structure and the
functional blocks.

**Why this priority**: This is the foundation for all project planning data and must exist before
domain-specific features can be built.

**Independent Test**: Create a project model,  and confirm
that the model can be opened again with the same structure.

**Acceptance Scenarios**:

1. All definitions are available

---

### User Story 2 - Organize Work in the WBS Pillar (Priority: P2)

A project planner can use the WBS pillar to represent the decomposition of project work, including
work items and their hierarchical relationships.

**Why this priority**: Work breakdown is one of the two foundational pillars and must support
meaningful project planning rather than an empty placeholder.

**Independent Test**: Add a work item, arrange it beneath a parent, and verify that the WBS retains
its hierarchy after reopening.

**Acceptance Scenarios**:

1. **Given** an empty WBS pillar, **When** the project planner adds a work item, **Then** the item
   belongs to the WBS and is available for display.
2. **Given** a parent work item, **When** a child work item is added beneath it, **Then** the
   relationship is preserved.
3. **Given** a WBS item with no child items, **When** the project planner removes it, **Then** the
   item is removed without affecting unrelated WBS items.

---

### User Story 3 - Define Functional Blocks (Priority: P2)

A project planner can maintain independent functional blocks as the second pillar of the main data
model.

**Why this priority**: Functional blocks provide the complementary organizational structure needed
for the initial domain model.

**Independent Test**: Add a named functional block and verify that it remains distinct from WBS
work items and survives reopening.

**Acceptance Scenarios**:

1. **Given** an empty functional-blocks pillar, **When** a project planner adds a named block,
   **Then** the block is stored as a member of that pillar.
2. **Given** an existing functional block, **When** it is reopened, **Then** its name and pillar
   membership remain intact.
3. **Given** a functional block that is no longer needed, **When** the project planner removes it,
   **Then** it is removed without removing WBS data.

---

### Edge Cases

- What happens when a work item is moved from one parent to another: the item keeps exactly one
  parent and is removed from the previous hierarchy location.
- How does the system handle circular WBS relationships: the system MUST reject a relationship that
  makes an item become its own ancestor.
- What happens when a name is left blank: the system MUST reject blank WBS item and functional-block
  names and preserve the previously valid model state.
- How does the system handle duplicate names: the system MUST allow duplicate display names when
  the model can distinguish each item by its identity.
- What happens when the project model is empty or partially initialized: the system MUST ensure
  the WBS and functional-blocks pillars are both present.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST provide a project-level main data model.
- **FR-002**: The main data model MUST include exactly two initial top-level pillars: WBS and
  functional blocks.
- **FR-003**: Users MUST be able to create a main data model for a new project.
- **FR-004**: Users MUST be able to open an existing main data model.
- **FR-005**: Users MUST be able to save the main data model so that both pillars and their contents
  persist across sessions.
- **FR-006**: The WBS pillar MUST contain work items with a stable identity and a user-visible name.
- **FR-007**: WBS work items MUST support hierarchical parent-child relationships.
- **FR-008**: A WBS work item MUST have at most one parent.
- **FR-009**: The system MUST prevent WBS relationships that create cycles.
- **FR-010**: Users MUST be able to add and remove work items in the WBS pillar.
- **FR-011**: The functional-blocks pillar MUST contain functional blocks with a stable identity and
  a user-visible name.
- **FR-012**: Users MUST be able to add and remove functional blocks independently of WBS work items.
- **FR-013**: The system MUST reject blank names for WBS work items and functional blocks.
- **FR-014**: Removing a top-level pillar MUST NOT be permitted, even when the pillar has no children.
- **FR-015**: Operations that change model data MUST preserve unrelated data in the other pillar.
- **FR-016**: The system MUST not silently discard invalid changes; it MUST retain the last valid
  model state and report the reason for rejection.

### Key Entities *(include if feature involves data)*

- **Main Data Model**: The project-level container that owns the WBS and functional-blocks pillars.
- **WBS**: The pillar containing project work-item hierarchy.
- **WBS Work Item**: An identifiable, named unit of work in the WBS with optional parent and
  zero or more children.
- **Functional Blocks**: The pillar containing project functional blocks.
- **Functional Block**: An identifiable, named organizational unit in the functional-blocks pillar.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of newly created project models contain exactly one WBS pillar and one
  functional-blocks pillar.
- **SC-002**: A project planner can create and reopen a model with both populated pillars in one
  focused planning session of no more than five minutes.
- **SC-003**: 100% of valid WBS hierarchy changes preserve the intended parent-child structure after
  reopening.
- **SC-004**: 100% of rejected operations leave the previously valid model unchanged.
- **SC-005**: In repeated review tests, at least 95% of users can identify the WBS and
  functional-blocks pillars and add an item to the intended pillar without assistance.

## Assumptions

- The WBS is represented as a single hierarchy, with each work item having no more than one parent.
- Functional blocks are independent organizational entities at this stage; direct links to WBS work
  items are out of scope for the initial data model.
- Stable identity is based on an opaque model identity rather than display name, so duplicate names
  remain distinguishable.
- Existing project persistence and storage capabilities will be reused or added as part of later
  implementation planning.
- This specification defines the initial domain structure; detailed attribute sets for work items and
  functional blocks are deferred until their planning needs are specified.
