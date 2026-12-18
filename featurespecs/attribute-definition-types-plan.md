# Attribute definition type skill: impact and plan

## Purpose and scope

Assess [the attribute definition type skill](../.github/skills/attribute_definition/skill.md)
against the current application and plan an incremental alignment. This is a
plan, not approval to begin implementation. The decision to replace the editor
supersedes the current editor layout in the
[attribute editor specification](attribute_editor.md); other existing
requirements remain in force unless changed explicitly.

## Decided: type and definition

An **attribute type** is a scalar kind, such as Integer, Number, String,
Boolean, Currency, Date or Choice. An **attribute definition** selects a type
and adds its own type-specific parameters. For example, two Integer definitions
may have different bounds and defaults; changing one definition does not change
the other.

This matches the current per-definition ownership model: there is no separate
catalog of named, reusable configured types to design or migrate. Current Text
and Yes/No correspond to String and Boolean; changing their displayed names is
not part of this decision. Date is not implemented. Choice currently supports
one selection.

Each type has its own Rust source file; all type files belong in one folder.
This is a source-organization requirement, not a requirement for separate
persisted files.

Each type's Rust definition exposes a descriptive, developer-maintained stable
name. An attribute definition includes a reference to its type by that name for
future JSON interchange. This type name is distinct from the user-defined
attribute name and from a display label. Developers must not change a published
type name. The agreed names are `text`, `boolean`, `integer`, `number`,
`currency` and `choice`; the JSON representation still needs to be specified.

## Current implementation and impact

| Skill concern | Current implementation | Impact |
| --- | --- | --- |
| Types and settings | [`AttributeType`](../src/model/attribute_definition.rs) has Text, Yes/No, Integer, Number, Currency and Choice variants. Integer, Yes/No, Choice and Number delegate settings and normalization to their own implementations; Text and Currency remain in the shared file. Choice is a single selection; Text and Yes/No are the closest equivalents to string and boolean. | Refactor the remaining types one at a time into individual implementations, preserving behavior. Additional types such as Date follow later. |
| Definitions and identity | [`AttributeDefinition`](../src/model/attribute_definition.rs) combines a unique ID, name, type and settings, visibility and default. [`AttributeDefinitions`](../src/model/attribute_definition.rs) maintains their order and checks trimmed, nonempty, case-sensitive unique names. | Retain settings per attribute definition and allow different definitions to use the same scalar type independently. No separate configured-type catalog or type IDs are needed. |
| Type behavior | [`normalize_value`](../src/model/attribute_definition.rs) and settings methods implement validation and normalization independently of Iced. Type-specific presentation and input also occur in the [definitions editor](../src/ui/components/stdwidget_attribute_editor.rs), [value editor](../src/ui/components/stdwidget_value_editor.rs), [WBS table](../src/ui/components/stdwidget_wbs_table.rs) and [locale adapter](../src/ui/number_locale.rs). | Give each type its own implementation of a shared, UI-independent trait for loading and retrieving settings, creating editable settings state, and validating values. An Iced adapter renders the type-specific child dialog. Avoid a second source of validation; review workbook import and undo. |
| File organization | The shared definitions are in [`attribute_definition.rs`](../src/model/attribute_definition.rs); Integer, Boolean, Choice and Number have their own files in the corresponding folder. | Move each remaining type's implementation into its own Rust source file in that folder while preserving the public model exports. This does not require separate persisted files. |
| Edit UI | The [definitions editor](../src/ui/components/stdwidget_attribute_editor.rs) is a wide, horizontally scrolling table with staged Save/Cancel and error feedback. Integer, Yes/No, Choice and Number have temporary child settings dialogs. | Replace the current definitions editor with a new one. Give type-specific settings a vertical label/input layout, clear type identification, validation and help. Preserve existing definition-management capabilities, accessibility, modal behavior and staged Save/Cancel, not the current layout or implementation. |
| Existing data | The [WBS](../src/model/work_breakdown_structure.rs) validates existing values before applying changed definitions and reports affected package codes. [ProjectState](../src/app/project.rs) applies changes transactionally and updates compatible undo history. Imported invalid values use defaults. | Keep definition changes atomic and retain IDs, values, normalization and applicable undo. Validate affected work-package values for the changed definition without altering other definitions of the same type. |
| Removal | The current dialog confirms removal of an attribute definition **and its work-package values**; the [existing spec](attribute_editor.md) explicitly requires this. The skill prohibits deleting an in-use **type**. | These are different operations: preserve confirmed attribute-definition removal. The application has no user-facing operation to delete a scalar type; any future type-removal operation must honor the in-use restriction. |
| Documentation and impact | The [README](../README.md) explains current settings and conversion behavior; definitions have no user-facing description field. There is no pre-save impact preview. | Provide contextual parameter guidance. Decide whether user-authored descriptions and an impact summary are required, and define their storage and behavior before adding them. The skill says to *consider* a preview, not that it is mandatory. |
| Persistence | Definitions and values are currently in memory. JSON definition import/export is planned in [the editor spec](attribute_editor.md) but is not implemented. | Give each type a stable descriptive name included in serialized definitions. Do not assume existing persisted definitions can be migrated. Coordinate the remaining format and native/browser behavior with the existing JSON plan. |

