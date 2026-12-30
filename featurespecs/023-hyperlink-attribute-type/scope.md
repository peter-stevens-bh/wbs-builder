# Feature 023: Hyperlink attribute scope

**Status:** Reopened at user request on 2026-12-29. Separate Grid and Tree
context-menu link choices are implemented but awaiting interactive verification.
Ctrl+K is implemented with the user's accepted timing limitations; physical
native interaction, browser navigation, popup behavior, and accessibility remain unverified. The acceptance
criteria below are approved scope, not claims of completion.

Scope, acceptance criteria, and the six follow-up product
recommendations were approved on 2026-12-29. On the same date, the user
replaced Ctrl-click in Grid and Tree with a separate open button beside the
description. The user subsequently placed the editor icon beside the URL
field and requested HTTPS prefixing for scheme-less entries, while rejecting
explicit non-HTTPS schemes. Platform and accessibility feasibility remain
unverified.

## Outcome

Let users associate a descriptive hyperlink with a work package and open its
target from Grid or Tree.

## Scope

### In scope

- Create Hyperlink attributes using the existing attribute name as the title.
  A work package can have multiple Hyperlink attributes, each with its own
  description and URL.
- Edit and open hyperlinks in Grid and Tree.
- Preserve Hyperlink values in native JSON, XML, and YAML files and support
  undo of committed edits.
- Provide a keyboard-accessible **Open link** icon with a tooltip beside the
  URL field in the hyperlink editor, and an **Open link** action through
  Grid/Tree package navigation. It opens the URL without saving or closing an
  editor.

### Out of scope

- Importing Hyperlink attribute values from Excel.
- Converting an existing saved attribute to Hyperlink.

### Existing behavior preserved

- Tree cards show only the first visible attribute. Other hyperlinks are
  accessible through the work-package editor, where each hyperlink is
  identified by its attribute name and can be edited through the established
  package-editing flow.
- A blank description remains blank; do not substitute an invented placeholder
  or label in the Grid or Tree display.
- Existing attributes and unrelated project behavior remain unchanged.

## Acceptance criteria

### AC-1: Create Hyperlink attributes

**Given** the attribute definitions editor,
**When** a user creates a new Hyperlink attribute,
**Then** its title is its attribute name and a work package can have values for
multiple Hyperlink attributes.
New Hyperlink definitions and their package values initially have an empty
description and URL; no configurable default is included.
**When** a user attempts to convert an existing saved attribute to Hyperlink,
**Then** the conversion is not allowed and existing data remains unchanged.

### AC-2: Validate description and URL

**Given** a hyperlink editor,
**When** a user enters a description and URL,
**Then** the description is limited to 20 Unicode scalar values and the URL may
be empty or a valid HTTPS URL starting with `https://`, with a nonempty host.
On URL blur, Save, or Open, a nonempty scheme-less entry is prefixed with
`https://` before validation; an explicit non-HTTPS scheme such as `http://`
is rejected, not prefixed or upgraded. Empty values remain empty. Scheme-less
hostnames with a port are recognized when the host is dotted or `localhost`;
ambiguous single-label host-and-port entries require an explicit `https://`.
The URL is limited to 2 KB, interpreted here as 2,048 UTF-8 bytes including
the prefix; the description is not part of this URL limit. Entries without a
scheme are interpreted as hostnames; malformed URLs, explicit other schemes,
absolute file paths, and over-limit URLs are rejected with an error, not
truncated. A nonempty URL requires a description that is
not whitespace-only. Invalid values cannot be saved.
**When** the user clears the URL,
**Then** the description remains unchanged.

### AC-3: Display and edit

**Given** a work package with a Hyperlink attribute,
**When** it is displayed,
**Then** the Grid cell shows its description, as does the Tree card when that
attribute is first visible. Other hyperlinks remain available in the
work-package editor.
**When** a user clicks the hyperlink description,
**Then** a dialog opens with its description and URL. If its work package was
not selected, the same click selects it and immediately opens the dialog.
In the work-package editor, other hyperlinks are identified by their attribute
names and can be opened for editing through that editor's established flow.
An empty description is displayed as empty, not replaced with a placeholder.

### AC-4: Paste a URL

**Given** the hyperlink editor is open,
**When** the user presses Ctrl+K with a valid URL in the clipboard,
**Then** it replaces the entire URL in the draft.
**When** the clipboard is empty or invalid,
**Then** an error is shown and the URL remains unchanged.

### AC-5: Open a hyperlink

