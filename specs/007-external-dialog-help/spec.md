# Feature Specification: external-dialog-help

**Feature Branch**: `007-external-dialog-help`

**Feature Number**: `007`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-19

**Status**: Requirements, dialog-content classification, placement, no-fit
behavior and core UX direction agreed; implementation may proceed using
sensible engineering defaults. The speculative detailed fit oracle and optional
unavailable-help feedback remain unapproved and are not implementation gates.

**Input**: User request to move help content out of dialogs and expose it through a help icon.

## Outcome

Users can request existing instructional text from the Attributes, Yes/No,
Choice, Integer, Number and Date settings dialogs through a question-mark icon,
without keeping that instructional text inline. Preserve existing help wording
and conditions, including the conditional Date custom-format content. No icon
is provided for excluded dialogs and content. Help remains initially hidden,
available by pointer and keyboard, dismissible, and separate from visible
validation errors. Place help to the right when it fits, otherwise to the left,
and use a separate stacked-below layout if neither side fits. If no such layout
can fit without hiding visible validation, keep help closed. The approved
content classification does not decide unavailable-help feedback or safe-fit
geometry.

## Scope

### In scope

- Move the existing instructional text in the Attributes, Yes/No, Choice,
  Integer, Number and Date settings dialogs into their external help content.
  This includes shortcut/keyboard instructions and staged-save guidance.
- Preserve the wording and meaning of the moved content. Preserve conditional
  behavior: Date custom-format pattern/example help is available only in the
  existing `DateFormat::Custom` state; the existing base Date help remains
  available in other Date settings states.
- Provide the approved `?` help affordance for those dialogs and do not leave
  their classified instructional text visibly inline.
- Keep help hidden until the user requests it. When a safe layout fits,
  activating the icon displays that dialog's help outside the dialog, placed
  right if it fits, otherwise left, and stacked below if neither side fits.
- If neither side nor the stacked-below layout can show help in a usable,
  dismissible separate panel while keeping currently visible validation errors
  visible, do not open help. If an open help panel becomes unable to fit safely
  after a viewport change, close it. In both cases preserve the dialog, its
  draft, and visible validation.
- Make the help request available by pointer and keyboard, and make displayed
  help dismissible.
- Keep validation errors visible and outside the help content.
- Preserve the dialog's other contents and behavior; the help icon is the
  specified addition and the visible help text is the specified removal.

### Out of scope

- Migrating any content from the removal confirmation, About, value editors,
  inline Text/Currency settings, or native file-picker/import UI into help;
  these receive no help icon under this inventory classification.
- Moving or hiding removal-confirmation content, including its confirmation
  consequences and existing cancellation instructions; keep the entire
  confirmation content visible.
- Moving or hiding About content, labels, placeholders, or validation errors.
- Choosing the exact visual treatment, dimensions, or viewport-fit thresholds
  beyond the approved right, left, then stacked-below placement policy.
- Changing the wording or meaning of existing help content.
- Hiding, relocating, or replacing validation errors with help.

### Existing behavior preserved

- Dialogs without help content remain without a help affordance and retain
  their existing behavior.
- The removal confirmation and its entire existing content, including
  consequences and cancellation instructions, remain visible and unchanged;
  it has no help icon.
- About content remains visible and unchanged, with no help icon.
- Value-editor content, inline Text/Currency settings, native file-picker UI,
  labels, placeholders, and validation behavior remain unchanged.
- Dialog controls and other non-help content remain unchanged, except for
  moving the specifically classified instructional text and providing the
  help icon in the six classified dialog types.
- When help cannot fit safely, the help stays closed (or closes after a
  viewport change); visible validation, the dialog, and its draft remain
  available and unchanged.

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

**Given** the user opens the Attributes, Yes/No, Choice, Integer, Number or
Date settings dialog, **when** that dialog is displayed, **then** its
classified instructional text is not visibly inline and its `?` help icon is
available in the dialog's top-right corner.

**Given** the user opens the removal confirmation, About, a value editor, or
inline Text/Currency settings, **when** it is displayed, **then** no feature
help icon is shown and its existing content remains visible and unchanged.
The removal confirmation retains all its text, including cancellation
instructions; About retains its content. This feature does not alter the
operating-system file picker.

**Given** a classified dialog has visible validation errors, **when** it is
displayed, **then** those errors remain visible and are not classified as help.

### AC-2: Help is initially hidden and shown outside its dialog on request

**Given** one of the six classified dialogs is displayed, **when** it first
appears, **then** its help is hidden and the existing classified instructional
text is not displayed inline.

**Given** that dialog is open, **when** the user activates its `?` icon,
**then**, if it fits to the right, otherwise to the left, or in a separate
stacked-below layout if neither side fits, that dialog's help is displayed
outside the dialog, not inside it, without changing the dialog's other
contents or hiding visible validation. If no safe layout fits, AC-3 applies.

### AC-3: Help is not shown when no safe layout fits

