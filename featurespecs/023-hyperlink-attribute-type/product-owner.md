# Product owner results

**Current policy:** The user subsequently restricted nonempty hyperlinks to
valid HTTPS URLs starting with `https://`, with a 2 KB limit. For planning,
interpret 2 KB as 2,048 UTF-8 bytes of the URL, including its prefix.
[scope.md](./scope.md) supersedes contrary historical decisions below.

## 2026-12-28: Initial discovery

**Status:** Awaiting clarification; scope and acceptance criteria are not
approved.

The requested feature adds a Hyperlink attribute for work packages, with a
description of at most 20 characters, an editable link, Ctrl-click activation
in the table, and Ctrl+K paste. Desktop and browser behavior are both in scope.

Open questions:

- The input says the description can be changed in the table or Tree and also
  says it is defined by the attribute and cannot be changed there. Which is
  intended?
- Which link targets are allowed, and should empty or invalid links be accepted?
- Does Ctrl-click activation also apply in Tree, and should it work directly on
  an unselected item?
- Where does Ctrl+K apply, and should pasted text replace the link or be
  inserted at the cursor? What happens with invalid clipboard contents?

Further decisions, including the exact description character-counting rule,
display behavior, persistence, and compatibility, remain to be clarified.

## 2026-12-28: Initial answers

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- The description belongs to the definition, may be changed there, and cannot
  be edited in the table.
- Any valid URL is an allowed target.
- Opening applies to selected items.
- Ctrl+K replaces the entire link only when the clipboard is valid.

Still open: empty and manually entered invalid links; the exact scope of
selection and Tree activation; description editing in Tree; Ctrl+K focus and
invalid-clipboard feedback; URL validity semantics; display, persistence,
compatibility, and the description's character-counting rule.

## 2026-12-28: Link validation

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Empty links are allowed.
- Invalid URLs entered by the user must be rejected with an error.

## 2026-12-28: Absolute links

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Relative links and plain file paths are not allowed.

## 2026-12-28: Link activation

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Ctrl-click opens the link in both Grid and Tree when the work package is
  selected.

## 2026-12-28: Invalid clipboard

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- If Ctrl+K encounters an invalid or empty clipboard, show an error and leave
  the link unchanged.

## 2026-12-28: Description requiredness

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Whether the description may be empty remains open; the user chose to move
  on without deciding it.

## 2026-12-28: Revised title and description

**Status:** Requirements changed; scope and acceptance criteria are not
approved.

- The attribute has a title defined with the attribute and shown in the Grid
  column.
- The description belongs to the hyperlink and is editable along with it.
  This supersedes the earlier decision that the description belongs to the
  definition.
- The user cited Word's Insert Hyperlink as an interaction reference.

Open: whether Ctrl+K still pastes a valid clipboard URL or opens a hyperlink
editor; whether the title is the existing attribute name; description
requiredness and length; and the other unresolved display and compatibility
decisions.

## 2026-12-28: Editing flow

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Clicking the item to edit opens a dialog containing the description and URL.
- In the dialog, Ctrl+K replaces the URL with a valid clipboard URL. Invalid or
  empty clipboard contents leave the URL unchanged and produce an error.
- Whether a click on an unselected hyperlink selects it and opens the dialog
  immediately remains open.

## 2026-12-28: Direct editing

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Clicking an unselected hyperlink selects its work package and immediately
  opens the hyperlink editor.

## 2026-12-28: Tree visibility

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Tree cards continue to show only the first visible attribute. Other
  hyperlinks are edited through the work-package editor.

## 2026-12-28: Link display

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- The hyperlink description appears in the Grid cell and, when its attribute
  is first visible, on the Tree card.

## 2026-12-28: Clearing a URL

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Clearing the URL leaves the description intact so the user can add another
  URL later.

## 2026-12-28: Attribute title

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- The title is the existing attribute name, not a separate field.

