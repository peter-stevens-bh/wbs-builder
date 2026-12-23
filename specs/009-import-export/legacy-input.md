# Import and export in .json, .xml and .yml

As a user I want to be able to import and export a WBS in common formats like
`.json`, `.xml` and `.yml`.

## Clarification

The WBS consists of:

1. Work packages
2. Attribute definitions

Exporting a WBS is done via the menu bar using **File > Save** or
**File > Save As...**. In the exporting dialog, the user may select `.json`,
`.xml`, and `.yml`.

When importing a WBS with a current WBS, the user is asked whether the current
WBS should be saved. If so, the export dialog is opened to save the WBS first.
No follow-up action is performed.

## Acceptance criteria

1. A WBS may be empty; exporting creates a valid file, and importing it also
   succeeds.
2. A WBS should always be consistent: all attributes used in work packages
   should exist in the definitions.
3. An inconsistent WBS should be rejected.
