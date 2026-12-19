# UX Specification: initial-empty-attributes-draft

## UX Outcome

Opening **Edit > Attributes** in a project with no saved attribute definitions
shows exactly one staged **Text** attribute. Its name is empty and its name
input receives focus without showing an error before the user has interacted
with the field. The row is not saved until a valid draft is committed with
**Save**. **Cancel** or **Escape** discards it. Projects that already contain a
saved definition receive no extra row.

This specification applies the existing attribute-editor behavior and
[dialog rules](../../.github/skills/dialog-rules/SKILL.md).

## Entry and Exit

- Entry trigger: the user activates **Edit > Attributes** while no attribute
  definition is saved and no blocking modal is open.
- Initial visible state: one staged row containing an empty name, type **Text**,
  and the established Text defaults. No definition is written while the dialog
  is open.
- Success exit: after a valid **Save**, the named staged row is saved as Text,
  the dialog closes, and existing application feedback reports
  **Attributes saved.**
- Cancel/close exit: **Cancel** or **Escape** closes the parent Attributes
  dialog, discards the entire draft, and reports
  **Attribute changes cancelled.** The following open in the same still-empty
  project again presents one fresh, empty staged Text row.
- Failure exit: an invalid Save leaves the dialog open, retains the staged
  value and all other draft edits, and shows actionable validation feedback.
  The empty project remains unchanged.

## Focus Order

1. On the opening that requires a staged row, focus the empty name input after
   the modal has been created and is able to accept focus, before the next user
   action. There is no preliminary focus on the menu, background workspace, or
   action buttons.
2. Forward **Tab** and **Enter** move in visible order through enabled
   editable controls, then row-management controls, **Save**, and **Cancel**.
3. **Shift+Tab** moves in reverse order. **Up/Down** provide the established
   previous/next movement outside an open choice list.
4. Focus cycles within the active modal; it cannot move to background
   application controls.
5. After an invalid Save, focus the first invalid field, which for the
   untouched initial row is the empty name input. The focused field and the
   error remain visible in the scroll area.
6. After successful Save or cancellation, focus returns to the Attributes
   entry control when that control remains available; otherwise it returns to
   the existing workspace focus target.

## States

### Initial

- Exactly one row exists in the draft.
- Name input: empty, no red border, no error text. Its placeholder/accessible
  label identifies it as **Attribute name**; placeholder text is not treated
  as a value or submitted name.
- Type: **Text**.
- Existing Text settings/defaults are used without introducing a generated
  name.
- Save is available and acts as normal Save. It is not disabled merely because
  the initial name is empty.

### Editing

- Typing a name updates only the staged row.
- The name can be corrected from invalid to valid without clearing it or
  resetting the type and Text settings.
- Existing blur validation remains immediate: leaving an empty name or leaving
  another invalid name shows a red field border and actionable error text
  directly below that field.
- The staged row remains unsaved after every edit.

### Invalid

- Leaving the initial name field while it is still empty is the first moment
  blur validation displays **Attribute name cannot be empty.**
- Pressing **Save** validates the entire draft, including untouched fields.
  If the initial name is still empty, the dialog does not close and nothing is
  persisted. The same error is shown and focus moves to the name input.
- The border color is supplemental; the visible error text conveys the
  problem without relying on color alone.
- Correcting the name removes the name error after validation/revalidation.
  Save can then commit the draft normally.

### Saving

- **Save** is left of **Cancel**.
- A valid Save persists exactly the staged row as Text with existing Text
  defaults, closes the modal, and provides the established saved feedback.
- There is no automatic or staged-only persistence from opening, focusing,
  typing, blurring, or pressing **Enter** in the name field.
- If commit validation fails for any reason, preserve the complete draft,
  keep the dialog open, and show dialog-level feedback only when the error
  cannot be attributed to a visible field.

### Cancelling

- **Cancel** or **Escape** discards the in-memory draft without a save or
  confirmation.
- Escaping an open nested dialog dismisses only that child and preserves the
  parent Attributes draft.
- Reopening from an empty project creates a new staged row; cancelled content
  is not retained.
