# Internal UI Contract: Common Table

This is an internal component contract, not an external API.

## Inputs

The common table accepts:

- A list of column definitions.
- A list of generic row values.
- A list of column widths.
- A set of table-specific configuration values.

Column definitions provide header content and a cell renderer.

## Behavior

- The table supplies centralized border and separator presentation.
- The table draws the outer border without introducing a separate visual style at call sites.
- The table applies the configured separator and resize hit geometry.
- The table reports or applies separator resize operations using column indexes and pointer positions.
- The table accepts viewport bounds so hit-testing remains correct while horizontally or vertically scrolled.
- The table does not import or reference WBS domain types.
- The table owns Iced child-tree state and component lifecycle.
- Column-width persistence is supplied through the adapter/application port; the component does not own the workbook lifecycle.
- Feature-specific cell widgets and row actions are extension points owned by the adapter, not the component.

## WBS Adapter

The WBS table adapter:

- Maps hierarchy codes and attribute values into generic rows and cells.
- Supplies the existing column widths and editor state.
- Keeps hierarchy indentation and read-only hierarchy-code rendering feature-specific.
- Continues to emit existing application messages for editing and row actions.

## Invariants

- One width exists per column.
- Minimum width remains enforced.
- Border geometry remains separate from separator geometry.
- A click on a cell does not inadvertently start a resize.
- The common component produces no domain mutation.

## Usage Shape

A feature adapter supplies generic `TableColumn` values and rows to `stdwidget_table`, then maps component resize messages to the feature's existing application messages. The adapter may customize each header and cell element, but it must not reconstruct common borders, separators, or resize hit geometry.
