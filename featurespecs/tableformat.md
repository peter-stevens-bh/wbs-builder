# Formatting of the table
1. The table should have a border, same color as the columns, just alittle thicker
2. I should be able to edit a cell by simply clicking the cell, and the selected character should be the place where the cursor is at the moment of selecting.
3. Editing stops when another cell is clicked, or esc is pressed
4. resizing should occur when the column seperator is clicked and dragged
5. the current blue drag handles for column resizing should be removed.
6. undo of cell edits should be supported
7. Right-clicking a row opens a context menu with "New parent" and "Add child".
8. "New parent" inserts a new node as the parent of the selected node. The
   selected node and its existing descendants move under the new parent; its
   siblings remain where they are.
   This action is available on every row, including the root. Refresh the
   table and select the new node.
9. "Add child" inserts a new node as the first child of the selected node.
   Refresh the table and select the new node.

## Implementation plan

### Confirmed behavior

- **New parent:** replace the selected node in its current position with a new
  node, then make only the selected node its child. Preserve its descendants
  and leave its siblings in their original positions. For the root, the new
  parent becomes the new root and the former root becomes its child.
- **Add child:** insert a new first child of the selected node, immediately
  below it in preorder.
- The new parent takes the selected node's former hierarchy code; the selected
  node becomes child `1` under that code, and its descendants' codes follow
  the moved subtree. For example, `1.2` becomes `1.2.1`, and its descendant
  `1.2.3` becomes `1.2.1.3`.
- Renumber affected siblings and descendants when needed to preserve hierarchy
  order. Select the inserted node after either command.
- Clicking another cell commits an active edit; Escape discards its draft.
  Undo covers committed cell edits; undo while editing applies to the draft.
  Inserting rows is not itself an undoable operation.

### 1. Domain insertion and hierarchy codes

Files: `../src/model/work_breakdown_structure.rs`,
`../src/model/hierarchy_code.rs`.

1. Add domain operations to wrap a specified node in a new parent and to insert
   a first child under a specified node. Return the inserted node's code.
2. Derive child codes from the parent, update the wrapped subtree or renumber
   affected siblings and descendants consistently, and preserve sibling order,
   values, and the single-root invariant. Construct a candidate tree before
   replacing the existing tree; report invalid targets and numeric overflow
   without mutation.
3. Give the new node one empty value per existing attribute. Preserve existing
   nodes' attribute values and relationships except for the selected node's
   new parent.
4. Return or otherwise expose old-to-new code mappings so selection and cell
   edit history can continue to identify the same nodes after renumbering.
   Apply each mapping once to a pre-insertion code: a new code can also be
   another mapping's old code.

### 2. Cell editing and undo

Files: `../src/view/wbs_table.rs`, `../src/app.rs`, `../src/startup.rs`,
`../src/ui/mod.rs`.

1. Replace double-click editing with single-click editing of attribute cells.
   Deliver the initiating pointer position to the text input so the caret lands
   at the clicked character, including after scrolling; preserve text selection
   and native input shortcuts. Keep hierarchy codes read-only.
2. Route a click on another cell through a commit of the current draft before
   starting the next edit; Escape discards only the active draft. Keep existing
   Enter-to-save behavior and prevent menu, focus, and browser keyboard handling
   from losing edits or intercepting text-input shortcuts.
3. Record committed cell changes as undo entries with node, attribute, old
   value, and new value. Wire the existing Edit > Undo command and its keyboard
   shortcut to undo the most recent committed cell edit. Implement draft undo
   for the active text input as needed; do not record cancelled or unchanged
   drafts as committed edits.
4. Preserve valid edit history through row insertion by applying the returned
   code mapping. Clear history on successful workbook replacement; failed or
   cancelled imports must leave the current workbook and history unchanged.
   Surface errors rather than silently dropping an undo.

### 3. Table border and resizing

File: `../src/view/wbs_table.rs`.

1. Draw an outer border in the same color as the column separators, with a
   thickness greater than the separator thickness. Keep header and body aligned
   and the border visible in the scrollable table.
2. Remove blue header handles and make the actual column separator the resize
   hit target, with a horizontal-resize cursor. Preserve the existing minimum
   width, drag release and focus-loss behavior, and width persistence across
   view switches and attribute additions.
3. Verify separator hit testing at narrow widths and while scrolled horizontally;
   clicking a cell near a separator must not inadvertently start a resize.

### 4. Row context menu and selection

Files: `../src/view/wbs_table.rs`, `../src/view.rs`, `../src/app.rs`,
`../src/ui/mod.rs`, `../web/bootstrap.js` if browser context-menu suppression
is needed.

1. Right-click a row to select it and show a contextual menu with **New parent**
   and **Add child**. Both actions are available on the root. Dismiss the menu
   on Escape, outside click, or action. Ensure the browser's native menu does
   not obscure the application menu.
2. Resolve the selected node at action time, call the appropriate domain
   operation, refresh the table and org chart, and select the new
   node. Keep the viewport, column widths, and unaffected data intact. If a
   pending edit or insertion fails, report the error and do not lose the draft
   or partially modify the tree.
3. Coordinate context-menu interaction with active editing and undo so a
   committed edit is associated with the correct node even if codes change.

### 5. Verification and documentation

1. Add focused model tests for both actions, wrapping the root and a non-root
   node with siblings and descendants, adding a child to a node with existing
   children, multi-segment roots, code collisions, descendant renumbering,
   overflow, and unchanged trees on errors.
2. Add application tests for commit versus cancel, caret and selection routing,
   undo ordering and code remapping, successful versus failed imports, context
   menu actions, and width preservation.
3. Run `cargo fmt --all -- --check`, `cargo test --locked`,
   `cargo check --locked --target wasm32-unknown-unknown`,
   `cargo clippy --locked -- -D warnings`, and `trunk build --locked`.
4. Smoke-test on Windows and in a browser: click positions within text, switch
   cells, Escape, undo, separator drags, horizontal scrolling, both insertion
   actions on root and non-root rows, selection, and the refreshed tree view.
5. Update `../README.md` to document the new editing, undo, resizing, and
   insertion workflows and their in-memory persistence limits.