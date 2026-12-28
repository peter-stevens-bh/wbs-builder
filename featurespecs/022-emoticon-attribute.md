# 022 emoticon attribute

Status: Complete

# User stories
As a user I want to be able to define emoticon attributes, these are like choices, however instead of only a text can the user combination of an emoticon and a short descriptive text, say no more than 15 characters. Emoticons can be traffic light colors, smileys, arrows up, down etc.  

As a user I want to be able to select the emoticon in table and tree view

# Architectural guidance
Use existing patterns for the attribute widgets

# Execution guidance
Involve UX and Architect

## Scope

### In scope
- Define a single-choice Emoticon attribute whose options pair a supplied
  emoticon with a required description of at most 15 Unicode scalar values.
- Select or clear the value in Grid and in the Tree work-package editor.
- Configure an optional default for new work packages. Adding the attribute to
  existing work packages leaves their values empty.
- Import workbook values by description and convert an existing attribute
  only when all its work-package values are empty.
- Preserve options, defaults, and values in JSON, XML, and YAML projects.

### Out of scope
- User-supplied emoticons and multiple selections per value.

### Existing behavior preserved
- Tree cards show the first visible attribute.
- Existing attribute types, keyboard navigation, validation, and project data
  remain unchanged. Definition changes retain the existing treatment of
  incompatible undo entries.

## Acceptance criteria

### AC-1: Define options
**Given** an Emoticon attribute definition,
**When** a user configures its options,
**Then** at least one option is required. Each option has a supplied emoticon
and a trimmed description containing 1–15 Unicode scalar values. Emoticons must
be unique, as must descriptions compared case-insensitively. Invalid options
cannot be saved.

The initial supplied palette is 🛑, ⏸, ✅, 😟, 😐, 🙂, ⬆️, ➡️, ⬇️, 🔴,
🟠, and 🟢.

### AC-2: Choose or clear a value
**Given** an Emoticon attribute on a work package,
**When** the user edits its value in Grid or in the Tree work-package editor,
**Then** the picker shows each emoticon and description and allows one option
to be selected or the value to be cleared.

### AC-3: Display a value
**Given** a work package with a selected Emoticon value,
**When** the value is displayed in a Grid cell or a Tree card,
**Then** only the emoticon is displayed. The existing first-visible-attribute
rule still applies to Tree cards. The user accepted the missing-glyph
description fallback as an outstanding limitation for this completion.

### AC-4: Default and empty values
**Given** an Emoticon definition,
**When** a new work package is created,
**Then** its value uses the configured default if there is one; otherwise it
is empty. When the attribute is added to existing work packages, their values
start empty even if a default is configured. The user can later clear a
selection.

### AC-5: Change options
**Given** an option used by existing work packages,
**When** the user changes its description or emoticon and saves the definitions,
**Then** its stable option ID remains selected and those uses reflect the change.
**When** the user attempts to remove an option that is in use or is the default,
**Then** removal is blocked with an error and existing values are unchanged.
If an otherwise removable option occurs only in undo history, incompatible
undo entries are discarded as for other definition changes.

### AC-6: Stage and save settings
**Given** the Emoticon settings child dialog is open,
**When** the user applies its changes,
**Then** the changes are staged in the parent definitions draft, not committed.
Canceling the child discards its changes; canceling the parent discards its
draft. Parent Save commits valid changes. If parent Save fails, the parent
remains open with its draft and an actionable error, and committed definitions
and work-package values remain unchanged.

### AC-7: Save and reopen
**Given** a project with Emoticon definitions and values,
**When** the user saves and reopens it in a supported native format,
**Then** its options, defaults, and selected or empty values are preserved.

### AC-8: Convert an existing attribute
**Given** an existing attribute,
**When** the user changes its type to Emoticon,
**Then** the change is allowed only if every work-package value for that
attribute is empty. Otherwise the change is rejected without changing project
data.

### AC-9: Import workbook values
**Given** a workbook column corresponding to an Emoticon attribute,
**When** the workbook is imported,
**Then** nonblank values match configured descriptions case-insensitively and
blank cells become empty values. An unmatched nonblank value causes an error
and does not replace the current project.

