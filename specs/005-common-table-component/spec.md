# Feature Specification: Common Table Component

**Feature Branch**: `005-common-table-component`

**Created**: 2026-12-14

**Status**: Draft

**Input**: User description: "Componentize the table. See featurespecs/commontable.md."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Develop a table without repeating presentation rules (Priority: P1)

As a software engineer, I want table components to provide consistent presentation and behavior so I do not need to repeat styling or widget boilerplate for each table use.

**Why this priority**: Centralizing table presentation is the direct request and removes duplicated styling and setup from feature code.

**Independent Test**: A reviewer can build a table through the shared component and verify that its visual defaults, borders, separators, and interaction affordances do not require table-specific presentation code.

**Acceptance Scenarios**:

1. **Given** a table is added to a new view, **When** the engineer supplies the table's data and column definitions through the shared component, **Then** the table appears using centralized defaults without separately specifying colors or borders.
2. **Given** a table is already used in the application, **When** its centralized presentation is changed, **Then** the existing table and newly created tables both use the updated presentation.

---

### User Story 2 - Preserve existing table workflows (Priority: P1)

As an application user, I want componentization to preserve editing, selection, resizing, scrolling, and row actions so the table remains familiar while the implementation changes.

**Why this priority**: Refactoring presentation must not regress established table behavior.

**Independent Test**: Run the existing table workflow tests and browser smoke checks after migration and confirm no observable behavior changes.

**Acceptance Scenarios**:

1. **Given** a table contains editable cells, **When** a user edits, commits, cancels, or undoes a value, **Then** the result is identical to the behavior before componentization.
2. **Given** a table contains resizable columns, **When** the user drags a separator or scrolls horizontally, **Then** resizing and hit-testing remain aligned and usable.
3. **Given** a row has context actions, **When** the user opens the row menu and chooses an action, **Then** selection and refresh behavior remain unchanged.

---

### User Story 3 - Extend common widgets consistently (Priority: P2)

As a software engineer, I want newly added shared widgets to live with their presentation and adapter logic in one common UI location.

**Why this priority**: A reusable table establishes the module and convention needed for future widgets.

**Independent Test**: A new shared widget can be created in the common widget area and used without defining its presentation at the call site.

**Acceptance Scenarios**:

1. **Given** a new common widget is needed, **When** it is implemented, **Then** its reusable presentation and integration logic are colocated in the common UI widget module.
2. **Given** an application view uses a common widget, **When** the view supplies only the widget's domain-facing inputs and callbacks, **Then** no local styling or presentation boilerplate is required.

---

### Edge Cases

- The table is hierarchy-only and has no attribute columns.
- A table has no imported rows.
- The table is narrower or wider than the available viewport.
- Horizontal scrolling occurs while columns are being hit-tested or resized.
- Centralized widget styles are changed while active cell editing or a row menu is open.
- A widget is used outside the WBS table but must retain its own domain-independent behavior.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST provide a reusable common table component for application views.
- **FR-002**: Common table presentation, including colors, borders, separators, padding, and cursor affordances, MUST be centralized rather than duplicated at table call sites.
- **FR-003**: The common table component MUST expose domain-independent inputs for columns, rows, and callbacks.
- **FR-004**: The common table component MUST support table-specific configuration without requiring callers to implement styling.
- **FR-005**: The WBS table MUST use the common table component while preserving existing editing, undo, selection, resizing, scrolling, and row-context workflows.
- **FR-006**: When the common table implementation is changed, existing and future tables using it MUST receive the same centralized behavior by default.
- **FR-007**: New reusable Iced components MUST live in `src/ui/components` and keep reusable styling, lifecycle, and adapter logic out of feature views.
- **FR-008**: Feature views MUST not contain repeated table styling or common-widget boilerplate.
- **FR-009**: Existing automated table tests MUST continue to pass after migration.
- **FR-010**: Componentization MUST preserve native Windows and browser WebAssembly behavior.
- **FR-011**: The reusable component boundary MUST keep domain model types and domain rules outside the common UI widget implementation.

### Key Entities *(include if feature involves data)*

- **Common Table**: A reusable UI component that assembles columns and rows and owns common presentation and interaction plumbing.
- **Table Column**: A domain-independent column definition containing a label, width, and cell content or callback mapping.
- **Table Row**: A domain-independent row representation supplied to the common table for rendering.
- **Table Presentation**: Centralized visual rules and interaction affordances shared by table instances.
- **UI Components Module**: The shared location for reusable Iced components, their styling, lifecycle, and framework adapters.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The WBS table view has no local duplicate definitions for common table colors, borders, separators, or base sizing.
- **SC-002**: A second table can be assembled through the common component using only data, column definitions, and callbacks, without table presentation code.
- **SC-003**: 100% of the existing focused table and application tests pass after migration.
- **SC-004**: Native and browser smoke checks confirm no observable regression in editing, undo, resizing, scrolling, selection, or row-context actions.
- **SC-005**: New reusable widgets can be added under the shared widget module without changing feature-specific widget styling conventions.

## Assumptions

- The table component is an internal application refactor; it does not add a public API or change persisted data.
- Existing table behavior remains the baseline and intentionally unsupported behavior is not introduced.
- The port/adapter boundary means common UI code remains independent of WBS-specific domain types.
- Native Windows and browser WebAssembly remain supported targets.