## 2026-12-28: Description length

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Each hyperlink description remains limited to 20 characters. The exact
  counting unit has not yet been agreed.

## 2026-12-28: Description counting

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- The 20-character description limit counts Unicode scalar values, as for
  Emoticon descriptions.

## 2026-12-28: Excel import scope

**Status:** Awaiting further clarification; scope and acceptance criteria are
not approved.

- Importing Hyperlink attribute values from Excel is out of scope.

## 2026-12-28: Proposed scope and acceptance criteria

**Status:** Proposed; not approved.

The user chose to move on without deciding how a matching Hyperlink column
affects Excel import. The following recommendations are not yet decisions.

### Scope

- Add a Hyperlink attribute using the existing attribute name as its title.
  Each work package stores its own description and URL.
- Support editing and opening links in Grid and Tree, with existing Tree
  first-visible-attribute behavior.
- Preserve existing native project formats, undo behavior, and unrelated
  attribute behavior. Importing Hyperlink values from Excel is out of scope.

### Proposed acceptance criteria

1. A description has at most 20 Unicode scalar values. A URL may be empty;
   otherwise it must be a valid absolute URL. Relative URLs and plain paths are
   invalid. The application imposes no URL length limit.
2. The Grid cell and, when first visible, Tree card show the description.
   Clicking a hyperlink, including on an unselected work package, selects it and
   opens an editor for its description and URL.
3. In the editor, Ctrl+K replaces the URL only if the clipboard contains a
   valid URL. Invalid or empty clipboard contents show an error and leave the
   existing URL unchanged. Invalid manual entry cannot be saved.
4. Clearing the URL preserves the description. Ctrl-clicking a selected
   hyperlink opens its URL in the default browser on desktop or a new window
   in the browser. Failure to open is reported without changing project data.
5. Saving a Grid hyperlink edit commits the pair; Cancel discards it. When
   opened inside the Tree work-package editor, child Save stages the pair,
   parent Save commits it atomically, and either Cancel discards its own draft.
   A failed parent Save keeps the parent and draft open with an actionable
   error and leaves committed data unchanged.
6. Native JSON, XML, and YAML save and reopen preserve titles, descriptions,
   URLs, and empty values. Undo restores committed edits.

### Recommendations requiring agreement

- Descriptions may be empty; Ctrl-clicking an empty URL reports that no link is
  set.
- A workbook containing a matching Hyperlink column is rejected with a clear
  error, leaving the current project unchanged.
- Conversion to Hyperlink is allowed only when all existing values for that
  attribute are empty.

## 2026-12-29: Scope summary

**Status:** Draft; scope and acceptance criteria are not approved.

- At the user's request, summarized the discussion in [scope.md](./scope.md).
- Recommendations and unresolved decisions remain explicitly unapproved.

## 2026-12-29: Reviewed recommendations

**Status:** Awaiting clarification and explicit approval.

- The user edited the draft to require a description when a URL is set.
- The user changed the draft to prohibit conversion of an attribute to
  Hyperlink.
- Clarify whether the conversion restriction applies only to existing saved
  attributes, while allowing Hyperlink to be selected for a new definition.
- The remaining safeguards are still marked as recommendations in the draft.

## 2026-12-29: Creation and multiple hyperlinks

**Status:** Awaiting clarification and explicit approval.

- New Hyperlink attributes are allowed; existing saved attributes cannot be
  converted to Hyperlink.
- A work package can have multiple Hyperlink attributes.
- Clarify whether Tree cards still display only the first visible attribute,
  or whether multiple hyperlinks should be displayed simultaneously.

## 2026-12-29: Tree display confirmed

**Status:** Awaiting explicit scope and acceptance-criteria approval.

- A work package may have multiple Hyperlink attributes, while its Tree card
  continues to display only the first visible attribute.
- Recommended clarifications: a whitespace-only description does not satisfy
  the requirement for a description when a URL is set; attempting to open an
  empty URL reports that no link is set.

