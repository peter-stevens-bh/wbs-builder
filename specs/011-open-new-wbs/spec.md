# Feature Specification: Open a new WBS

**Feature Branch**: `011-open-new-wbs`

**Feature Number**: `011`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-24

**Status**: Requirements agreed

**Input**: [../../featurespecs/011-open-new-wbs.md](../../featurespecs/011-open-new-wbs.md)

## Outcome

File > New creates a fresh, unnamed, editable WBS in the running application.
It starts with one untitled root work package at hierarchy `1`, no attribute
definitions, and no file association. It reuses the existing dirty-project
protection from File > Close.

## Scope

### In scope

- Enable File > New.
- Create the initial root work package without a file picker.
- Protect unsaved content with Save / Don't Save / Cancel.
- Reuse the existing Don't Save discard confirmation.
- Atomically replace the old project and clear its file association after New
  is accepted.

### Out of scope

- Saving immediately on creation.
- Templates, naming/setup wizard, autosave, recovery, or file history.
- Changing Open, Close, Save, Save As, Import, or window Close behavior.
- New persistence or schema behavior.

## Acceptance criteria

### AC-1: New from startup

Given the application has no current project,  
When the user selects File > New,  
Then a fresh WBS appears with one untitled root work package at hierarchy `1`
and no attribute definitions, and the user can immediately edit or add work
packages without importing a file.

### AC-2: Dirty project protection

Given the current project has unsaved work packages or definitions,  
When the user selects File > New,  
Then no data is replaced and Save / Don't Save / Cancel appears, with Save
initially focused.

### AC-3: Save before New

Given the New protection prompt is shown,  
When the user selects Save and saving completes with a verified result,  
Then the old project is saved completely and then replaced by the fresh WBS.

When Save or Save As is cancelled, fails, becomes stale, or reports only an
unverified browser Blob handoff,  
Then New stops and the current project, file association, dirty state, editors,
and undo history remain available.

### AC-4: Discard before New

Given the New protection prompt is shown,  
When the user selects Don't Save,  
Then the existing “Are you sure you want to close the WBS without saving?”
confirmation is shown.

Given that confirmation is shown,  
When the user selects Yes,  
Then the old project is discarded and the fresh WBS is shown.

When the user selects No or presses Escape,  
Then New is cancelled and the old project remains unchanged.

### AC-5: Cancel New

Given New is waiting for the save decision,  
When the user selects Cancel or presses Escape,  
Then New is cancelled, the old project remains unchanged, and focus returns to
the File menu.

### AC-6: Clean project

Given a populated project has no unsaved changes,  
When the user selects File > New,  
Then it is replaced immediately by the fresh WBS without a save or discard
prompt.

### AC-7: Blocking input

Given an invalid inline draft, unfinished blocking modal, file operation, or
workbook import is active,  
When File > New is attempted,  
Then no project data is replaced and the draft, validation, modal, or operation
remains usable.

A valid inline draft is committed before protection begins.

### AC-8: Complete replacement

Given New is accepted,  
When the fresh WBS appears,  
Then old definitions, file association, display name, format, undo history,
selection, editors, project errors, and prior prompts are reset as one visible
transaction, while application display preferences remain intact.

The new WBS is considered unsaved immediately.

### AC-9: Existing commands

File > Open, Close, Save, Save As, Import, and operating-system window Close
retain their existing behavior.

## Assumptions

- Untitled root identity is a new generated work-package UUID.
- The root hierarchy code is `1`.
- No attribute definitions are created by New.
- The new project has no association, name, or native format.
- The new project counts as dirty from creation.

## Approval

- [x] The user approved all recommended starting-state decisions and AC-1
  through AC-9 on 2026-12-24.
