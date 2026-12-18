# As a user I want to be able to modify attribute definitions in a central place for the current project
As a user I want to be able to click "Edit" and then "Attributes". After which a dialog opens with a vertical table showing the current attributes.

I can add and remove attributes, as well as change the name. Adding can be done by right clicking current cell, and click "Insert", which will insert a row below. To remove an attribute, I right click the current cell, and click "Remove". 

I can also define the type of the attribute:
- General
- Text, specify min and max length
- Integer, speciy range
- Number, specify precision and range
- Currency, in which as currency has to be selected, as well as a format to be used in presentation
- Choice, in which case a comma seperated list of choices has to be entered
- Yes/No.

The order of the attributes can be changed by drag/drop 
The attributes are part of the project, and can be exported in json and imported from json, these choices are available in the dialog. 

Work-package attribute values are stored in a `HashMap` keyed by a strongly
typed attribute ID backed by a GUID.

Attributes are displayed in attribute-definition order in every view. Reordering
the definitions changes their display order. In the WBS table, use a checkbox
for yes/no and a pick list for choice.

Use Iced components, use consistent styling.

New iced components should be componentized using port/adapter. See wbs_table

## Date attribute — draft

- Store date values internally as strings in ISO date format (`YYYY-MM-DD`).
- Use the Gregorian calendar for years 0001 through 9999; impossible dates,
  including 1900-02-29, are invalid.
- Present dates using a short, medium, long or custom format. Short, medium
  and long follow the device or browser locale, including localized month names.
  Custom formats support `d`, `dd`, `mm`, `mmm`, `yy` and `yyyy`, and may omit
  date parts; separators - and / are allowed. New Date definitions
  default to medium presentation. Presentation does not change the stored date.
- Custom tokens are lowercase and each date component may appear at most
  once. Separate components with a single `-` or `/`; `mmm` uses the
  locale's abbreviated month name. No other characters or literals are allowed.
- Localized presentation always uses the Gregorian calendar, even when the
  device locale specifies another calendar.
- Date entry should behave as in Excel, using locale rules independently of the
  selected presentation format. Accept complete numeric dates in local order,
  dates with day and month but no year (using the current year), and dates
  using month names or abbreviations.
- Interpret two-digit years using the device's regional settings where
  available; require a four-digit year when those settings are unavailable.
- For definition settings, accept numeric dates in local field order separated
  by `/`, `-` or `.`, unambiguous ISO `YYYY-MM-DD`, and localized full or
  abbreviated month names before or after the day. Bounds and defaults are
  stored as ISO dates. The Windows regional cutoff is used when available;
  other platforms currently require four-digit years.
- A Date definition can specify optional, inclusive minimum and maximum dates.
- Empty dates are allowed; a definition can specify an optional default date.
- Definition changes reject out-of-range existing values atomically, reporting
  affected work packages. Date value entry and Date-column import remain
  unavailable until their respective implementation steps.
- When importing a date-time cell for a Date attribute, discard the time and
  retain the date. Reject the import for an invalid or out-of-range date.

The remaining Date requirements are not yet settled; this section is a draft.

## Clarified requirements

- Definitions can be created without importing a WBS. When a WBS is imported,
  attribute names not already present in the definitions are added with type
  **Text**. Existing definitions remain unchanged; imported values that
  conflict with a definition are set to its default value, except Date values,
  for which invalid or out-of-range imports are rejected as specified above.
- **Add attribute** remains as a shortcut and opens the definitions dialog.
  The dialog has at least five columns: name, type, format, optional settings
  such as choices, and default value.
- The new attribute editor replaces the current definition editor and deals
  only with attribute definitions. Editing work-package values is separate.
- Changes are staged until Save; Cancel/Escape discards the draft. Undo/redo
  for definition edits is deferred to a later feature.
- Removing an attribute requires confirmation and also removes its work-package
  values. Otherwise, definition changes preserve existing values. A type or
  constraint change that requires conversion is rejected with an error if
  existing values cannot be converted; no partial change is applied.
- Saving a range change is rejected if existing values fall outside the new
  range. The error identifies the violating work packages; the user must
  resolve those values before saving the settings.
- Each attribute has a show/not-show option controlling its table column.
  Hiding an attribute does not remove its definition or values.
- Empty values are allowed. Yes/No defaults to No. Minimum and maximum bounds
  are optional and inclusive. Use regional settings.
- Each type has its own definition and applicable settings. Currency
  definitions include a currency and precision; Number definitions include
  precision but do not specify a currency.
- Number and Currency round to their specified precision, with midpoint values
  rounded away from zero. Choice parsing is case-insensitive.
- Number precision is 0–9 decimal places and defaults to 2. Number entry and
  display use the device or browser locale; numeric workbook cells are
  locale-independent. Validate the original Number value against the inclusive
  range before rounding it. If the rounded value falls outside the range,
  reject it with an explanation and keep the draft.