## 2026-12-29: Scope approved

**Status:** Scope and acceptance criteria approved.

- The user approved the revised scope and remaining safeguards, including
  the two recommended clarifications, and requested an update to
  [scope.md](./scope.md).
- No implementation, UX design, architecture, or verification is implied by
  this approval.

## 2026-12-29: UX advice requested

**Status:** Approved scope handed to UX; advice awaits review.

- The UX designer recorded proposed advice in [ux.md](./ux.md).
- The advice identifies open interaction and accessibility decisions; it does
  not change the approved scope.

## 2026-12-29: Approved UX recommendations reviewed

**Status:** Approved product behaviors recorded; definitive architecture
handoff is blocked on unresolved product choices.

- The user explicitly approved all five recommendations in [ux.md](./ux.md).
  [scope.md](./scope.md) now records the resulting approved behaviors:
  - Ctrl-clicking an unselected Grid/Tree hyperlink selects its work package and
    opens the URL without opening the edit dialog.
  - A labeled, keyboard-accessible **Open link** action opens the URL without
    saving a draft or closing the editor. Invoking it for an unselected
    package selects that package first.
  - Tree cards retain the first-visible-attribute rule; blank descriptions are
    not replaced with invented placeholders. Other hyperlinks remain
    accessible in the work-package editor and are identified by their
    attribute names.
  - The editor adapts to a narrower viewport while keeping content reachable
    and actions visible; visible field labels and keyboard focus are required.
  - The approved Ctrl+K and Ctrl-click wording is retained. Platform remapping
    and assistive-technology support are not claimed as verified.
- Open decisions remain: the exact keyboard binding and menu placement for
  **Open link**, and the minimum supported viewport. These were not supplied by
  the user and are not inferred or approved. Resolve them before finalizing
  interaction placement and responsive constraints.
- Native/browser platform behavior, screen-reader behavior, and tests remain
  unverified. No implementation, UX verification, or accessibility compliance
  is claimed.
- The user requested initial architect advice, but the product decisions above
  leave the interaction entry point and responsive boundary materially
  underspecified. A definitive architecture handoff awaits clarification
  that completes those acceptance details.

## 2026-12-29: Preliminary architect advice

**Status:** Initial advice received; definitive architecture remains blocked.

- At the user's request, the architect recorded preliminary feasibility and
  risks in [architect.md](./architect.md), without implementing the feature.
- Additional open product questions are recorded in [scope.md](./scope.md):
  the URL used by an editor's Open link action, the direct Tree-card edit
  commit boundary, initial values, and older-reader compatibility.
- Platform launch and clipboard behavior and accessibility remain unverified.

## 2026-12-29: Product-owner review of architect recommendations

**Historical status:** Recommendations recorded for user decision at the time
of review. The later approval below supersedes the pending-approval wording.
No implementation or feasibility verification is claimed.

The UX review is reconciled below. It agrees with the proposed separate
Grid/Tree context-menu approach, the proposed narrow-viewport test target as a
candidate, the direct-Tree-editor Grid-like commit boundary, use of the
visible draft URL, and an empty initial value, while requiring approval and
verification where applicable. It identifies the HTTP/HTTPS-only proposal as
conflicting with approved behavior. The architect's recommendations do not
revise the approved scope by themselves.

### Review of all eight recommendations

1. **Keyboard Open link and multiple hyperlinks — recommend approval, pending
   user decision.** Keep the Grid row context menu and Tree card context menu
   separate and put an **Open link** entry in each. Let the user choose a
   specific Hyperlink by its attribute name, including empty links, using
   keyboard-navigable menu/choice interactions. Reuse the existing Context
   Menu key or Shift+F10 to open the relevant view's menu; do not add a global
   shortcut. This makes the approved labeled action discoverable and
   unambiguous when a package has multiple hyperlinks or blank descriptions,
   without conflating the two existing navigation contexts.
   **Trade-off:** nested choices require keyboard, dismissal, focus-return,
   selection, and drag testing; Tree's existing menu does not demonstrate
   multi-item navigation. Menu placement, bindings, and choice behavior
   require explicit user approval. Verify each supported platform's
   invocation, and preserve existing selection and invalid-inline-draft
   guards.