## Decisions

1. **Files — decided:** One file per type refers to Rust source organization,
   not separate persisted type data.
2. **Type coverage — decided:** Refactor the currently implemented types one
   by one. Date is now the next approved type, before the remaining existing
   types. Define its remaining requirements before the affected slice; in
   particular, resolve the open Date decisions in the plan below. Decide
   separately whether Choice needs multiple selection and whether General is
   still needed; if multiple selection is needed, define storage, ordering,
   defaults, escaping and controls.
3. **Editor — decided:** Scrap the current attribute definition editor and
   create a new one, rather than adapting the existing editor. The layout and
   interaction details, description fields, help text versus tooltips and
   impact preview remain to be designed. Preserve keyboard accessibility and
   focus behavior.
   The Integer, Yes/No, Choice and Number settings dialogs are temporarily
   opened from the current editor and will move to the replacement editor.
4. **Type names — decided:** Future JSON definitions refer to the scalar type
   by a descriptive name included in each definition. The developer is
   responsible for keeping published type names stable. The names above are
   not user-editable attribute names or localized labels.

   **Persistence — decided:** Export the complete definitions, including IDs,
   type names and all settings, to JSON. A successful import replaces the
   existing saved definitions, as specified by the existing editor spec. An
   unknown type makes the file corrupted: report the unrecognized name and its
   location in the file. Do not apply any part of an invalid import.

   **Other persistence details — open:** Specify the JSON schema, how imported
   IDs match retained work-package values, and version handling. Preserve
   current in-memory data throughout a session; do not claim a persisted-data
   migration exists today.

## Implementation plan

1. **Settle decisions for each affected slice.** Record answers above in the
   relevant spec before the affected work. Define acceptance criteria for new
   types and the impact dialog before implementing them; these decisions do
   not block behavior-preserving refactoring of existing types. Preserve the
   distinction between changing or removing a definition and removing a scalar
   type; reconcile the skill's wording with the decided model.

2. **Refactor existing types one by one.** Start with Integer. Give each type a
   separate implementation of the common domain trait and its own file in the
   `attribute_definition` source folder. The shared definition and legacy
   dispatch remain available during migration so other types continue working.
   The Iced adapter renders the settings editor state returned by the trait;
   the parent opens the child dialog and owns cross-component coordination.
   After Integer, migrate the remaining types in separate slices.
   For each type:
   - Add focused regression tests only where missing for its settings,
     normalization, error messages, workbook defaults and conversions.
   - Implement settings retrieval/loading, editable draft creation and value
     validation on the type itself; preserve external imports, framework
     independence and value semantics. Define and document its stable
     descriptive type name separately from UI labels.
   - Run formatting and the relevant model, editor and application tests; check
     native and WebAssembly compilation before proceeding to the next type.
     Each slice must leave the application usable.

   This introduces no persistence or new supported types.

   **Progress:** The previous file-only split was discarded. Integer, Boolean,
   Choice and Number implement the shared trait and have temporary settings
   dialogs in the current editor. Text and Currency still use the existing
   implementation and have not yet been migrated. The agreed stable names are `text`,
   `boolean`, `integer`, `number`, `currency` and `choice`; the migrated types
   expose their names.
   The Rust tests and strict native and WebAssembly Clippy checks pass.
   Interactive verification of the child dialogs is still outstanding.