## Approved UX design

The settings dialog uses a table-like list of options:

```text
Emoticon settings

Emoticon          Description          Action
[🛑 Stop      ▾]  [Blocked          ]  [Remove]
[✅ Proceed   ▾]  [Ready            ]  [Remove]
[🔴 Red       ▾]  [At risk          ]  [Remove]

[+ Add option]

Default for new work packages: [✅ Ready ▾]

Changes apply to the attribute draft.
                              [Apply] [Cancel]
```

The value picker shows the configured emoticon and description together, plus
an option to clear the value. The closed Grid cell or Tree card shows only the
emoticon. The missing-glyph description fallback is deferred.

- Add option starts an empty row; the user selects an emoticon and supplies
  its description before the settings can be applied.
- A blocked Remove action remains actionable and explains why removal is
  blocked.
- Escape cancels an open picker selection.

## Recommendations

The following are design and implementation recommendations, not additional
approved product requirements.

### UX
- Use a table-like options editor with Emoticon and Description columns and
  keyboard-accessible row actions. Provide an explicit empty/default choice.
- Show descriptions with emoticons in pickers and expose meaningful accessible
  labels for icon-only displays. Do not rely on color alone for meaning.
- Validate descriptions on focus loss and Apply; retain the draft and show
  actionable feedback when an option cannot be removed.
- Verify icon rendering, keyboard interaction, focus, and accessibility on
  native and browser targets. The description fallback remains deferred.

### Architecture
- Keep committed definitions and values in the project; keep child and parent
  drafts separate.
- Revalidate option usage against current work-package values at parent Save
  and apply the candidate definitions and values atomically.
- Extend the existing typed editor and persistence boundaries, including the
  XML adapter, without changing ordinary Choice behavior. Reject invalid
  references rather than silently discarding them.
- Check compatibility with existing project files and identify the behavior of
  older application versions when they encounter the new attribute kind.

### Engineering
- Develop incrementally: option validation and identity; staged definition
  editing; Grid and Tree value editing and display; persistence.
- Add focused tests for 0, 1, 15, and 16 Unicode scalar values; empty and
  default values; rename and blocked removal; staged Apply/Cancel and failed
  parent Save; and JSON, XML, and YAML round trips and existing-file behavior.
- Verify the picker, icon-only display, focus, and glyph rendering in native
  and browser environments.

## Approved implementation plan

1. Add stable option IDs and validate the palette, descriptions, duplicates,
   and defaults.
2. Implement atomic option changes, conversion rules, defaults, undo handling,
   and workbook imports.
3. Build the approved settings dialog with staged Apply/Cancel and actionable
   errors.
4. Add Grid and Tree selection, clearing, and icon-only display through the
   existing message routes.
5. Round-trip the new type in JSON, XML, and YAML while preserving existing
   files.

Each increment starts with focused tests. Run native and WebAssembly checks
and verify the UI. The user accepted the deferred unsupported-glyph fallback
as an outstanding limitation for feature completion.

Expected changes include the model and project files under
[`src/model`](../src/model) and [`src/app`](../src/app), editor and picker
components under [`src/ui/components`](../src/ui/components), Tree rendering
under [`src/view`](../src/view), and the native format mappings and validation
under [`src/persistence`](../src/persistence). Update focused tests and
[`README.md`](../README.md) as appropriate. The precise file list may change
as the implementation is developed.

## Open assumptions

- The supplied palette names identify glyphs in the picker; configured option
  descriptions are user-editable.

## Deferred

- User-supplied emoticons and multiple selections per value.
- Detecting unsupported glyphs and displaying their descriptions instead.

## Approval

- The user explicitly approved the revised scope and acceptance criteria in
  the conversation on 2026-12-28.
- The user approved the UX mockup and the three interaction recommendations
  shown with it in the conversation on 2026-12-28. Other specialist
  recommendations remain proposals.
- The user approved the engineer's implementation plan on 2026-12-28.
- The user accepted completion without the missing-glyph fallback and reported
  successful native and browser testing on 2026-12-28.
