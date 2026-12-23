# Feature Specification: import-export

**Feature Branch**: `009-import-export`

**Feature Number**: `009`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-23

**Status**: Requirements agreed

**Input**: User description: "Import and export complete WBS data in JSON, XML, and YAML formats with atomic consistency validation and Save/Save As workflows"

## Outcome

**File > Open** opens complete native WBS files in JSON, XML, or YAML.
**File > Import** remains Excel-workbook-only. Native files are saved using
**File > Save** or **File > Save As**; there is no separate Export workflow.

## Workflow route

This feature uses the full Spec Kit route. It includes persistent file formats
and schema versioning, three native formats, file I/O, whole-file consistency
validation and replacement, and native/browser workflows. These factors trigger
workflow-triage hard escalation. This requirements approval does not create or
approve a plan, tasks, or implementation.

## Scope

### In scope

- Open `.json`, `.xml`, `.yaml`, and `.yml` native WBS files.
- Accept YAML extensions case-insensitively.
- Save complete WBS data using **File > Save** and **File > Save As** in those
  formats.
- Persist work packages and attribute definitions, including their UUID
  identities.
- Include an explicit schema version in every native file.
- Read, parse, and validate the complete file before changing current state.
- Replace work packages and definitions together after successful validation.
- Protect the current WBS when opening fails or is cancelled.
- Prompt before opening when the current WBS has unsaved changes.
- Support valid empty WBS files.
- Preserve existing Excel-only Import behavior.

### Out of scope

- Excel conversion through **File > Open**.
- Native JSON, XML, or YAML through **File > Import**.
- A separate Export menu or workflow.
- Automatic repair, normalization, or UUID reassignment for invalid native
  files.
- Migration of older schema versions during this feature; older or unsupported
  versions are rejected.
- Workbook export through **Save** or **Save As**.

### Existing behavior preserved

- **File > Import** continues to accept Excel workbooks.
- A failed Import or Open does not partially replace current data.
- Existing menus, views, and editing behavior remain available after
  cancellation or failure.

## User scenarios

### User Story 1 - Open a complete native WBS (Priority: P1)

As a WBS user, I can open a native JSON, XML, or YAML file and replace the
current WBS only after the complete file has passed validation.

### User Story 2 - Save a complete native WBS (Priority: P1)

As a WBS user, I can save the complete WBS and its definitions in a native
format using Save or Save As.

### User Story 3 - Protect unsaved work (Priority: P1)

As a WBS user, I can decide whether to save, discard, or retain my unsaved
current WBS before another file is opened.

## Acceptance criteria

### AC-1: Open native formats

**Given** the user has a native WBS file in JSON, XML, `.yaml`, or `.yml`
format,  
**When** the user selects **File > Open** and chooses that file,  
**Then** the application reads and opens the complete WBS.

**Given** the native-file extension differs only in letter case,  
**When** the user opens it,  
**Then** the extension is accepted.

### AC-2: Import remains Excel-only

**Given** the user selects **File > Import**,  
**When** the file picker is shown,  
**Then** only supported Excel workbook input is offered or accepted; native
JSON, XML, and YAML files are not imported through this command.

### AC-3: Save and Save As

**Given** a WBS is available in memory, including an empty WBS,  
**When** the user selects **File > Save** or **File > Save As** and chooses
JSON, XML, YAML, or YML,  
**Then** the application saves the complete WBS, work packages, attribute
definitions, UUIDs, and current schema version in that format.

No separate Export action is required.

### AC-4: Schema version

**Given** a native file contains the current supported schema version in valid
form,  
**When** it is opened,  
**Then** schema validation continues.

**Given** the schema version is missing, malformed, or unsupported,  
**When** the user opens the file,  
**Then** opening is rejected with a user-readable error and the current WBS
remains unchanged.

Newly saved files always use the current schema version.

### AC-5: Stable UUID identity

**Given** a valid native file contains work-package and attribute-definition
UUIDs,  
**When** it is saved and later reopened,  
**Then** those UUID identities are preserved.

**Given** any required UUID is missing or invalid, or a UUID is duplicated
within the same entity kind,  
**When** the file is opened,  
**Then** opening is rejected; the application does not assign replacement UUIDs
or alter the current WBS.

Equality between a work-package UUID and an attribute-definition UUID does not
by itself invalidate the file.

### AC-6: Whole-file validation and replacement

**Given** a valid native file,  
**When** the user opens it,  
**Then** the application replaces the current work packages and attribute
definitions together as one operation.

**Given** any part of a native file is invalid, unreadable, or inconsistent,  
**When** opening is attempted,  
**Then** no part of the current WBS changes.