2. **Minimum viewport — recommend 360 × 320 logical pixels of application
   content as a test target, pending user decision.** This makes the approved
   responsive requirement measurable without mistaking native outer-window
   dimensions for content dimensions. **Trade-off:** the small height may
   require scrolling and constrain visible actions; this target is neither
   demonstrated capability nor a native minimum window size. Obtain explicit
   approval before treating it as the acceptance threshold, then test native
   and browser content viewports, longer labels, errors, long URLs, and text
   scaling. If it cannot be met, report the measured limit rather than silently
   lowering the target.

3. **Ctrl-click, Ctrl+K, browser opening, and failure feedback — preserve
   approved semantics; feasibility gate, not a proposed scope change.** Test
   actual Iced input paths on supported native and browser targets, including
   modifier/event ordering, clipboard permissions and shortcut interception,
   popup/user-activation behavior, and observable native launcher failures.
   This preserves approved Ctrl-click and Ctrl+K behavior instead of
   substituting a platform shortcut without consent. **Trade-off:** a platform
   may intercept an event, deny clipboard access, or prevent/report a launch
   differently; successful handoff does not establish that a destination
   loaded. Record target/browser/OS results and distinguish those outcomes. If
   an approved interaction cannot be delivered, bring evidence and
   alternatives back for user approval. No product change is proposed now.

4. **HTTP/HTTPS-only activation — do not adopt.** Continue the approved rule
   that any valid absolute URL may be stored and activated; do not add an
   allowlist, unsupported-scheme message, or equivalent narrowing. This avoids
   silently changing approved AC-2/AC-5 behavior, including for schemes such
   as `mailto:`. The architect's safety concern is valid, but it is a
   feasibility and safe-launch question, not authority to narrow product
   behavior. **Trade-off:** platform or OS policies may refuse some valid
   schemes or make launch failure difficult to detect. Use a safe, non-shell
   launch path and report only what the platform can establish; do not claim a
   destination loaded. Test representative schemes and failure/non-mutation
   behavior. If safe activation of an allowed scheme cannot be supported,
   bring evidence for an explicit user decision before restricting it. The
   approved URL-validation rules remain unchanged meanwhile.

5. **Direct Tree-card editor transaction — recommend approval, pending user
   decision.** On direct Tree-card editing, Save should commit description
   and URL together as one edit/undo unit; Cancel should discard the draft;
   validation or commit failure should leave the editor open with its draft
   and actionable feedback. A direct card edit has no open package-editor
   draft to stage into, so this avoids a hidden parent transaction. Keep the
   separately approved nested flow unchanged: child Save stages in the package
   editor and parent Save commits atomically. **Trade-off:** the same child
   editor has different commit behavior by entry point, which must be clear
   and tested. Obtain user approval and verify both boundaries and failure
   paths.

6. **Older-reader/schema policy — recommend approval of a compatibility
   policy, not UX behavior.** Continue reading existing schema-1 documents.
   Recommend writing schema 2 for documents containing a Hyperlink definition,
   even when its values are empty or no packages exist, while retaining
   schema-1 output when all content fits that format; older strict readers
   should reject schema-2 files rather than silently dropping data. This
   preserves ordinary existing files while making new data loss explicit.
   **Trade-off:** hyperlink-bearing files require an updated
   application, and versioned readers/writers add format complexity. Obtain
   explicit approval before making this a requirement. Specify and validate
   the schema and codec before implementation; verify old fixtures, all three
   formats, rejection behavior, malformed/unknown versions, and atomic
   failure. Do not promise old-reader compatibility or silent downgrade.