- Currency uses an ISO 4217 currency, initially USD, with precision of either
  0 or 2 decimal places (initially 2). Users choose symbol or ISO-code presentation; placement,
  separators, and negative signs follow the device or browser locale. Entry
  accepts localized numbers with or without the displayed symbol or code.
  Currency definitions do not have minimum or maximum settings.
- Choice lists contain one or more comma-separated, non-empty entries. Trim
  entries and reject case-insensitive duplicates; commas cannot occur inside
  an entry. Trim input and match it case-insensitively, storing the configured
  spelling. Both value editors include an empty option to clear a value.
- Text lengths count Unicode scalar values. Integer values are signed 64-bit
  whole numbers. Empty Yes/No values remain empty until edited; an unchecked
  checkbox represents both empty and No, and new Yes/No definitions default to No.
- Default values are configured per attribute. As a temporary step toward the
  replacement editor, Integer, Yes/No, Choice and Number settings are edited
  in a child dialog opened using the row's Settings button or parameter cells,
  or F3 for the selected row; Apply stages them and the parent Save commits them.
- Integer values can be converted to Number and Currency. For conversion to
  Yes/No, `1` and `true` convert to Yes, while `0` and `false` convert to No.
- JSON import and export cover complete definitions, including their attribute
  IDs, stable descriptive type names, visibility, defaults and type-specific
  settings, only. An unknown type makes the file corrupted: report the
  unrecognized type name and the location of its value in the file (line,
  column and JSON path), without changing saved definitions, the draft or
  work-package values.
  Import and export operate on saved definitions, not the draft. Successfully
  opening a JSON file replaces the saved definitions, not the current values,
  including values whose definitions are absent from the file. It also
  replaces any open draft with the imported definitions. Opening a nonexistent
  file has no impact on current settings.
- Tree view shows the hierarchy code and the first visible attribute. Column
  widths are not impacted by the attribute editor and follow their attributes
  when definitions are reordered.
- The whole-package value editor uses the same typed controls as the table.
- For now JSON is the only persistence. Editing or exporting definitions does
  not change the source workbook.

## Consistency review

- The current WBS stores an ordered list of attribute names and a parallel list
  of string values on each work package. Migrate values to the ID-keyed map;
  retain ordered definitions separately because a `HashMap` does not provide
  the required display order.
- Workbook imports currently create untyped string attributes, including empty
  values. New definitions must be reconciled with existing definitions and
  existing work-package values.
- The existing **Add attribute** action only adds a name; the current
  `AttributeEditor` also supports editing individual values and whole work
  packages. Replace the definition-editing workflow with the new editor while
  keeping value editing separate.
- The Edit menu currently contains Undo and Redo, not Attributes. Undo history
  identifies value edits by attribute name, and grid column widths are tracked
  by position. Schema changes must account for existing value-edit history and
  the specified column-width behavior without implementing definition undo/redo.
- Explicit attribute removal deletes its values, whereas JSON definition
  replacement leaves current values intact. These operations need distinct
  handling.
- Tree view currently uses the first attribute as the work-package label. It
  must instead use the first visible attribute alongside the hierarchy code.
- The current project exists in memory after workbook import; project save/open
  and workbook export are not implemented. Definitions must also exist without
  a WBS. JSON definition export does not persist work-package values.

## Open decisions and ambiguities

Resolve each issue when its implementation slice is reached; earlier slices
must not assume an answer or silently discard data.

1. **Existing values:** Define any remaining conversions and the handling of
   existing values that violate other changed constraints.
2. **Value semantics:** Define the behavior and controls for **General**.
3. **JSON interchange:** Define the versioned format and how imported IDs are
   matched to retained values. Specify behavior for other invalid files and
   cancellation.
4. **Dialog interaction:** Define any additional columns, the default type and
   constraints for a new row, insertion when there are no rows, and whether
   clicking outside a cell changes selection. Provide keyboard-accessible
   alternatives for context-menu actions and drag/drop reordering. Decide how
   validation errors are presented and how focus is restored.
5. **Other views:** How should column widths be handled when definitions are
   hidden or removed?

## Implementation plan: vertical slices

Implement the slices in order. Each slice must leave the application usable and
include its model, application, and Iced adapter changes together, plus focused
automated tests and a runnable user scenario. Expose only completed actions and
types; unsupported input must be reported rather than silently altered. Preserve
existing grid and tree value editing, workbook import, and applicable cell-edit
undo throughout. Definition undo/redo remains out of scope. Use framework-neutral
models and Iced components under `src/ui/components` following the WBS table
port/adapter pattern. Resolve outstanding decisions only when the affected slice
is reached.

1. **Open and inspect definitions.** Add **Edit > Attributes** and a read-only
   definitions dialog showing the existing ordered workbook attributes; it also
   opens without a WBS and shows an empty list. Keep the existing Add attribute
   workflow until its replacement works in slice 2.
   - Verify: open and close the dialog with and without a workbook; confirm
     workbook names and order match the grid and no data changes.
