# Data Model: Common Table Component

## Common Table

**Purpose**: Assemble rows and columns with centralized presentation and interaction mechanics.

**Fields**:
- Columns
- Rows
- Column widths
- Optional table-specific configuration

**Validation**:
- Column count must match the number of widths.
- The minimum width must be applied consistently.
- Scrolling geometry must not escape the table viewport.

## Table Column

**Purpose**: Describe one domain-independent column.

**Fields**:
- Header content
- Width
- Cell renderer or callback

**Relationships**:
- Belongs to one Common Table.
- Produces elements for each Table Row.

## Table Row

**Purpose**: Carry a generic row value and its rendered cells.

**Fields**:
- Domain-independent row value
- Optional feature-specific identity or callbacks

**Validation**:
- Row rendering must not require the common component to understand its domain type.

## Table Presentation

**Purpose**: Centralize shared visual constants and geometry.

**Fields**:
- Separator width
- Outer border width
- Minimum column width
- Resize hit margin
- Shared colors and cursor affordances

## WBS Table Adapter

**Purpose**: Map WBS nodes and attribute names into the common table contract.

**Fields**:
- Work package rows
- Hierarchy indentation
- Attribute column definitions
- Selection and editor state

**Validation**:
- WBS hierarchy-only tables may have no attribute columns.
- Existing width and selection state must survive adapter reuse.

## Component Tree State

**Purpose**: Store interaction state owned by the Iced component.

**Fields**:
- Active separator index
- Pointer starting position
- Pointer/resizing status
- Component-local hover status

**Validation**:
- A drag must reference a currently configured column.
- Component teardown must discard active drag state.
- External width updates must not leave stale component state.