7. **Open link while editing — recommend the visible draft URL, pending user
   decision.** In an active editor, open that editor's URL draft, including a
   nested child's draft. An empty or invalid URL receives actionable feedback;
   a valid URL may be opened even if the description is invalid. Opening never
   saves, closes the editor, or changes either draft field. Clearing the draft
   must not fall back to the saved URL. Outside an editor, use the committed
   value for the explicitly chosen attribute. This matches the user's visible
   value and the approved non-saving action. **Trade-off:** users can open a
   destination that is not yet saved, so the action must not imply that it
   committed the draft. Obtain explicit approval and verify changed, cleared,
   invalid, and staged values.

8. **Initial value — recommend an empty description and URL pair, pending user
   decision.** Initialize the new definition's value and each package value
   empty. This avoids invented content, fits approved empty-value and
   blank-display behavior, and keeps each hyperlink independent.
   **Trade-off:** users must enter a description when setting a URL, and
   opening an empty value produces the approved “No URL is set” feedback.
   Obtain user approval and verify creation, persistence, and empty-link
   feedback. A configurable default is not proposed as part of this feature.

### Decisions requiring user approval and feasibility gates

- User approval is required for recommendations 1, 2, and 5–8. They are not
  approved by the existing scope sign-off or by UX agreement.
- Recommendation 4 is rejected as an unapproved narrowing. Approved
  any-valid-absolute-URL storage and activation remain in force; platform
  limitations may return for an explicit decision only after evidence.
- Recommendation 3 is a verification gate. Platform results may require a
  user decision if approved behavior is not feasible. Safe launch and accurate
  failure reporting under recommendation 4 also require platform evidence.
- No product-owner/UX disagreement warrants a second UX pass. The substantive
  conflict is between the architect's proposed scheme restriction and already
  approved product behavior; UX agrees the restriction cannot be adopted
  without user approval. The requested single UX review is sufficient unless
  later evidence identifies an actual blocking UX disagreement.
- Existing approvals remain unchanged: separate Grid and Tree menu contexts,
  approved Ctrl-click and Ctrl+K wording, activation of arbitrary valid
  absolute URLs, multiple Hyperlink attributes, blank-description display,
  Tree's first-visible-attribute behavior, the saved-attribute conversion
  ban, and Excel-import rejection.

See [scope.md](./scope.md) for the corresponding unresolved decision list,
[architect.md](./architect.md) for technical proposals and risks, and
[ux.md](./ux.md) for the single UX review. No code was written; no platform,
accessibility, or schema feasibility is verified; no implementation is handed
off.

## 2026-12-29: Follow-up recommendations approved

The user approved the six recommendations on keyboard/menu access, the
360 × 320 content viewport target, direct Tree-card transactions, schema and
old-reader policy, editor draft URL opening, and empty initial values.
[scope.md](./scope.md) records the approved behavior. This does not approve the
HTTP/HTTPS-only restriction or establish platform feasibility. Architecture
review and the platform verification gates remain open.

The architect subsequently identified an ambiguity between Windows paths and
one-letter-scheme absolute URIs. The user decided that `C:/docs/file.txt` and
`C:folder` are rejected as paths. [scope.md](./scope.md) records the decision;
the later HTTPS-only decision supersedes the earlier unrestricted-scheme policy.

## 2026-12-29: HTTPS and URL length decision

The user restricted nonempty hyperlinks to HTTPS and set a 2 KB maximum. Empty
URLs remain allowed. The working interpretation is 2,048 UTF-8 bytes of the
URL itself, including `https://`; the description retains its separate
20-scalar limit. Non-HTTPS URLs and over-limit URLs are rejected rather than
opened or truncated. The earlier one-letter-scheme ambiguity is no longer a
product blocker. Platform feasibility is still unverified.