2. **Add and save Text definitions.** Introduce independently owned ordered
   definitions with GUID-backed IDs and migrate work-package values to the
   ID-keyed map in the same slice. Add draft insertion below the selected row
   through the context menu, an accessible alternative and an empty-list
   action, name validation, Save and Cancel/Escape. Route **Add attribute** to
   the new dialog and reconcile workbook imports by name, preserving existing
   definitions and adding new names as Text.
   - Verify: add with and without a WBS; Save updates the grid, Cancel leaves
     it unchanged, and an invalid name reports an error. Reimport a workbook and
     check IDs, values, order, relationships, and existing value-edit behavior.
3. **Rename a definition.** Edit and save a name without changing its ID or
   replacing work-package values; reject invalid or duplicate names. Keep
   existing value-edit history coherent without adding definition undo/redo.
   - Verify: rename a populated attribute, inspect both views and existing
     values, then cancel a second rename and test name-validation failures.
4. **Remove a definition.** Add the row context-menu Remove action and
   confirmation. Apply confirmed removal and associated value deletion only
   when the draft is saved; canceling confirmation or the draft changes nothing.
   - Verify: remove a populated attribute and confirm its values are gone;
     exercise both cancellation paths and check other values and tree links.
5. **Show and hide attributes.** Add the visibility option and use it to
   control grid columns; Tree view shows the code and first visible attribute.
   Retain hidden definitions and values.
   - Verify: hide and show a populated attribute, switch views, and confirm its
     values return unchanged; also check a table with no visible attributes.
6. **Reorder definitions.** Add drag/drop ordering with a keyboard-accessible
   alternative. Grid and other attribute displays follow the definition order;
   widths stay attached to their attributes. Starting a column resize saves
   an active cell edit; an invalid edit remains open and prevents resizing.
   - Verify: resize and reorder columns, switch views, cancel a reorder, and
     confirm values, widths, and the Tree label follow the correct attributes.
7. **Text constraints and defaults.** Add per-attribute default values and Text
   minimum/maximum length settings, with empty values allowed. Validate
   settings and existing data on Save; reject invalid changes atomically and
   identify affected work packages. Apply defaults to conflicting workbook
   values.
   - Verify: save valid and invalid boundaries with multiple work packages,
     confirm errors identify offenders and preserve data, and import a workbook
     with a conflicting value to check its configured default.
8. **Yes/No type.** Add its definition, default, conversion rules, and
   checkbox editing in both grid and whole-package editor. Invalid conversion
   rejects the saved settings without partial updates.
   - Verify: convert `1`, `0`, `true`, and `false`; reject an unconvertible
     value; edit with both controls; check default No and workbook fallback.
9. **Integer type.** Add its definition, optional inclusive range, default,
   and value editing/validation in both views. Reject invalid existing values
   on Save and show the affected work packages.
   - Verify: test empty values, range endpoints, out-of-range values, a rejected
     range change, and workbook default substitution.
10. **Number type.** Add Number precision, optional inclusive range, regional
    entry/display, and Integer-to-Number conversion; round midpoints away from
    zero. Integrate both value editors and workbook validation.
    - Verify: check positive and negative midpoint rounding, boundaries,
      conversion, failed conversion without partial changes, and locale display.
11. **Currency type.** Add currency selection, format, precision, regional
    display, and Integer-to-Currency conversion; use the same rounding rule.
    Integrate both value editors and workbook validation.
    - Verify: check configured currency/format, positive and negative rounding,
      conversion, validation errors, and default substitution.
12. **Choice type.** Add choice definitions and case-insensitive parsing,
    defaults, and pick lists in both value editors. Validate changes against
    existing values without silently replacing them.
    - Verify: edit and import choices using different letter cases, reject an
      invalid value appropriately, and confirm the configured default is used
      for conflicting workbook values.
13. **General type.** Clarify its semantics and conversion rules when this
    slice is reached, then implement its definition, editing, validation, and
    workbook behavior end to end.
    - Verify: exercise the agreed valid and invalid values, conversions,
      defaults, and both value editors.
14. **JSON definitions interchange.** Add versioned import/export with IDs,
    order, visibility, types, settings, and defaults for native and browser.
    Export saved definitions; a successful import replaces saved definitions
    and the draft while retaining all existing work-package values.
    - Verify: round-trip complete definitions and IDs; import with matching and
      missing IDs; confirm values remain; test missing, invalid, and canceled
      files without changing state. An unknown type reports its name, line,
      column and JSON path, with no partial import.

For each slice, run the focused tests and formatting, update directly affected
documentation, and check the new interaction on the target platforms. At the
end run the existing suite, WASM check, Clippy, and native/browser interaction
checks across the complete workflow.