**Given** a work package with a nonempty URL,
**When** the user activates the open button beside its description in Grid or
Tree,
**Then** if the work package was not selected, it is selected first; the URL
opens in the default browser on desktop or a new browser window in the web
application, without opening the edit dialog.
**When** the user invokes the keyboard-accessible **Open link** icon in the
editor or the **Open link** action through Grid/Tree package navigation,
**Then** an unselected work package is selected first, the URL is opened, and
no draft is saved or editor closed.
The editor action opens the URL currently visible in that editor, including a
nested child's draft; an empty or invalid draft produces feedback without
falling back to the saved URL. A valid URL may be opened even if the draft
description is invalid. Outside an editor, the action uses the committed value
of the chosen attribute.
**When** a user opens the selected package's Grid row or Tree card context menu,
**Then** its separate menu offers **Open link** and a keyboard-navigable choice
by Hyperlink attribute name, including empty links. Reuse the Context Menu key
or Shift+F10 to open each menu; do not add a global shortcut or merge the menus.
**When** the URL is empty or opening fails,
**Then** the application reports the problem (including “No URL is set” for an
empty URL) and leaves project data unchanged.

### AC-6: Save, cancel, and recover

**Given** a hyperlink editor opened from Grid,
**When** the user saves or cancels,
**Then** Save commits the description and URL together, while Cancel discards
the draft.
**Given** a hyperlink editor opened directly from a Tree card,
**When** the user saves or cancels,
**Then** Save commits the pair as one edit and one undo unit; Cancel discards
the draft. Validation or commit failure retains the editor and draft with an
actionable error.
**Given** a hyperlink editor opened from the Tree work-package editor,
**When** the user saves the child,
**Then** its changes are staged in the parent and are not yet committed.
Child Cancel discards child edits; parent Cancel discards the parent draft.
Parent Save commits the staged work-package changes atomically.
If parent Save fails, the parent stays open with its draft and an actionable
error, and committed definitions and work-package values remain unchanged.

### AC-7: Responsive, keyboard-accessible editing

**Given** the hyperlink editor is open,
**When** it is displayed in a viewport narrower than the standard dialog width,
**Then** it fits the available width, its content remains reachable, and its
actions remain visible. Fields have persistent visible labels and keyboard
focus is visible; the **Open link** icon is keyboard-accessible.
The minimum target is 360 × 320 logical pixels of application content;
native/browser pointer and keyboard interaction must be tested at that size.
This is not a native outer-window minimum or a demonstrated capability.
Assistive-technology behavior is not verified by this
criterion; do not claim accessibility compliance without that verification.

### AC-8: Preserve data and undo

**Given** a project containing Hyperlink attributes,
**When** it is saved and reopened in JSON, XML, or YAML,
**Then** attribute titles, descriptions, URLs, and empty values are preserved.
**When** a committed hyperlink edit is undone,
**Then** its previous values are restored.
The updated application reads existing schema-1 files. It writes schema 2 when
a Hyperlink definition is present, including when values are empty or no
packages exist, and schema 1 when the entire document is representable by
schema 1. Old strict readers reject schema-2 files; no silent data loss or
general old-reader compatibility is assumed.

### AC-9: Protect Excel import

**Given** an existing Hyperlink attribute,
**When** an Excel workbook contains a column matching that attribute,
**Then** the import is rejected with a clear error and the current project
remains unchanged.

## Open assumptions

- The 2 KB limit is interpreted as 2,048 UTF-8 bytes of the URL string.

## Remaining feasibility gates
- Validate the same HTTPS-only, 2 KB rule for entered, pasted, saved, loaded,
  and opened values. Safe launch and accurately reporting platform failures
  remain feasibility gates. HTTPS alone does not establish that a destination
  is trustworthy or that navigation and redirects are secure.
- Native/browser support for the open button, Ctrl+K clipboard access,
  user-gesture/new-window behavior, and launch-failure reporting is
  unverified. Test the actual supported targets and bring infeasibility back
  for a product decision; do not silently remap shortcuts or weaken approved
  behavior.
- Keep the approved **Ctrl+K** wording. Any Command alias or platform-specific
  remapping requires platform verification and user approval; native/browser
  behavior is not verified.
- Native and browser screen-reader roles, announcements, and modal semantics
  remain unverified. Do not claim accessibility compliance without
  assistive-technology verification.

## Deferred

- Importing Hyperlink attribute values from Excel.

## Approval

- [x] The user approved this scope and its recorded UX recommendations on
  2026-12-29, and subsequently approved the six follow-up recommendations on
  the same date. The user subsequently restricted hyperlinks to HTTPS and
  set a 2 KB maximum. Platform feasibility and accessibility remain unverified.

See the [feature input](../023-hyperlink-attribute-type.md) and
[product-owner results](./product-owner.md) for the discussion. This approved
scope supersedes the initial input where their requirements differ.