The application never displays a combination of the old and newly opened data.

### AC-7: Consistency validation

Opening is rejected, leaving the current WBS unchanged, if the file contains
any of the following:

- Duplicate work-package UUIDs.
- Duplicate attribute-definition UUIDs.
- Duplicate hierarchy codes.
- Invalid hierarchy codes.
- Missing hierarchy parents or an otherwise invalid hierarchy.
- Work-package values referencing missing attribute definitions.
- Values violating the constraints or value semantics of their definitions.
- A structurally invalid or incomplete native representation.

### AC-8: Empty WBS

**Given** the current WBS is empty,  
**When** the user saves it,  
**Then** a valid native file representing the empty WBS is created.

**Given** a valid native file representing an empty WBS,  
**When** the user opens it,  
**Then** the empty WBS replaces the current WBS successfully.

### AC-9: Unsaved WBS before Open

**Given** the current WBS has unsaved changes and the user selects Open,  
**When** the operation is initiated,  
**Then** the application asks the user to choose **Save**, **Don't Save**, or
**Cancel**.

- **Don't Save** continues to Open.
- **Cancel** stops Open and keeps the current WBS unchanged.
- **Save** starts the normal Save/Save As workflow.

The unsaved-changes prompt is shown before the Open file picker. The actions
are ordered **Save**, **Don't Save**, **Cancel**, with initial focus on
**Save**. Escape behaves as Cancel. Don't Save proceeds to the picker without
changing the current WBS; Cancel stops before a picker is shown.

### AC-10: Continue or stop after successful save

**Given** the user chose **Save** in the unsaved-WBS prompt and saving completes
successfully,  
**When** saving finishes,  
**Then** the application explicitly asks whether to **Continue Opening** or
**Stop After Saving**.

**Given** the user chooses **Continue Opening**,  
**When** the choice is applied,  
**Then** the selected native file is opened.

**Given** the user chooses **Stop After Saving**,  
**When** the choice is applied,  
**Then** the Open operation stops, the saved WBS remains current, and no file is
replaced into the application.

The prompt retains the approved explicit action labels **Continue Opening** and
**Stop After Saving**. Continue Opening is initially focused; Escape behaves as
Stop After Saving.

### AC-11: Save failure or cancellation before Open

**Given** the user chose **Save** before opening,  
**When** Save or Save As is cancelled or fails,  
**Then** the Open operation stops and the unsaved current WBS remains available
without data changes.

### AC-12: Cancel or fail while opening

**Given** the user cancels the Open file picker or the selected file cannot be
read, parsed, or validated,  
**When** opening ends,  
**Then** the current WBS remains unchanged and the application remains usable;
failures provide a user-readable explanation.

## Key entities

- **Native WBS file**: A versioned JSON, XML, or YAML representation containing
  the complete WBS.
- **Work package**: A hierarchy item with a UUID, hierarchy code, and
  definition-keyed values.
- **Attribute definition**: The ordered, UUID-identified definition describing
  an attribute and its validation semantics.
- **Schema version**: The explicit supported format version used to interpret
  and validate a native file.

## Open assumptions

- “Empty WBS” means a valid WBS with no work packages and no attribute
  definitions.
- Save without an existing file association follows the Save As interaction.
- Save As cancellation or failure preserves the existing association, current
  WBS, and dirty state.
- A missing or unsupported extension is not silently treated as another
  supported format.
- Where a browser download cannot prove completion, the application presents
  the download request as successful handoff but does not claim a verified
  save, clear dirty state, or show the post-save continuation prompt.
- In that browser fallback, Save As (including unnamed Save) first uses an
  application dialog to choose a filename and JSON, XML, or YAML format.
  Cancellation makes no change; the selected name and format are used for the
  Blob download handoff.
- Custom confirmation and error dialogs follow the application's modal,
  keyboard, initial-focus, focus-restoration, and screen-reader rules. Native
  file pickers retain platform accessibility behavior.
- Definitions and work-package values must use equivalent content and
  consistency semantics in JSON, XML, and YAML.
- Save failure leaves the current in-memory WBS intact.

## Deferred

- Migration of older schema versions.
- Broader portability or schema compatibility guarantees beyond the supported
  current version.
- Excel persistence through the Save/Save As workflow.
- Automatic recovery of malformed or partly valid files.

## Approval

- [x] The user has agreed to this complete scope and these acceptance criteria.
- Approval statement: The user explicitly approved the complete proposed scope
  and acceptance criteria, including the Save/Don't Save/Cancel workflow and
  the same-kind UUID uniqueness rule.
- Approval recorded: 2026-12-23.