3. **Build a new definitions editor.** Design and implement a new Iced
   component instead of modifying the current editor's layout or implementation.
   Provide selection and management of definitions, type selection, and a
   type-specific settings dialog with the selected type, vertical label/input
   rows, contextual help and actionable validation errors. Preserve add, edit,
   rename, confirmed removal, visibility and ordering, including when no WBS
   is loaded. Changes remain staged until Save; Cancel discards them, and a
   failed save preserves inputs and project data. Route child messages and
   focus tasks explicitly; preserve keyboard access, modal guards and focus
   restoration. Replace the old editor when the new workflow is ready and
   remove the obsolete implementation. Show an impact summary if approved.

4. **Add Date incrementally.** Follow the Date plan below, beginning with
   definition creation and the child dialog. Its early slices deliberately
   expose only the completed subset; explicitly guard unsupported editing and
   import paths until their slices are complete. Add any other future type
   only after specifying its end-to-end behavior.

5. **Integrate persistence after specifying the remaining details.** Coordinate
   with the JSON slice in the existing editor spec. Define a versioned format
   and native/browser import/export of complete definitions, including
   attribute IDs, names, order, visibility, stable descriptive type names,
   defaults and all type-specific settings. On success, replace the existing
   saved definitions an
    draft while retaining work-package values according to
   the existing spec. Resolve every type name explicitly; treat an unknown type
   as a corrupted file and report the exact name, line and column of its value,
   and its JSON path. Preserve source locations during parsing rather than
   losing them before type validation. Validate the entire input before changing
   saved definitions, drafts or values; preserve state on failure or cancellation.

6. **Verify and document.** Run formatting, focused model/editor/workspace
   tests, the existing Rust test suite, native and WebAssembly Clippy/build
   checks, and interactive native and browser scenarios. Update the README and
   existing editor spec to match the approved behavior and mark unverified
   platform scenarios explicitly.

## Date implementation plan

