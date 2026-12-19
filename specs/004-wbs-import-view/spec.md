# Feature Specification: WBS Import and Hierarchical View

**Feature Branch**: `004-wbs-import-view`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "Take the specification from specs/spec_import.md: add basic WBS import and hierarchical viewing"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Import an Excel WBS (Priority: P1)

As a project planner, I can select an Excel `.xls` file and import its work packages into the
application so that I can begin reviewing the project's structure.

**Why this priority**: Import is the entry point for the feature and provides the data that
the hierarchy view requires.

**Independent Test**: Provide a valid `.xls` workbook with one worksheet and three columns,
import it, and verify that the work packages, hierarchy codes, abstracts, and descriptions
are available in the application.

**Acceptance Scenarios**:

1. **Given** a valid `.xls` workbook with one worksheet and the required three columns,
   **When** the user selects and imports it, **Then** every row is stored as a work package
   with its hierarchy code, abstract, and description.
2. **Given** a hierarchy code whose parent exists, **When** the row is imported, **Then** the
   work package is associated with the correct parent and appears as a child of that package.
3. **Given** an invalid, unreadable, or structurally invalid workbook, **When** the user
   attempts to import it, **Then** no partial import is shown and the user receives clear
   guidance explaining what must be corrected.

---

### User Story 2 - View the WBS as a Hierarchy (Priority: P2)

As a project planner, I can view imported work packages starting with hierarchy code `1` and
follow their children down through the hierarchy in a familiar tree layout.

**Why this priority**: Viewing imported work packages lets users verify the imported structure
and understand the project breakdown.

**Independent Test**: Import or load a valid hierarchy and verify that the tree starts at
code `1`, child packages appear beneath their parents, and each package box identifies the
hierarchy code and abstract.

**Acceptance Scenarios**:

1. **Given** imported work packages containing hierarchy code `1`, **When** the hierarchy view
   is shown, **Then** code `1` is the root work package.
2. **Given** a work package with child codes, **When** the hierarchy view is displayed, **Then**
   each child appears below or beside its parent in hierarchy order and is connected to that
   parent.
3. **Given** a work package, **When** it is displayed, **Then** the view shows its hierarchy
   code and abstract inside a distinct box.

---

### Edge Cases

- What happens when the workbook has no rows or more than one worksheet?
- How does the system respond when a required column is missing or contains an empty value?
- How does the system handle a hierarchy code that has no existing parent?
- How does the system handle non-numeric, malformed, duplicate, or out-of-sequence hierarchy codes?
- What happens if the file cannot be read or is not a valid Excel `.xls` file?
- How does the view handle a large hierarchy that exceeds the available viewport?
- What happens if code `1` is missing from a structurally otherwise valid import?

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Users MUST be able to select and import an Excel workbook in `.xls` format.
- **FR-002**: The importer MUST expect exactly one worksheet in the selected workbook.
- **FR-003**: The importer MUST read hierarchy code, abstract, and description from the three
  workbook columns in that order.
- **FR-004**: The system MUST store every imported row as a work package using the existing
  WorkPackage model.
- **FR-005**: The system MUST represent the hierarchy code for each work package.
- **FR-006**: The system MUST reject an import if the hierarchy code is malformed or refers to
  a missing parent.
- **FR-007**: The system MUST require hierarchy code `1` and treat it as the root work package.
- **FR-008**: The system MUST preserve abstract text and multi-line description text from the
  imported workbook.
- **FR-009**: The system MUST not display a partial import when validation or reading fails.
- **FR-010**: The system MUST provide a clear error or validation message naming the import
  problem and a corrective action.
- **FR-011**: The system MUST display imported work packages in hierarchy order, beginning with
  code `1`.
- **FR-012**: The system MUST render each work package as a box containing its hierarchy code
  and abstract.
- **FR-013**: The system MUST connect each work package to its direct parent with a visible
  connector line.
- **FR-014**: The system MUST keep imported descriptions available for later viewing or editing,
  even though description editing is out of scope for this feature.
- **FR-015**: Editing, saving, exporting, and persistence of imported work packages are out
  of scope for this feature.

### Key Entities *(include if feature involves data)*

- **Work Package**: A project breakdown item identified by a hierarchy code, with an abstract,
  a multi-line description, a parent relationship, and child relationships.
- **Hierarchy Code**: A dot-separated sequence of positive integers that identifies a work
  package's position in the hierarchy.
- **Excel Workbook**: A single-worksheet `.xls` source containing hierarchy code, abstract,
  and description columns.
- **Hierarchy View**: The visual tree representation of work packages and their connector lines.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user can select a valid `.xls` file and import all of its work package rows
  in under 30 seconds for a workbook containing up to 1,000 rows.
- **SC-002**: 100 percent of valid hierarchy rows appear once in the hierarchy view with the
  correct parent, code, abstract, and description.
- **SC-003**: An invalid workbook or hierarchy produces no partial work package data and a
  clear corrective message in every case.
- **SC-004**: 95 percent of test users can locate the root and identify a package's direct
  parent and children without assistance.
- **SC-005**: The complete hierarchy view can be navigated without losing the package box
  currently being inspected.
- **SC-006**: Existing menu and VS Code-inspired styling behavior remains unchanged after
  import and hierarchy-view operations.

## Assumptions

- Hierarchy codes contain positive whole numbers separated by dots; code `1` is the root.
- Removing the final segment of a valid code yields its direct parent code.
- Sibling hierarchy segments are considered valid when they are positive integers and the
  sibling sequence is unique within the same parent.
- The hierarchy code must be present at every level between the root and a work package;
  the importer does not infer or create missing parent rows.
- The workbook's first row is a header row for hierarchy code, abstract, and description.
- Cells in the abstract and description columns may contain text, with description cells
  retaining multi-line text.
- Import is an in-memory operation for this feature; saving, persistence, editing, and export
  are deferred.
- Browser file selection is available through the application, and unsupported file formats
  are rejected with a clear message.
