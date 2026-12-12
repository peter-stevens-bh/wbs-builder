Define the separation

1. WorkPackageData: ID, abstract, description, and other attributes.
- Node<WorkPackageData>: parent and children.
-Initially keep hierarchy_code in the attributes for import ordering and display.
-Introduce a WBS wrapper

2. Add WorkBreakdownStructure owning tree_struct::Tree<WorkPackageData>.
- Expose root, parent, children, and top-down traversal.
- Derive parent/child IDs from nodes rather than storing duplicate relationships.
- Start with a struct; introduce a trait only if multiple implementations are needed.
-Change tree construction

3. Preserve numeric sorting and existing error detection.
Assemble NodeBuilder<WorkPackageData> nodes.
Call .build() only when construction finds no errors.
Test ordering, relationships, multi-segment roots, and invalid input in memory.
Switch import and application storage

4. Return the WBS from workbook import.
Store it in the application instead of Vec<WorkPackageRef>.
Keep workbook tests as integration tests.
Switch the view

5. Render through tree traversal.
Calculate indentation from actual tree depth, not code length.
Remove the old representation

6. Remove Rc, RefCell, Weak, and stored relationship fields.
- Keep WorkPackage focused on attributes.
- Update documentation and run tests plus the WebAssembly check.
- This makes tree_struct the sole owner of tree relationships, without maintaining two parallel trees.