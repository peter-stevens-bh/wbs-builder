# describes feature to be able to switch from grid view, which is current, to a tree view
In the view menu there should be a menu item that allows to switch from grid view to a box view, like an org chart

In the orch chart we will currently show the first attribute in the middle of each box, and the hierarchycode on the bottom left. Children will be shown below the parent in the usual way. Boxes have a blue line, and the connectors are white. 

Boxes are clickable, clicking a box will open a dialog allowing the user to change the attributes. The hierarchy code can not be changed

In the grid view the user is able to set the widht of each colum by dragging a column seperator.


Plan:
1. [x] Add view switching
Introduce Grid and Tree modes; Grid remains the default.
Add a checked View → Tree view toggle alongside Expanded.
Switching views preserves the WBS and attribute edits.
2. [x] Calculate org-chart layout
Use actual parent/child links, preserving sibling order.
Calculate subtree widths bottom-up.
Position parents above and centered over their children.
Support horizontal and vertical scrolling.
Test single-node, wide, and uneven trees for overlap and alignment.
3. [x] Render the tree view
Draw boxes with blue outlines and white connectors.
Center the first attribute value in each box.
Place the hierarchy code at the bottom-left.
When there are no attributes, show only the hierarchy code.
Use drawn connectors, avoiding the browser font issue.
4. [x] Add whole-package editing
Clicking a box opens a dialog containing all attributes.
Show the hierarchy code as read-only.
Save all values together through a WBS batch-update method, rebuilding only once.
Cancel/Escape leaves the package unchanged.
Changes appear immediately in both views.
5. [x] Add grid column resizing
Add draggable separators to column headers.
Apply each width consistently to its header and cells.
Enforce minimum widths and retain horizontal scrolling.
Preserve widths when switching views; append a default width when adding attributes.
Reset widths after a successful new import, not a failed one.
6. [x] Validate and document
Test switching, layout, batch editing, cancellation, and resizing limits.
Verify both views with the same workbook on native and WebAssembly.
Update usage documentation and run build/test checks.
Keep outside this feature: zoom, collapsing branches, moving nodes, changing hierarchy codes, and file export.

Validation: Native and browser smoke checks passed with import_valid.xlsx, including
view switching, chart appearance, package Save/Cancel/Escape, and column dragging.
Rust tests, startup-controller tests, formatting, native/WebAssembly builds, and Clippy
were checked. The existing unrelated Clippy warnings remain.