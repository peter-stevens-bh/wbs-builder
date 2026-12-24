# Manual Tests: File Close

Feature: `010-file-close`  
Execution status: **Not run**

This plan covers behavior that native unit, integration, WASM, and Node tests
cannot prove. It intentionally does not repeat state-transition or
serialization cases already automated.

Use:

- one native Windows target;
- one representative browser: current Microsoft Edge;
- the repository-supported build at a known commit.

Record versions, commit, OS, browser, and screen reader before testing.

Result for each task:

`[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`

## Prerequisites

1. Prepare:
   - one valid populated JSON file;
   - one unwritable destination or permission-denied save target;
   - one `.yaml` file and one `.yml` file;
   - Narrator or the available supported screen reader.
2. Launch the native app with the repository-supported command.
3. Launch the browser build in Microsoft Edge and open DevTools Console.
4. Use 1280 x 720 for the initial pass.

## Risk task MT-01: Native picker and visible save feedback

**Steps**

1. Make a unique visible edit and select File > Close > Save.
2. Cancel the native Save/Save As picker.
3. Repeat, then choose a valid destination and complete the save.
4. Repeat with an unwritable destination.

**Expected**

- The picker is the correct native dialog and returns control to the app.
- Cancellation preserves the visible project and restores File-menu focus.
- Verified save clears the project only after the picker completes.
- Failure shows readable feedback without clearing the project.
- No picker remains behind the application or steals focus.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-02: Close prompt visual and focus behavior

**Steps**

1. Create an unsaved visible edit and select File > Close.
2. Verify the title, text, action order, initial focus, and 1280 x 720 layout.
3. Try pointer interaction outside the dialog.
4. Select Don't Save and inspect the second confirmation.

**Expected**

- Actions are Save, Don't Save, Cancel; Save is visibly focused.
- The discard dialog asks the approved question and shows Yes, No.
- Yes is visibly focused.
- Background pointer controls do not activate.
- Dialogs are readable, fit the viewport, and keep actions visible.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-03: Keyboard-only native workflow

**Steps**

1. Open the dirty Close prompt using the keyboard.
2. Use Tab, Shift+Tab, Enter, Space, Up/Down, and Escape through all actions.
3. Enter the discard confirmation and repeat.
4. Cancel both dialogs and complete one discard using the keyboard.

**Expected**

- Focus cycles only inside the active dialog.
- Escape acts as Cancel in the first prompt and No in the second.
- Enter/Tab/Space behavior matches the dialog rules.
- Focus returns to File after cancellation, success, or discard.
- The focus indicator remains visible throughout.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-04: Invalid editor and modal usability

**Steps**

1. Open an existing editable field with invalid content and attempt File > Close.
2. Try Close while a blocking project modal or active file operation is visible.
3. Correct the field and cancel the resulting Close prompt.

**Expected**

- The invalid editor remains open with readable validation.
- Close does not erase or hide the draft.
- Active modal/file behavior remains dominant and usable.
- Correcting and committing the field allows the normal Close flow.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-05: Native window and File Close separation

**Steps**

1. Use File > Close on a clean populated project.
2. Use the Windows title-bar Close control.
3. Restart the app if necessary.

**Expected**

- File > Close keeps the application open with an empty workspace.
- Title-bar Close retains its separate application-close behavior.
- No File Close prompt leaks into title-bar Close.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-06: Browser FSA verified save

**Steps**

1. In Edge with File System Access available, make an unsaved edit.
2. Select File > Close > Save or Save As.
3. Complete the browser picker and confirm the write.

**Expected**

- The browser picker is shown with correct native filtering.
- The workspace clears only after the browser reports write/close completion.
- No stale picker or permission UI remains.
- DevTools Console has no new runtime error.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-07: Browser Blob handoff

**Steps**

1. Use an Edge profile/context where File System Access is unavailable.
2. Make an unsaved edit and select File > Close > Save.
3. Choose filename and format in the application dialog.
4. Confirm the browser download handoff.

**Expected**

- The filename/format dialog is usable and validated.
- The download starts, but the WBS remains open and dirty because completion
  cannot be verified.
- Focus returns safely and a subsequent Close still protects the project.
- DevTools Console has no runtime error.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-08: Browser cancellation and permission denial

**Steps**

1. Start Close > Save.
2. Cancel the browser picker.
3. Repeat and deny write permission or force a write failure.

**Expected**

- Cancellation and permission failure preserve the project.
- Any error is readable and actionable.
- Focus returns to a usable state.
- No unhandled promise rejection, console error, or background picker remains.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-09: Browser keyboard, focus, and responsive behavior

**Steps**

1. At 1280 x 720, run both Close prompts keyboard-only.
2. At the smallest supported browser viewport, repeat focus traversal.
3. Use Escape in both prompts.

**Expected**

- The modal remains centered and usable.
- Actions stay visible; no horizontal overflow hides actions or focus.
- Focus never enters the background workspace.
- Browser Tab behavior does not conflict with the Iced dialog.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Risk task MT-10: Screen-reader behavior

**Steps**

1. Use Narrator or the available supported screen reader on native and Edge.
2. Enter each Close prompt and traverse all actions.
3. Trigger Save failure or invalid Save As filename.
4. Exit the prompt and resume workspace navigation.

**Expected**

- Dialog question and action names are announced understandably.
- Initial action and focus changes are announced.
- Errors are discoverable by nonvisual navigation.
- No duplicate, hidden, or misleading controls are exposed.
- If a target cannot be verified, mark it Blocked rather than passed.

Result: `[ ] Pass  [ ] Fail  [ ] Blocked  [ ] Not tested`  
Evidence/notes:

## Final record

- Native build/commit:
- Edge version:
- Screen reader/version:
- Passed:
- Failed:
- Blocked:
- Not tested:
- Defect links/evidence:
