# Feature Specification: file-close

**Feature Branch**: `010-file-close`

**Feature Number**: `010`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-24

**Status**: Requirements agreed

**Input**: [legacy-input.md](./legacy-input.md)

## Outcome

File > Close safely finishes the current WBS and leaves the application open
with an empty project. It reuses the existing Save/Save As workflow and adds an
explicit confirmation before discarding unsaved work.

## Scope

### In scope

- Add File > Close.
- Offer Save / Don't Save / Cancel when the current project has content.
- Reuse the existing Save/Save As workflow.
- Confirm before discarding through Don't Save.
- Clear all project data, file association, undo, and dirty state after a
  successful Close.

### Out of scope

- Closing the application window.
- Changing window-title Close behavior.
- Autosave, recovery, or file history.
- Changing native persistence formats or Excel Import.

## User scenarios

### User Story 1 - Close the current WBS (Priority: P1)

As a WBS user, I can close the current project without closing the application,
while preserving or intentionally discarding unsaved work.

**Independent Test**: A populated project can be saved, discarded, or cancelled
through File > Close, with the resulting empty or unchanged state directly
observable.

## Acceptance criteria

### AC-1: Dirty project choice

Given a project with unsaved changes or unsaved content,  
When File > Close is selected,  
Then the modal offers Save / Don't Save / Cancel before clearing data.

Save is initially focused and Escape behaves as Cancel.

### AC-2: Save before close

Given Save was selected from the Close prompt,  
When Save or Save As completes with a verified result,  
Then the complete project is cleared and the application remains open.

### AC-3: Discard confirmation

Given Don't Save was selected from the Close prompt,  
When the decision is applied,  
Then the modal asks: “Are you sure you want to close the WBS without saving?”

Given that confirmation is shown,  
When Yes is selected,  
Then the project is cleared.

Given that confirmation is shown,  
When No is selected,  
Then the project and current state remain unchanged and Close is cancelled.

### AC-4: Cancel, failure, or unverified save

Given Close has begun,  
When the user selects Cancel, cancels Save/Save As, Save fails, or a browser
Blob save reports only unverified handoff,  
Then closing stops and the current project, draft, association, dirty state, and
undo remain available.

### AC-5: Clean close

Given a populated project is clean,  
When File > Close is selected,  
Then the application clears the project without a save prompt.

### AC-6: Empty project

Given the project has no work packages and no attribute definitions,  
When File > Close is selected,  
Then no prompt appears and no existing state changes.

### AC-7: Clear transaction

Given Close succeeds,  
Then work packages, definitions, current-file association, display name,
format, undo history, modal/editor state, selection, and dirty state are reset
to the empty-project state as one observable transaction.

### AC-8: Existing workflows and validation

Given an inline draft cannot be committed or another blocking modal/file
operation is active,  
When File > Close is invoked,  
Then no project data is cleared and the draft, validation, and existing modal
remain usable.

Open, Save, Save As, Import, and operating-system/window Close behavior remain
unchanged.

## Assumptions

- A definition-only project has content and participates in Close protection.
- “Empty project” means no definitions and no work packages.
- A verified native or File System Access save is sufficient to close.
- Browser Blob handoff is not verified Save and therefore stops Close.
- The existing Save/Save As, validation, keyboard, focus, and modal patterns
  are reused rather than redesigned.

## Approval

- [x] The user approved the scope and acceptance criteria on 2026-12-24.
- [x] The user approved the two-step Don't Save confirmation.
