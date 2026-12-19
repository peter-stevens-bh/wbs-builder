# Feature Specification: external-dialog-help

**Feature Branch**: `007-external-dialog-help`

**Feature Number**: `007`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-19

**Status**: Requirements agreed; UX presentation details deferred

**Input**: User request to move help content out of dialogs and expose it through a help icon.

## Outcome

When a dialog has help content, users can request that help from a question-mark
icon in the dialog's top-right corner without displaying the help text inside
the dialog. Dialogs without help content do not show the icon. Help is initially
hidden, available by pointer and keyboard, dismissible, and does not replace or
hide validation errors.

## Scope

### In scope

- For every dialog that has help content, remove the visible help text from the
  dialog and provide a `?` icon in its top-right corner.
- For dialogs without help content, do not show a help icon.
- Keep help hidden until the user requests it. Activating the icon displays
  that dialog's help outside the dialog.
- Make the help request available by pointer and keyboard, and make displayed
  help dismissible.
- Keep validation errors visible and outside the help content.
- Preserve the dialog's other contents and behavior; the help icon is the
  specified addition and the visible help text is the specified removal.

### Out of scope

- Choosing the exact external presentation, placement, visual treatment, or
  layout of help.
- Changing the wording or meaning of existing help content.
- Hiding, relocating, or replacing validation errors with help.

### Existing behavior preserved

- Dialogs without help content remain without a help affordance and retain
  their existing behavior.
- Dialog controls, non-help content, and validation behavior remain unchanged,
  except for the specified removal of inline help text and addition of the
  help icon where applicable.

## User Story 1 - Request dialog help without inline help (Priority: P1)

As a person using a dialog, I want to request its help when needed without
having help text permanently taking space inside the dialog.

**Why this priority**: This is the complete user-visible outcome approved for
the feature.

**Independent Test**: Exercise dialogs with and without help content, using
pointer and keyboard access, and verify initial visibility, requested help,
dismissal, and validation visibility.

## Acceptance criteria

### AC-1: Help affordance matches available help

**Given** a dialog has help content, **when** it is displayed, **then** its
visible inline help text is absent and a `?` icon is shown in its top-right
corner.

**Given** a dialog has no help content, **when** it is displayed, **then** no
help icon is shown.

### AC-2: Help is initially hidden and shown outside its dialog on request

**Given** a dialog with help content is displayed, **when** the dialog first
appears, **then** its help is hidden.

**Given** that dialog is open, **when** the user activates its `?` icon,
**then** that dialog's help is displayed outside the dialog, not inside it,
without changing the dialog's other contents.

### AC-3: Help can be requested by pointer and keyboard

**Given** a dialog with help content is open, **when** the user operates its
help affordance by pointer or keyboard, **then** the same dialog-specific help
can be requested.

### AC-4: Displayed help is dismissible

**Given** dialog help is displayed, **when** the user dismisses it, **then**
the help is no longer displayed and the dialog remains available with its
non-help contents unchanged.

### AC-5: Validation remains visible

**Given** a dialog has a visible validation error, **when** its help is
requested or dismissed, **then** the validation error remains visible and is
not hidden in, or replaced by, the help.

## Functional requirements

- **FR-001**: Dialogs with help content MUST show a `?` icon in the top-right
  corner and MUST NOT show that help text visibly inside the dialog.
- **FR-002**: Dialogs without help content MUST NOT show a help icon.
- **FR-003**: Help MUST be hidden when its dialog first appears and MUST be
  displayed outside that dialog only after the user requests it.
- **FR-004**: Users MUST be able to request help by pointer and keyboard and
  dismiss displayed help.
- **FR-005**: Requesting or dismissing help MUST NOT change the dialog's other
  contents or hide or replace visible validation errors.

## Success criteria

- **SC-001**: All dialogs with help content meet AC-1 through AC-5; no dialog
  without help content displays a help icon.
- **SC-002**: In all tested help dialogs, help starts hidden, can be requested
  using both pointer and keyboard, is displayed outside the dialog, and can be
  dismissed without losing dialog contents or visible validation errors.

## Edge cases

- A dialog with no help content has no help icon.
- A dialog with a visible validation error continues to show that error while
  help is requested or dismissed.
- Help remains hidden before the user requests it.

## Open UX questions

- What is the exact external presentation and placement of help?
- What dismissal interactions, keyboard behavior, and focus behavior should
  the presentation provide?
- How should the external presentation adapt to supported viewport sizes?

These are deliberately left for UX specification. They do not change the
approved requirement that help is external to the dialog, initially hidden,
accessible by pointer and keyboard, and dismissible.

## Assumptions

- “A dialog that has help content” means a dialog whose existing content
  includes help for that dialog.
- Existing help content is retained without changes to its wording or meaning.

## Deferred

- Exact presentation and interaction details listed under **Open UX questions**.

## Approval

- [x] The user explicitly approved this scope and these acceptance outcomes
  on 2026-12-19. The user specifically deferred the exact external
  presentation to UX; no visual or interaction design beyond the approved
  requirements is approved here.
