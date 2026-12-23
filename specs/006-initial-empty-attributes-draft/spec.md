# Feature Specification: initial-empty-attributes-draft

**Feature Branch**: `006-initial-empty-attributes-draft`

**Feature Number**: `006`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-19

**Status**: Implemented

**Input**: Opening Edit > Attributes when no saved attribute definitions exist creates one staged initial attribute and places keyboard focus in its name field.

## Scope

### In scope
- On opening Attributes editor with zero saved definitions, create exactly one draft/staged attribute.
- Initial name empty.
- Initial type Text with an empty definition default.
- Focus name input.
- Normal Save persists it.
- Cancel discards it.
- Subsequent empty-project openings repeat behavior.

### Out of scope
- Automatically naming.
- Auto-saving.
- Changing default behavior for other types.
- Changing normal Add attribute behavior beyond requested empty-state opening.

### Existing behavior preserved
- If at least one saved definition exists, opening creates no extra row.
- Existing Save/Cancel semantics remain unchanged.

## User Scenarios & Testing *(mandatory)*

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - Start an empty Attributes project with a staged definition (Priority: P1)

Opening Edit > Attributes in a project with no saved attribute definitions presents one staged initial attribute with an empty name, Text type and no type-level default, and focuses its name input. The staged attribute is not persisted until the user saves.

**Why this priority**: This is the requested initial editing experience and supplies a definition the user can immediately name and save.

**Independent Test**: Open the Attributes editor in an empty project, inspect the staged row and focus, then verify Save and Cancel persistence behavior.

**Acceptance Scenarios**:

1. **Given** the project has no saved attribute definitions, **When** the user opens the editor, **Then** one new staged attribute is displayed, its name field has focus, and it is not persisted.
2. **Given** the project has no saved attribute definitions, **When** the user cancels the staged auto-created attribute, **Then** no save occurs and a later opening with no saved definitions creates a fresh staged initial attribute.
3. **Given** the project has an existing saved attribute, **When** the user opens the editor, **Then** the saved attribute is shown and no additional auto-created attribute is present.
4. **Given** an empty project has the initial staged attribute, **When** the user enters a valid name and saves, **Then** the attribute is persisted as Text with no type-level default.
5. **Given** the initial attribute is staged, **When** the user cancels or presses Escape, **Then** the draft is discarded and saving is not required.

---

### Edge Cases

- Reopening after cancellation with no saved definitions repeats the staged initial attribute behavior.
- Opening when at least one definition is saved creates no extra attribute row.
- An empty default name follows existing name validation.
- Focus failure follows existing dialog focus conventions.

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: When the Attributes editor opens with zero saved definitions, it MUST display exactly one staged attribute with an empty initial name, Text type, and no type-level default.
- **FR-002**: The name input of the staged initial attribute MUST receive keyboard focus.
- **FR-003**: The staged initial attribute MUST not be persisted until normal Save is performed.
- **FR-004**: Cancel or Escape MUST discard the staged initial attribute, and a later opening with no saved definitions MUST create a fresh staged initial attribute.
- **FR-005**: Saving a valid name for the staged initial attribute MUST persist it as Text with no type-level default.
- **FR-006**: Opening the Attributes editor when at least one saved definition exists MUST not create an additional attribute row.
- **FR-007**: Existing Save, Cancel, and normal Add attribute behavior MUST remain unchanged except for the requested empty-state opening behavior.

### Key Entities

- **Attribute definition**: A named saved project attribute with a type and type-specific settings; Text definitions have no default.
- **Staged attribute**: An attribute definition shown in the editor that is not persisted until Save.

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: Every opening with zero saved definitions displays exactly one staged initial attribute and no saved definition is created before Save.
- **SC-002**: The initial staged attribute's name field receives focus on every such opening.
- **SC-003**: Cancel and Escape leave an empty project with zero saved definitions and permit the behavior to repeat on a later opening.
- **SC-004**: A valid named initial staged attribute is persisted through normal Save as Text with no type-level default.

## Acceptance criteria

### AC-1: Initial staged attribute
Given project has no saved attribute definitions, when opens editor, one new staged attribute is displayed, name field has focus, not persisted.

### AC-2: Cancellation of staged initial attribute
Staged auto-created attribute canceled => no save, later opening with no saved defs creates fresh staged initial attr.

### AC-3: Existing saved attribute
Existing saved attr => shown and no additional auto-created attr.

### AC-4: Save staged initial attribute
Initial staged attr empty project, valid name then save => persisted Text with no type-level default.

### AC-5: Draft discard and save requirement
Cancel/Escape discards draft, Save required.

## Open assumptions

- Empty default name follows existing name validation.
- Accessibility/focus failure follows existing dialog focus conventions.

## Deferred

- Automatic naming.
- Auto-save.

## Approval

- [x] The user has agreed to this scope and these acceptance criteria.

Approval evidence: User said "looks good, please create it" on 2026-12-19.