- Cancelled, saved, and invalid outcomes are visibly distinguishable through
  closing plus the existing feedback/error treatment.

## Control Behavior

| Control | Pointer | Keyboard | Validation | Feedback |
| --- | --- | --- | --- | --- |
| Attribute name | Click and type | Initially focused; Tab/Enter forward, Shift+Tab backward | Empty/duplicate validation on blur and Save | Invalid red border plus error immediately below |
| Type | Click to open choices | Space opens a closed list; Up/Down selects in the list; Enter confirms and closes; Tab releases focus | Starts as Text; changing type preserves normal editor behavior | Selected type is visibly named |
| Text settings/default controls | Existing editor interaction | Follow modal navigation order | Existing immediate/type-specific validation | Existing inline feedback |
| Save | Commits if valid | Space activates; established Save shortcut remains available | Validates all rows, including untouched initial name | Closes with **Attributes saved.** on success; stays open on failure |
| Cancel | Discards draft and closes | Space activates; Escape is the direct alternative | No save validation is required | **Attribute changes cancelled.** |
| Choice list overlay | Pointer selects an item | Up/Down wraps through options, Enter selects/closes, Escape closes without changing selection, Tab closes/releases focus | Selected value is shown after opening | Highlight remains visible within the menu viewport |

## Dialog Layout

- Reuse the existing fixed-width, content-sized Attributes panel and visual
  system: width 560 px and maximum height 620 px, with established padding and
  spacing.
- The dialog remains modal above the dimmed application; pointer and keyboard
  interaction cannot reach background controls.
- Table content scrolls vertically and horizontally as needed. The action area
  remains outside the scrollable content and stays visible.
- Name error text stays directly below the name input and scrolling brings the
  invalid field/error into view when focus moves there.
- On viewports too small for the full maximum panel, preserve action visibility
  and give overflow to the content. Avoid horizontal page overflow.
- Native and browser use the same one-row state, validation, action order,
  modality, and focus sequence. Browser focus is applied after the dialog is
  mounted and prevents a keyboard event from landing on background UI.

## Accessibility

- Dialog name: **Attributes**. The name input's accessible name is
  **Attribute name**. Other row controls use visible, specific labels
  (including **Type**, **Show**, settings, and **Default**); repeated rows are
  distinguishable by row context.
- Focus indicators remain visible for text fields, choices, checkboxes, and
  actions. The initial focus indicator appears in the empty name input.
- Modal keyboard containment, wraparound, pointer-keyboard parity, and field
  error association are required on native and browser targets.
- Where supported, error feedback identifies both the control and actionable
  text. Save, cancel, and validation outcomes should be announced without
  requiring the user to find a visual footer; the existing visible feedback
  remains present regardless.
- Screen-reader support is not considered verified by keyboard-only testing.
  Accessible dialog/control roles, name announcements, error association, and
  cancellation/success announcements require a platform screen-reader check.
  Until verified, those semantics are a manual-verification requirement rather
  than a claimed capability.

## Manual Verification

- Native: open an empty project's Attributes dialog; verify one empty Text row,
  immediate name-input focus, blur error, invalid Save retention, valid Save,
  Cancel, Escape, and fresh row on reopen.
- Browser: repeat the same sequence and verify the browser does not deliver
  opening, Tab, Enter, or Escape input to background UI; verify focused/error
  controls remain visible during scroll and resize.
- Keyboard-only: use Tab, Shift+Tab, Enter, Up/Down, Space, and Escape to cycle,
  edit, validate, save, cancel, and reopen without pointer input.
- Existing definitions: open with one or more saved definitions and verify that
  no extra row is created and initial focus follows the existing first visible
  editable control.
- Screen reader: verify announcement of **Attributes**, **Attribute name**,
  the empty/error state, Text value, Save/Cancel labels, modal containment, and
  save/cancel feedback on each supported native and browser screen reader.

## Out of Scope

- Naming the row automatically, defaulting a value into the name, or
  auto-saving.
- Changing other type defaults or normal Add/Insert behavior.
- Reworking settings, removal, reordering, staged child dialogs, or the wider
  attribute-editor workflow except to preserve their established behavior.