The [Date specification](attribute_editor.md#date-attribute--draft) is the
source of requirements. Date values remain ISO `YYYY-MM-DD` strings internally;
the presentation format must never alter the stored date. The steps below are
ordered and separately testable. Do not silently use placeholder behavior in a
released path: until a capability is implemented, disable it or reject the
operation with an explanation, preserving project data.

1. **Create a Date definition and settings dialog.** Add a Date type in its own
   `attribute_definition` source file implementing the shared domain trait,
including ISO date-only validation for Gregorian years 0001–9999 and the
stable descriptive type name `date`. Add Date to the
definitions model and selector. New definitions have
   medium presentation, no bounds and an empty default. In the current editor,
   add a Date child dialog accessible from the row's Settings control and F3;
   show the type and staged Apply/Cancel, with keyboard focus and modal routing.
   Initially show only settings that actually work; add the remaining controls
   in later steps. Parent Save commits the definition and Cancel discards it.
   Support creation with or without a WBS, preserving IDs and other definitions.
   Prevent conversion of nonempty values, editing Date values, and importing
   into Date columns until their respective later steps; explain why rather
   than dropping data or substituting a default. In particular, do not allow
   the existing import fallback to silently accept unsupported Date values.
   Test creation, empty values, child and parent cancellation, modal routing,
   and preservation of existing data when unsupported actions are attempted.

   Implementation and automated checks are complete; interactive native and
   browser verification of the dialog and keyboard focus remains outstanding.

2. **Implement presentation settings.** Add short, medium, long and custom
   selection to the dialog, persisting the selected format per definition.
   Use locale-aware short/medium/long rendering; implement custom `d`, `dd`,
   `mm`, `mmm`, `yy`, `yyyy`, and `-` and `/` separators, including patterns
   that omit date parts. Reject invalid patterns with actionable feedback and
   preserve the draft. Determine the exact token grammar and locale/calendar
   behavior before implementing it; do not infer literal-text support that the
   updated spec no longer includes. Render ISO dates consistently in the WBS
   grid, tree and both editor workflows without changing their stored value.
   Test multiple locales, localized month abbreviations, invalid patterns,
   partial displays, changing formats and unchanged ISO values. Keep value
   entry/import guarded until their later steps.

   Implementation and automated checks cover presentation and draft staging;
   native and browser interactive verification remains outstanding.

3. **Implement bounds and defaults.** Add optional inclusive minimum and
   maximum and an optional default to the Date dialog. Build the localized
   date-entry parser shared with step 4, including numeric dates in local
   order, localized month names, omitted-year/current-year input and the
   specified two-digit-year cutoff and four-digit fallback. Normalize accepted
   dates to ISO before validating and storing them. Reject invalid calendar
   dates, inverted ranges and out-of-range defaults without losing draft
   input. On parent Save, validate existing values transactionally and identify
   affected work packages; changes to one definition must not affect another.
   Test inclusive boundaries, leap dates, defaults, invalid locale input,
   current-year behavior and unchanged project state on failure.

   Implementation and automated checks cover settings, local entry and
   transactional validation. Native and browser dialog, scrolling and keyboard
   focus still require interactive verification. Windows supplies the regional
   two-digit-year cutoff when available; other targets require four-digit years.

4. **Enable Date value entry and type changes.** Use the same localized parser
   in both inline grid and whole-package editors, independent of presentation.
   On editing, present a complete localized entry value, not a possibly partial
   custom display; saving an unchanged value must preserve its full ISO date,
   even when the display omits a year or uses `yy`. Normalize valid input,
   enforce the definition's bounds, allow clearing, and preserve draft input on
   error. Route keyboard actions and undo through existing mechanisms. Define
   conversion rules before allowing a change from another type to Date; reject
   invalid conversions atomically. Test both editors, undo, format changes,
   abbreviated display round trips, locale differences and validation errors.

5. **Support workbook import.** Retain cell type, workbook date system and
   source location until Date columns are resolved against definitions; the
   current workbook parser converts cells to strings before reconciliation.
   Convert native Excel dates using the workbook's 1900/1904 system, discard
   the time from date-time cells, and normalize valid dates to ISO. Specify
   accepted workbook text forms before implementing them. Reject invalid or
   out-of-range Date cells with actionable location and attribute information,
   leaving definitions, WBS and undo history unchanged. Preserve existing
   behavior for other attribute types and test real XLS/XLSX date cells,
   date-times, both date systems, invalid dates and atomic failure.

6. **Complete verification and documentation.** Run focused domain, dialog,
   workspace and import tests, the full Rust suite, formatting and native and
   WebAssembly build/Clippy checks. Verify native and browser presentation,
   entry, keyboard focus, locale behavior and import interactively; explicitly
   report any unverified paths. Update the README and mark the Date spec's
   completed behavior and remaining open items accurately. Include Date
   settings in the future JSON interchange design; do not imply JSON persistence
   already exists.

### Date decisions to resolve before the affected step

- Gregorian years 0001–9999 are supported; impossible dates, including Excel's
  1900-02-29 anomaly, are rejected.
- Custom patterns use lowercase `d`, `dd`, `mm`, `mmm`, `yy`, `yyyy`; each
  component appears at most once and components are separated by a single
  `-` or `/`. `mmm` uses the locale's abbreviated month name. All Date
  presentation uses the Gregorian calendar.
- Whether additional Excel-like date input forms or platform-specific
  two-digit-year settings should be supported beyond the current parser.
- Accepted workbook text dates and conversion from existing non-Date values;
  clarify how empty workbook cells interact with an optional default.
- Focus behavior when editing a date whose display omits components; specify
  how incomplete localized input and failed saves are presented.

## Acceptance checks

- Each scalar type's implementation is in its own Rust source file, with all
  such files in one folder; this introduces no per-type persistence requirement.
- Every existing kind preserves its setting validation, value normalization,
  defaults, regional number/currency behavior and import fallback after the
  file split. IDs, order, visibility, column widths and applicable undo survive.
- Test valid and invalid settings, empty values, bounds, decimal rounding,
  choice uniqueness and case folding. A failed edit leaves saved definitions,
  values and history unchanged, preserves draft inputs and identifies affected
  packages.
- Test the new editor's type labels, relevant fields, help, validation, staged
  Save/Cancel, keyboard operation, modal routing and focus return.
- Type names are descriptive and unique; tests lock down the published names
  independently of user-facing labels. Future JSON tests round-trip complete
  definitions, verify replacement rather than merging, and assert that an
  unknown type reports its name and exact file location without modifying
  definitions, drafts or values. Include a later definition and non-ASCII text
  before the error to verify location reporting.
- Test that two definitions of the same scalar type retain independent
  settings and that changing one validates only its affected values. Preserve
  the confirmed attribute-definition removal behavior.
- If new kinds or persistence are approved, test complete value-editor and
  workbook paths, malformed and canceled imports, round trips, compatibility
  and the agreed native/browser behavior.
