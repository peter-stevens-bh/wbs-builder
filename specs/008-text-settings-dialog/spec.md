# Feature Specification: text-settings-dialog

**Feature Branch**: `008-text-settings-dialog`

**Feature Number**: `008`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-23

**Status**: Implemented and automatically verified; native and browser manual verification remains pending.

**Input**: Add a nested Text settings dialog for optional length bounds; Text definitions must not have a default. Existing Text definition defaults are cleared without changing existing work-package values.

## Outcome

A user editing attribute definitions can open a Text-specific child settings dialog from the selected Text row. The child displays the row's current settings and lets the user stage a valid complete updated `AttributeDefinition`, or discard child-only changes without changing the parent draft.

**Actor**: A user working in the Attribute Definitions editor.

**Trigger**: The user activates the selected Text row's Edit control or presses F3 while that row is selected.

**Expected result**: The nested dialog opens with existing values. Saving valid changes stages the complete updated definition in the parent and closes the child; Cancel or Escape discards only child changes and closes the child.

## Scope

### In scope

- Open the Text settings child dialog from any Text row's Edit control; F3
  opens settings for the selected Text row.
- Display and allow editing the Text definition's optional minimum and maximum lengths.
- Validate each relevant field when it loses focus and validate the complete form on Save.
- Require configured lengths to be non-negative whole numbers.
- Require configured minimum and maximum lengths to be at most 160.
- Require minimum length to be less than or equal to maximum length when both are configured.
- Clear any existing Text definition default on valid child Save, type change to Text, or parent Save.
- On valid Save, return and stage the complete updated `AttributeDefinition`, close the child, and preserve the parent editor's staged-save model.
- If parent Save later rejects the staged definition because of existing work
  packages, keep the parent dialog open with the complete staged draft, report
  an actionable error, and leave persisted definitions and work-package values
  unchanged.
- On Cancel or Escape, discard child-only changes, preserve the parent draft as it existed before opening the child, and close the child.
- Preserve already-entered work-package values when clearing the definition-level default.
- Preserve existing modal keyboard, focus, and layout conventions.

### Out of scope

- Changing Text value editing.
- Changing non-Text settings dialogs.
- Persistence changes.
- Undo/redo.

### Existing behavior preserved

- The Attribute Definitions editor remains a draft until the user performs the parent Save.
- Existing work-package values remain unchanged until the parent Save.
- Existing value-compatibility validation still applies when the parent is saved.
- Existing modal keyboard, focus, and layout behavior continues to apply.

## User Story 1 - Edit Text settings (Priority: P1)

As a user defining a Text attribute, I want to edit its length limits without a type-level default so that new work-package values start blank and existing values remain intact.

**Why this priority**: This is the complete user-visible outcome approved for the feature.

**Independent Test**: Select a Text row, open its settings by Edit or F3, inspect existing values, exercise valid and invalid edits, and verify Save versus Cancel/Escape behavior in both the parent draft and persisted data.

## Acceptance criteria

### AC-1: Open Text settings and display existing values

**Given** a Text attribute definition row is selected in the Attribute Definitions editor, **When** the user activates its Edit control or presses F3, **Then** the nested Text settings dialog opens with Minimum and Maximum initialized from the current definition. The parent draft remains unchanged while the child is open.

### AC-2: Save valid Text settings

**Given** the Text settings dialog is open with valid settings or blank optional fields, **When** the user selects Save, **Then** the child returns and stages the complete updated `AttributeDefinition`, closes, and leaves the Attribute Definitions editor open. The parent remains staged and no persisted definition or existing work-package value changes until parent Save.

### AC-3: Validate length fields on blur and Save

**Given** the user has entered a value that is not a non-negative whole number into either length field, **When** the field loses focus or the user selects Save, **Then** an actionable error is shown for that field, the dialog remains open, and no Text settings are staged.

### AC-4: Validate the relationship between configured lengths

**Given** both length fields contain valid whole numbers and minimum length is greater than maximum length, **When** either relevant field is revalidated on blur or the user selects Save, **Then** an actionable field error explains the invalid relationship, the dialog remains open, and no Text settings are staged.

### AC-5: Clear legacy Text defaults

**Given** a Text definition has a legacy default value, **When** the user saves its Text settings, changes its type to Text, or saves the parent definitions, **Then** the Text definition default is cleared and existing work-package values are unchanged.

### AC-6: Accept optional values and boundary lengths

