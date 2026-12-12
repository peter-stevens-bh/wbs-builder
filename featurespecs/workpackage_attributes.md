mplementation steps
1. Introduce generic attributes

Add attribute names to the WBS and values to packages.
Initially represent the existing Abstract and Description fields as attributes.
Provide named attribute lookup through the WBS.
2. Remove fixed fields and UUIDs

Remove abstract_text and description.
Replace UUID-based node lookup with hierarchy-code lookup, giving WorkPackageData exactly the two requested fields.
Update the WorkPackage trait and relationship methods.
Leave tree construction and hierarchy validation unchanged.

3. Generalize workbook import

Recognize the required Hierarchy Code column by its header, regardless of position.
Treat every other named column as an optional attribute.
Accept hierarchy-only workbooks and empty attribute cells.
Reject duplicate or blank attribute headers explicitly.
Preserve attribute order and values when sorting packages.
4. Render arbitrary attributes

Replace the hard-coded Abstract display with generic attribute columns.
Always show hierarchy codes, including when there are no attributes.
Preserve existing hierarchy indentation and traversal.
5. Allow adding attributes in the application

Add an “Add attribute” action accepting a name.
Reject empty or duplicate names.
Add an empty value to every existing package.
Provide editing of individual attribute values.
Keep schema changes centralized in the WBS.
6. Validate and document

Test hierarchy-only imports, custom columns, empty values, invalid headers, and value alignment after sorting.
Test adding attributes without changing tree relationships.
Update workbook-format documentation.
Run Rust tests, formatting, and the WebAssembly check.
Important trade-off: removing UUIDs makes hierarchy codes the lookup identity. Changing a hierarchy code later would therefore also change that identity; stable identity during renumbering would require retaining a separate ID outside these two fields.