**Given** a dialog has help content and either (a) visible validation errors
that no right, left, or stacked-below layout can keep visible alongside a
usable, dismissible help panel, or (b) a viewport too small to show a usable,
dismissible help panel in any of those layouts, **when** the user activates
`?`, **then** help remains closed and the dialog and draft remain available;
any visible validation remains visible and unchanged. The same outcome
applies if an open help panel becomes too large after a viewport change: help
closes, while the dialog, draft, and validation remain. This criterion does
not decide the unavailable-help feedback message or define safe-fit geometry.
The constitutional minimum physical screen diagonal of 17 inches is distinct
from the requirement to support 1280 x 720 logical-pixel viewports and larger;
neither requirement establishes that help safely fits at a particular
viewport size.

### AC-4: Help can be requested by pointer and keyboard

**Given** a dialog with help content is open, **when** the user operates its
help affordance by pointer or keyboard and a safe layout fits, **then** the
same dialog-specific help can be requested. If no safe layout fits, AC-3
applies.

### AC-5: Displayed help is dismissible

**Given** help is displayed for one of the classified dialogs, **when** the
user dismisses it, **then** the help is no longer displayed and the dialog
remains available with its non-help contents unchanged.

### AC-6: Validation remains visible

**Given** a dialog has a visible validation error, **when** its help is
requested or dismissed, **then** the validation error remains visible and is
not hidden in, or replaced by, the help.

## Functional requirements

- **FR-001**: The Attributes, Yes/No, Choice, Integer, Number and Date settings
  dialogs MUST show a `?` icon in the top-right corner and MUST NOT show their
  classified instructional text visibly inline.
- **FR-002**: Dialogs and content excluded by the approved inventory
  classification MUST NOT receive a help icon or have their content moved.
  This includes the entire removal confirmation, About, value editors, inline
  Text/Currency settings and native file-picker/import UI.
- **FR-006**: Existing wording and meaning of moved help MUST be preserved.
  Date custom-format help MUST retain its existing conditional behavior.
- **FR-003**: Help MUST be hidden when its dialog first appears and MUST be
  displayed outside that dialog only after the user requests it, using right
  placement when it fits, left placement otherwise, and a separate
  stacked-below layout if neither side fits. Exception: if none of these
  arrangements can show a usable, dismissible panel without hiding currently
  visible validation errors, or the viewport is too small to show such a
  panel, help MUST remain closed; if an open panel becomes unable to fit safely
  after a viewport change, it MUST close. The dialog, draft, and validation
  errors MUST remain available and unchanged. Optional unavailable-help
  feedback is omitted; no status or message is required. Constitution v3.2.0 separately requires a
  minimum physical screen diagonal of 17 inches and support for 1280 x 720
  logical-pixel viewports and larger on both supported targets. These
  requirements do not define help-panel safe-fit geometry.
- **FR-004**: Users MUST be able to request help by pointer and keyboard and
  dismiss displayed help.
- **FR-005**: Requesting or dismissing help MUST NOT change the dialog's other
  contents or hide or replace visible validation errors.

## Success criteria

- **SC-001**: All dialogs with help content meet AC-1 through AC-6; no dialog
  without help content displays a help icon.
- **SC-002**: In all tested help dialogs where a safe layout fits, help starts
  hidden, can be requested using both pointer and keyboard, is displayed
  outside the dialog, and can be dismissed without losing dialog contents or
  visible validation errors.
- **SC-003**: In a tested viewport where neither side placement nor the
  stacked-below layout can show a usable, dismissible panel without hiding
  visible validation, or where the viewport is too small to show such a panel,
  requesting help leaves it closed; resizing an open help panel into either
  condition closes it. The dialog, draft, and validation remain visible and
  unchanged.
- **SC-004**: Verification covers the application on both supported targets,
  native Windows and browser, at a 1280 x 720 logical-pixel viewport and
  larger. This is a platform-support verification expectation, not a claim
  that help safely fits at 1280 x 720 or any other particular viewport. The
  constitutional minimum physical screen diagonal of 17 inches is separate
  from the logical viewport requirement; the two measurements must not be
  equated.

## Edge cases

- A dialog with no help content has no help icon.
- A dialog with a visible validation error continues to show that error while
  help is requested or dismissed.
- Help remains hidden before the user requests it.
- If neither side placement nor stacked-below can show a usable, dismissible
  panel without hiding visible validation, help does not open; if that
  condition arises while help is open after a viewport change, help closes and
  validation remains visible.
- If the viewport is too small to show a usable, dismissible help panel, help
  does not open; if that condition arises while help is open after a viewport
  change, help closes.

## Open UX questions

- Exact dimensions and visual styling may use the simplest reasonable
  consistent implementation of the approved placement and interaction
  behavior; no separate detailed threshold approval is required.
- How can the approved dismissal, keyboard and focus behavior be realized
  consistently on supported targets?