**Given** the Text settings dialog is open, **When** optional length fields are left blank, **Then** those settings are treated as unconfigured. When configured lengths are zero or equal to one another, valid whole-number values are accepted.

### AC-7: Cancel or Escape discards child-only changes

**Given** the Text settings dialog is open and the user has changed any child field, **When** the user selects Cancel or presses Escape, **Then** the child closes, no child changes are staged into the parent, and the parent draft remains exactly as it was before the child opened.

### AC-8: Preserve parent Save and compatibility behavior

**Given** a valid Text settings definition has been staged from the child, **When** the user continues editing or closes the parent without saving, **Then** no existing work-package value or persisted definition is changed by the child Save alone. **When** the user later performs parent Save, **Then** existing value-compatibility validation applies to the complete definition as it does for current behavior.

### AC-9: Preserve modal interaction conventions

**Given** the Text settings child is open on a supported target and viewport, **When** the user interacts by pointer or keyboard, **Then** the existing modal focus, keyboard, Escape, and fixed-width layout conventions used by type-specific settings dialogs are preserved.

## Functional requirements

- **FR-001**: Each Text row MUST expose the Text settings child through its
  Edit control; F3 MUST open settings for the selected Text row.
- **FR-002**: The child MUST display current minimum and maximum settings, including unconfigured empty values, and MUST NOT expose a default field.
- **FR-003**: The child MUST validate on field blur and on Save.
- **FR-004**: Configured minimum and maximum lengths MUST be non-negative whole numbers no greater than 160.
- **FR-005**: A configured minimum MUST NOT exceed a configured maximum.
- **FR-006**: A Text definition default MUST be empty; legacy Text defaults MUST be cleared when Text settings or parent definitions are saved or the definition changes to Text.
- **FR-007**: Valid Save MUST stage the complete updated `AttributeDefinition` and close the child.
- **FR-008**: Invalid Save MUST show actionable field errors and leave the child open without staging the changes.
- **FR-009**: Cancel and Escape MUST discard child-only changes and preserve the pre-existing parent draft.
- **FR-010**: Child Save MUST NOT persist definitions or change existing work-package values before parent Save.
- **FR-011**: Parent Save MUST retain existing value-compatibility validation and MUST NOT change existing work-package values solely because a Text default is cleared.
- **FR-012**: The child MUST preserve existing modal keyboard, focus, and layout conventions.

## Key entities

- **AttributeDefinition**: The complete definition edited in the parent, including its Text-specific settings and shared default field.
- **Text settings**: Optional minimum and maximum lengths; the shared definition default is empty for Text.
- **Parent draft**: The staged Attribute Definitions state that is not persisted until parent Save.
- **Child draft**: Changes isolated in the Text settings dialog until valid Save or cancellation.

## Success criteria

- **SC-001**: Existing Text settings are displayed correctly whenever the child opens.
- **SC-002**: Every valid Save stages the complete definition and closes the child without persisting data or changing work-package values.
- **SC-003**: Every invalid numeric or cross-field state produces an actionable field error, keeps the child open, and stages nothing.
- **SC-004**: Cancel and Escape always discard child-only changes and preserve the parent draft.
- **SC-005**: Parent Save continues to perform existing value-compatibility validation.
- **SC-006**: Keyboard, focus, and layout behavior remains consistent with existing type-specific child dialogs.

## Edge cases

- Blank optional fields are accepted as unconfigured settings.
- Length `0` is valid.
- Text length is measured in Unicode scalar values.
- Minimum equal to maximum is valid.
- Text definition defaults are always blank; clearing a legacy definition default does not clear actual work-package values.
- Decimal, negative, or otherwise non-whole length input is rejected.
- A configured length greater than 160 is rejected.
- Minimum greater than maximum is rejected.
- Invalid Save does not discard previously entered values; the user can correct errors and save again.
- Cancel and Escape after invalid or valid edits stage nothing from the child.

## Open assumptions

- The child uses the same fixed-width settings pattern as existing type-specific child dialogs, with two text fields and complete-`AttributeDefinition` input and output.

## Deferred

- Changes to Text value editing.
- Changes to non-Text settings dialogs.
- Persistence changes.
- Undo/redo.

## Approval

- [x] The user approved the original Text settings dialog scope on 2026-12-23.
- [x] The user confirmed the follow-up behavior: remove Text defaults entirely, clear existing Text definition defaults, and preserve existing work-package values.
- Approval confirms no unresolved blocking product requirements.