- How should the external presentation adapt to supported viewport sizes?
- Optional unavailable-help status or explanatory feedback is not required.
  The simple behavior is to keep help closed and preserve the dialog, draft,
  and visible validation. This is an implementation decision to omit optional
  feedback, not an approval of a status or message behavior. Constitution
  v3.2.0 separately requires a minimum physical screen diagonal of 17 inches
  and support for 1280 x 720 logical-pixel viewports and larger on both native
  Windows and browser targets; neither requirement establishes that help
  safely fits at those dimensions.

These details may use the simplest reasonable consistent implementation.
They do not change the approved requirement that help is external to the
dialog, initially hidden, accessible by pointer and keyboard, and dismissible
when a safe layout fits. The approved no-safe-fit exception is recorded above;
optional unavailable-help feedback is omitted.

## Bounded architecture gate

On 2026-12-19, the user clarified that a bounded architecture proposal may
proceed using the approved behavior: do not show help when no safe layout
fits, and close it if an open panel becomes unsafe after a viewport change.
No approved behavior is ambiguous enough to block that bounded proposal.
The proposal omits unavailable-help feedback rather than defining or approving
a status or message.

The applicable specification and core UX approval gates are complete. The pure placement selector
is an independent requirements step: the approved right, left, below, then
no-placement precedence is fully specified for candidates already classified
as safe or unsafe. That isolated selector test and implementation do not
decide feedback, render UI, measure geometry, or claim that a candidate
actually fits, so the feedback decision does not block that step. This does
not itself define later UI behavior or a safe-fit threshold. The user's later
direction permits integration to proceed with reasonable engineering
decisions. Constitution
v3.2.0 requires both supported targets to support 1280 x 720 logical-pixel
viewports and larger, separately from the minimum 17-inch physical screen
diagonal; neither requirement establishes help safe-fit geometry.

On 2026-12-19, the user reiterated, “if help can not fit: do not show.” This
reaffirms the already-approved no-safe-fit outcome. The user later explicitly
directed: “please do not bother about this edge case”; they do not require
questions for detailed fit thresholds or optional unavailable-help status and
do not want speculative edge-case approvals repeated. This direction does not
approve or adopt the former draft safe-fit oracle. It authorizes reasonable
engineering decisions for the simplest consistent implementation while
preserving right, left, below placement and validation. Optional unavailable
help feedback is omitted rather than specified or approved. Independent
test-first work may use observable behavior and repository standards.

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
- [x] On 2026-12-19, the user explicitly approved the existing-dialog
  classification recorded in [help-inventory.md](./help-inventory.md):
  move instructional text—including shortcuts and staged-save guidance—from
  Attributes and Yes/No, Choice, Integer, Number and Date settings into
  external help; preserve existing wording and the conditional Date
  custom-format behavior. Exclude the entire removal confirmation (including
  its cancellation instructions), About, value editors, inline Text/Currency
  settings and native file picker. Keep confirmation consequences,
  validation errors and About content visible. This approval classifies
  existing content; it does not claim that content has moved or that a help
  icon has been implemented.
- [x] On 2026-12-19, the user explicitly approved right placement when it fits,
  left placement otherwise, and a separate stacked-below fallback when neither
  side fits. The user also explicitly approved keeping help closed when no
  arrangement fits without hiding visible validation (and not showing it when
  the viewport is too small). The user did not approve an unavailable-help
  feedback message or a detailed help safe-fit threshold. The implementation
  omits optional feedback and uses a simple reasonable fit check.
  Constitution v3.2.0 separately requires a minimum 17-inch physical screen
  diagonal and native Windows/browser support for 1280 x 720 logical-pixel
  viewports and larger. Neither value is a help safe-fit threshold.
- On 2026-12-19, the user reiterated, “if help can not fit: do not show.”
  This confirms the approved no-safe-fit outcome; it is not a new presentation
  choice and does not approve either unavailable-help feedback option or the
  draft safe-fit oracle. The 17-inch physical diagonal and 1280 x 720 logical
  viewport requirements remain distinct; neither establishes that help fits.
- On 2026-12-19, the user explicitly authorized a bounded architecture
  proposal despite the open feedback decision, without authorizing
  implementation or approving any feedback choice.
- [x] Core UX presentation was explicitly approved on 2026-12-19; this remains
  the approved interaction direction for right/left/below placement, external
  help, pointer/keyboard access, dismissal, scrolling and validation
  preservation.
- [x] The user later explicitly directed that implementation should not be
  blocked on detailed fit thresholds or optional unavailable-help feedback.
  The implementation should choose a simplest reasonable safe-fit check and
  omit optional feedback. This approval does not make the old draft oracle
  approved or add a status/message requirement.
- The former draft safe-fit oracle remains unapproved. It is superseded as an
  approval gate and should not be reused as a speculative fragment-level oracle.
- The 17-inch physical diagonal and 1280 x 720 logical-pixel viewport support
  remain separate constitutional requirements; neither is a help-fit threshold.
