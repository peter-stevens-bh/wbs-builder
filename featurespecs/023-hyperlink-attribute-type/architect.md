# Feature 023 architect results

**Current policy:** The user subsequently restricted nonempty hyperlinks to
valid HTTPS URLs starting with `https://`, at most 2 KB. The working
interpretation is 2,048 UTF-8 bytes of the URL including its prefix. Earlier
unrestricted-scheme and unlimited-length recommendations are historical and
superseded by [scope.md](./scope.md).

## 2026-12-29 — Preliminary feasibility and risk assessment

**Historical preliminary assessment:** Later product approvals and the
first-slice review appear below; [scope.md](./scope.md) records current
decisions and feasibility gates. This assessment is not platform verification
or approval to implement.

### Decisions and feasibility gates

1. **Blocker — product:** Obtain the exact binding and placement of the
   keyboard-accessible Grid/Tree **Open link** action, including how a user
   identifies one of several hyperlinks. A shortcut and placement are
   recommended below, but require approval. The editor action itself is
   approved.
2. **Blocker — product:** Identify the supported minimum viewport before
   finalizing dialog sizing and testing. The existing shared panel has a
   fixed width and maximum height, not a demonstrated narrow-viewport solution
   (`src/ui/components/stdwidget_dialog.rs`, `panel` and `reading_panel`).
3. **Blocker — platform feasibility:** Establish whether browser and native
   targets can deliver the approved Ctrl-click, Ctrl+K clipboard read, and
   new-window/failure reporting. Browser interception, transient user
   activation, popup blocking, clipboard permissions, and native
   modifier/pointer behavior have not been tested. If a target prevents an
   approved behavior, escalate to the user rather than quietly remapping it.
4. **Blocker — safety versus activation:** Any valid absolute URL is allowed
   for storage; valid schemes can nevertheless invoke scripts, applications,
   or local resources. Browser and OS launchers may block or interpret some
   schemes, and a successful handoff cannot prove the destination loaded.
   Investigate a safe platform launch design and accurately report the
   observable result. Do not interpolate a URL into a shell command or navigate
   the application itself. If safely activating every allowed scheme or
   reliably reporting a failure is impossible, bring the conflict and evidence
   back to the product owner; do not impose an unapproved scheme allowlist,
   claim delivery, or weaken validation scope.
5. **Clarification to product owner:** A direct Tree-card click opens a
   hyperlink editor, while AC-6 specifies staging when the editor is opened
   *from* the package editor, not how a direct Tree-card editor commits. The
   existing card has no parent package draft on a single click. Confirm the
   intended commit/cancel boundary for this entry before finalizing it; do not
   silently turn direct editing into a package-editing workflow.
6. **Compatibility decision:** Document whether old application versions must
   open new hyperlink-bearing files and decide the schema/version and
   migration policy. The approved requirement is preservation by the updated
   application, not evidence that old binaries can understand the new kind.
   The existing reader accepts only schema 1 and rejects unknown structure
   and kinds (`src/persistence/document.rs`,
   `specs/009-import-export/contracts/native-file-contract.md`).
7. **Clarification to product owner:** When **Open link** is used from an
   editor containing unsaved changes, confirm whether it opens the current
   draft URL or the last saved URL, and how an invalid draft is handled.

No workflow-triage selection was found in the feature directory. Its
cross-cutting persistence, async, undo, and product risks meet the local
hard-escalation criteria; this assessment does not initialize or change any
workflow artifacts.

### Advice for resolving the blockers

**Status:** Recommendations for product-owner and user review, not approved
changes. Feasibility and accessibility must still be verified. In particular,
the activation policy below proposes a change to the approved scope.

1. **Keyboard action and multiple hyperlinks — recommend:** Put a focusable,
   labeled **Open link** button in the hyperlink editor. Outside the editor,
   add **Open link** to each view's *own* existing package context menu: the
   Grid row menu and the separate Tree card menu. Reuse the existing Context
   Menu key or Shift+F10 to open the selected package's menu; do not add a
   separate global shortcut. The existing dispatch is in
   `src/app/workspace.rs` and `src/ui/components/stdwidget_wbs_table.rs`.
   List the package's Hyperlink attributes by attribute name under that action
   so the user explicitly selects the intended link even when there are
   several or the description is blank. Include empty links so activation can
   report the approved “No URL is set” feedback. Preserve the existing
   selection and invalid-inline-draft guards.

   This is not a single shared context menu: the two menus keep their own
   behavior and may share only suitable non-UI logic. The Tree menu currently
   has one action and its Previous/Next events do not change selection
   (`src/view/org_chart/context_menu.rs`, `src/app/workspace/chart.rs`);
   multi-item navigation and an accessible attribute chooser must therefore
   be designed and tested, not assumed. Verify keyboard opening, navigation,
   activation, dismissal, focus return, and multiple links in both views.
   Confirm this placement and binding with the user and UX designer.

2. **Minimum viewport — recommend:** Use **360 × 320 logical pixels of
   application content viewport** as the initial minimum acceptance target,
   subject to user approval and native/browser testing. This deliberately
   exercises a viewport narrower than the recommended 480-pixel dialog width.
   It is a proposed test target, not a measured capability or a new window
   minimum. At that size, fit the panel to the available width, keep actions
   visible, and scroll content and focus into view; test longer labels,
   validation errors, long URLs, and increased text scaling. Record actual
   browser content dimensions separately from the outer native window size.
   The existing 520 × 320 native minimum in `src/app.rs` applies only in
   expanded title-bar mode and is not evidence that the feature meets this
   target. If testing fails, report the measured limit and seek a product
   decision instead of silently lowering the standard.

3. **Ctrl-click, Ctrl+K, and new-window feasibility — recommend:** Before
   committing to a platform adapter, run a small, isolated feasibility
   experiment on each supported native and browser target. Exercise the
   actual Iced input route, not just a standalone browser API:
   - Verify modifier and pointer event ordering for selected and unselected
     Grid cells and Tree cards, including selection, drag, and edit suppression.
   - Test Ctrl+K with permitted, denied, empty, and invalid clipboard contents
     while the editor is active; confirm whether the browser intercepts the
     shortcut and whether the read remains within user activation.
   - Test a direct user-triggered browser open with popups allowed and blocked,
     opener isolation enabled, and both Ctrl-click and keyboard activation.
     Verify what the browser actually reports: a null window handle must not
     automatically be classified as blocked without establishing the effect
     of the chosen isolation mode.
   - On native targets, verify a non-shell launcher and its observable
     handoff errors. On both targets, record browser/OS versions and distinguish
     an accepted handoff from a successfully loaded destination.

   Map results and errors to the initiating editor or workspace and guard
   against stale clipboard completions. A browser popup may need to be invoked
   synchronously in the user gesture rather than after an asynchronous Task;
   verify this instead of assuming Iced's event route preserves activation.
   If any approved interaction or failure feedback cannot be delivered,
   provide the evidence and alternatives to the product owner; do not silently
   remap Ctrl+K or Ctrl-click or claim that a destination loaded.

4. **Safe activation of arbitrary URL schemes — recommend a product
   change:** Continue to **store and validate any valid absolute URL** as
   approved, but initially allow activation only for `http` and `https`.
   For every other valid scheme, show an explicit unsupported-scheme message
   and leave the stored value and draft unchanged. This separates lossless
   data storage from triggering scripts, local resources, or external
   applications. Use a platform launcher without shell interpolation, and
   do not navigate the application window. Successful handoff must not be
   presented as proof that the destination opened.

   **Trade-off:** this changes AC-5, which currently permits opening any valid
   absolute URL; in particular, links such as `mailto:` would be stored but
   not opened. Obtain explicit user approval for that limitation before
   implementing it. If other schemes are required, assess their target
   behavior and risks individually with the product owner; do not assume all
   can be safely launched or that every blocked launch can be detected.
   Regardless of the decision, test mixed-case schemes, malformed and empty
   URLs, platform refusal, and non-mutation on failure.

5. **Direct Tree-card edit — recommend:** Treat a hyperlink editor opened
   directly from the Tree card like a Grid cell editor: Save validates and
   commits the complete pair as one edit and one undo step; Cancel discards
   its draft. On validation or commit failure, retain the draft and show the
   error. This avoids creating a hidden package draft. Keep the separately
   approved nested flow unchanged: a child opened from the work-package editor
   stages to that parent, whose Save is the atomic commit. Ask the user to
   confirm this distinction; test both entry points and their failure paths.

6. **Old-reader and schema policy — recommend:** Continue to read existing
   schema-1 files without changing their meaning. Write schema 2 for documents
   containing a Hyperlink definition, with an explicit Hyperlink kind and
   pair representation; keep writing schema 1 when the entire document is
   representable by the current schema-1 contract. Old strict readers should
   reject schema-2 files instead of silently dropping hyperlink data. Inform
   users that such files require the updated application; do not promise
   forward compatibility. If older versions must open hyperlink-bearing
   files, stop for a separate, explicitly approved export/compatibility
   design rather than silently dropping data.

   This requires explicit schema-1 and schema-2 readers and content-dependent
   writer selection: the current `validate_schema_version` only accepts one
   version (`src/persistence/document.rs`). Specify schema-2 structure and
   codec before implementation; do not merely change the version constant.
   Test old fixtures and schema-1 output, all three formats with schema 2,
   rejection by the current old reader, malformed and unknown versions, and
   atomic failure. Schema-1 output remains readable only by older versions
   that already support every kind present in that document.

7. **Open action in an unsaved editor — recommend:** Open the URL currently
   visible in the active hyperlink editor, including a child editor's draft,
   rather than a different saved value. Validate that URL alone for opening:
   an empty, invalid, or disallowed-to-open URL gets actionable feedback;
   a valid URL may be opened even if the description draft is invalid because
   opening does not save. Never commit, close the editor, or alter either
   draft field. An Open action outside an editor uses the selected package's
   committed value. Ask the user to approve this distinction and the proposed
   activation policy above; test changed, cleared, invalid, and staged URLs.

8. **Initial value — recommend:** Initialize each newly created Hyperlink
   definition and each of its package values with an empty description and
   empty URL, rather than inventing a description or destination. This is
   valid under AC-2 and preserves the approved blank display. Confirm whether
   a configurable default is wanted before specifying settings or persistence;
   do not assume it is in scope. Test creation, saving/reopening, and opening
   an empty link.

**Recommended order:** Obtain product decisions on items 1, 2, and 4–8;
perform item 3's platform experiment before finalizing launch and clipboard
architecture. If evidence changes an approved behavior, return it for explicit
approval. Only then finalize the implementation plan and acceptance tests.

### Recommended representation, contingent on compatibility policy

`WorkPackageData` and the public `WorkPackage` trait currently expose
`HashMap<AttributeId, String>` (`src/model/work_package.rs`). Native
`AttributeValueDocument.value` is a string; `CellEdit.before/after` and
package drafts are strings as well. A small compatible-with-existing-callers
option is a new `AttributeType::Hyperlink` plus a domain `HyperlinkValue`
pair and a **kind-specific, versioned, reversible string codec**. Keep the
ordinary empty string as the empty pair, and encode every nonempty pair with
an unambiguous ASCII-safe representation; expose typed encode/decode and
validation rather than allowing callers to split or display the encoded text.
Use a lossless encoding for both strings (including control characters and
XML line-ending-sensitive characters), with no application-defined URL
length limit. A byte-length-prefixed or ASCII encoding must be fully specified
and tested before adoption; never use an ambiguous delimiter. This is a
representation option, not a claim that the existing wire schema already
supports hyperlinks. `src/persistence/README.md` requires model independence
from persistence DTOs and serializers.

The alternative is a typed value enum or a separate map in `WorkPackageData`;
that makes the pair explicit but changes public/domain interfaces, ordered
values, persistence DTOs, package drafts, and undo more broadly. Avoid two
independently committed attribute IDs: those would make the pair and undo
non-atomic and break the one-value-per-definition contract. Never interpret
ordinary attribute strings as encoded hyperlink values.

The domain validator must count `description.chars()` (Unicode scalar
values), permit an empty URL and retain the description when it is cleared,
require a non-whitespace description for nonempty URLs, and accept any valid
absolute URL without an app-defined maximum. Reject relative references and
plain file paths explicitly; do not assume a generic URL parser rejects every
Windows drive path. Select and verify a suitable parser against native and
WASM, preserving the entered value losslessly rather than silently normalizing
it. `Cargo.toml` currently has no direct URL parser dependency. Validate at
the domain/persistence boundary as well as on UI blur and Save.

Attribute names remain titles; each package/attribute ID owns an independent
pair. An empty initial pair for a new definition is a recommendation, not an
approved default.
Disallow conversion **of any existing saved non-Hyperlink definition**, even
when its values are empty or no WBS exists. The definitions editor retains
`original` IDs (`stdwidget_attribute_editor/mod.rs`); enforce the rule both
there and at the project/domain boundary by comparing committed IDs and kinds,
including `ProjectState::apply_definitions`'s no-WBS branch. Existing
`WorkBreakdownStructure::apply_definitions_with_removals` guards Date and
Emoticon conversion only for nonempty values, so it is insufficient as-is.
New unsaved definitions may choose Hyperlink. Do not convert existing values.

### Native persistence and import

- Add an explicit kind mapping in `src/persistence/document.rs` and both
  directions of `src/persistence/attribute_definition/mod.rs`; update the
  XML kind/settings adapter and strict validation. JSON and YAML share the
  serializer-neutral DTO; XML has its own wrappers
  (`src/persistence/xml/document.rs` and `settings.rs`). Existing definitions,
  IDs, ordering, values, and old files must remain unchanged on load/save.
  XML validates legal XML characters; the codec must allow every accepted
  description to round-trip, not merely every XML text character.
- A new kind is not readable by old strict readers even if schema version
  remains 1. If policy requires an incompatible schema revision, define
  reading/migration for version 1 before bumping: the current
  `validate_schema_version` rejects anything other than the one constant.
  Do not claim backward or forward compatibility without fixtures/tests.
- `parse_xls` constructs a candidate independently of current definitions;
  `ProjectState::import` then reconciles names and only installs it after
  success. In `WorkBreakdownStructure::reconcile_definitions`, reject a
  matching Hyperlink definition by header name before replacing values,
  analogous to the Date rejection, even if every matching cell is empty.
  Preserve existing header matching semantics and error clearly. Test through
  the workspace import completion, including unchanged project, definitions,
  dirty state, and undo history on failure.

### Ownership and transaction boundaries

| State | Owner and initial state | Transitions and cancellation |
| --- | --- | --- |
| Committed definitions and package pairs | `ProjectState`/WBS; initial value requires a product decision | Domain-validated single-cell or package transaction; no mutation on error. |
| Package draft | Existing `stdwidget_value_editor::State`, populated from committed ordered values | Hyperlink child Save stages its pair into the matching draft field; parent Cancel discards it; parent Save validates and atomically commits all fields. |
| Hyperlink draft, touched errors, focus origin | One active child/modal state, initialized from the selected pair | Field changes/blur, Save or Cancel; invalid Save retains draft, focuses first invalid field. Save from Grid commits one pair; nested Save returns a typed pair to the parent only. Restore initiating focus when it still exists. |
| Clipboard/open requests | Active child or workspace for its initiating context, with editor/session, target IDs and request generation | Validate completion before changing draft or showing feedback; ignore completion after close, new request, replacement, or relevant target change. Cancellation invalidates identity even if platform work cannot be cancelled. |
| Selection, drag and modal guards | Existing workspace/table/chart state | Select target only after coordinating the active inline draft; prevent background events while child is open and cancel chart hold on direct child activation. |

`ProjectState::save_edit` delegates to `apply_edit`, and
`WorkBreakdownStructure::set_attributes` validates all package values before
mutation. `EditHistory` records grouped string-valued `CellEdit`s and undoes
against a cloned WBS with a changed-value guard. The encoded-pair option can
therefore record a whole hyperlink as one before/after cell and a parent Save
as one grouped undo step, provided encoding and validation are consistent.
Record only after successful commit, mark dirty only on change, and preserve
the parent draft, committed definitions, values, and history on failure.
`Workspace::undo` currently prioritizes an open editor's draft history.
There is a Redo menu label, but `EditHistory` implements undo only; do not
claim committed redo support or add it as an unapproved feature.

### Iced routing and effects

Repository baseline: `iced = 0.14`; `src/main.rs` uses
`iced::application(...).subscription(...)`. Actual existing trace:

1. A Grid cell's `selectable_input` emits
   `stdwidget_wbs_table::Event::EditAttribute` in
   `src/ui/components/stdwidget_wbs_table.rs`.
2. `WbsTableView::view().map(view::Event::Table)` then
   `ShellView::view().map(view::route_event)` produces
   `app::Message::Workspace(workspace::Message::Table(...))`
   (`src/view/mod.rs`).
3. `App::update` delegates to `Workspace::update` and maps the returned task
   with `Message::Workspace`; workspace explicitly calls
   `update_table_view`, whose `TableOutcome::EditAttribute` resolves stable
   IDs then calls `select_attribute` (`src/app/workspace/table/events.rs`).
   That method preserves a failed inline draft and returns its focus task.

Extend this pattern, not implicit bubbling: emit a typed hyperlink activation
with package/attribute IDs and the verified modifier state, coordinate
selection and a valid current draft in the workspace, then choose edit versus
open without accidentally doing both. Existing `mouse_area(...).on_press`
messages do not themselves carry modifiers; verify a reliable Iced 0.14
pointer/modifier strategy on each target, including event ordering.
Tree currently maps `OrgChartView` through `view::Event::Tree`; its whole-card
press selects, double-click edits the package, and hold can start a drag
(`src/view/org_chart.rs`, `src/app/workspace/chart.rs`). A separate
description hit target must coexist with those behaviors, including a blank
description, without duplicate card/edit/drag events. Continue using
`first_visible_definition` for card display; decode only the description.

For the new child, use local events and semantic Save/Cancel/Open outcomes.
Map its view and every returned `Task<ChildEvent>` through the actual enclosing
value-editor/workspace/app boundaries. `Workspace::update` currently permits
only `Message::ValueEditor` during a package modal; extend modal routing so
only the active child receives input, including effect completions. Preserve
typed local blur messages: `stdwidget_dialog::move_focus` collects the same
message type stored by `observe_blur`, then map the resulting Task; collecting
with a parent type loses blur events. Use the existing scoped focus/navigation
helpers where verified, extend them as necessary for initial focus, focus
containment, scroll-to-focus and restoration, and keep Enter as navigation,
not Save, in this child.

Iced 0.14's installed `iced_runtime::clipboard::read()` returns
`Task<Option<String>>`; it cannot by itself distinguish all read failures.
Map the result to an identified local completion and keep the URL unchanged on
empty, invalid, denied, or stale results. A browser-specific bridge may be
needed for actionable permission failures and user-gesture timing; verify it
before choosing one. Similarly, investigate a gesture-preserving browser
launch adapter with opener isolation and observable blocked-popup handling;
asynchronous task scheduling may lose user activation and
`window.open`/isolation return semantics require testing. Native launch must
use a non-shell API and report only observable launch failures. The editor's
Open action never commits or closes it; whether it opens the current draft or
the last saved URL requires a product decision. Failures are feedback, not
saves. Do not promise that external navigation succeeded.

### Risks and verification plan

- **High — data loss:** Incorrect codec, normalization, or format adapter can
  corrupt pairs or old attributes; test independent multiple links, both
  empty values, description-only, Unicode/control characters, punctuation,
  and long URLs through JSON/XML/YAML and old fixtures. Test strict malformed
  payloads and version handling.
- **High — transaction/undo:** Test Grid Save/Cancel, nested child Save/Cancel,
  parent Save/Cancel, parent failure after child Save, unchanged committed
  definitions, atomic grouped undo and intervening edits. Verify draft undo
  precedence without asserting redo.
- **High — import/conversion:** Test matching workbook headers with blank and
  nonblank columns, no project mutation and preserved undo; test saved
  conversion rejection with/without WBS, empty/nonempty values, and new
  unsaved definitions.
- **High — routing/effects:** Test unselected normal click and Ctrl-click,
  invalid inline draft preservation, no duplicate activation or lost
  selection, first-visible Tree behavior, nested modal guards, mapped focus
  and blur tasks, stale clipboard completions, empty and denied clipboard,
  Open without save/close, empty URL and launch failure.
- **High — supported platforms:** Manually exercise native and browser
  Ctrl-click, Ctrl+K, popup and clipboard denial, selected and unselected
  packages, focus restoration, keyboard-only action and long URL editing.
  Test at the product-approved minimum viewport. Verify browser gesture timing
  and launch-result limitations; do not claim screen-reader or accessibility
  compliance without assistive-technology testing.
- **Medium — scale:** Encoded values add allocation and size; exercise long
  URLs without an application-defined cap and inspect rendering and
  persistence behavior.

Once blockers are resolved, independently verify domain/codec and compatibility,
then transactions/import, then UI routing/effects and platform integration.
Suggested checks: `cargo fmt --all -- --check`, `cargo check`, targeted tests,
`cargo test --locked`, and `cargo check --target wasm32-unknown-unknown` when
available, followed by the manual matrix above. No code was implemented and
no tests, builds, platform experiments, or accessibility verification were
run for this assessment.

## 2026-12-29 — First-slice wire/domain contract review

**Status: candidate contract specified; parser design remains a technical
gate.** HTTPS-only and the 2 KB URL limit supersede prior URL-policy
assumptions. Standalone parser probes are recorded below; no production code
was changed, and launch/clipboard or accessibility behavior has not been
verified.

### Evidence inspected

- `Cargo.toml`: Iced is 0.14; Serde, `serde_json`, `serde_yaml`, and
  `quick-xml` are direct dependencies. There is no direct URL parser
  dependency.
- `src/model/attribute_definition.rs`: `AttributeDefinition.default_value`
  and `AttributeDefinitionType::normalize_value` use `String`; type
  normalization is the natural domain validation boundary.
- `src/model/work_package.rs` and `src/model/edit_history.rs`: work-package
  values and grouped undo edits are string-valued, supporting one encoded pair
  per existing attribute ID and one undoable cell change.
- `src/persistence/document.rs`: current schema is 1; the neutral DTO has a
  strict kind enum and string values; snapshot currently always writes the
  current version; version validation accepts only that one version.
- `src/persistence/validation.rs`: complete values are normalized against
  their restored definitions before a project candidate is installed.
- `src/persistence/attribute_definition/mod.rs`: kind mappings are explicit
  and exhaustive. `src/persistence/xml/settings.rs` maps XML kinds/settings
  separately and rejects settings inappropriate for each kind.
- `src/persistence/json.rs`, `xml.rs`, and `yaml.rs`: each adapter strictly
  decodes/encodes the neutral document and validates its version at the
  format boundary. XML additionally validates XML 1.0 characters in
  `src/persistence/xml/read.rs`.
- `src/app/project.rs`: `ProjectState::native_document` snapshots definitions
  and optional WBS; its snapshot input permits schema selection from
  definitions even when there are no packages.
- `src/persistence/README.md`: persistence depends on model, never the
  reverse; kind mappings and value preservation must remain explicit.

### Wire/domain contract

1. **Model value and canonical codec.** Add a typed domain pair
   `HyperlinkValue { description: String, url: String }`, plus kind-specific
   encode/decode and validation. Keep the existing per-attribute model,
   package drafts, and undo cell as `String`; the pair is encoded only at
   their boundary. No other attribute kind may decode or display this
   representation.

   The exact canonical wire string is:

   ```text
   empty pair: ""
   nonempty pair: H1:<D>:<U>:<P>
   D, U: canonical unsigned decimal UTF-8 byte lengths (0, or no leading zero)
   P: exactly 2 * (D + U) lowercase hexadecimal ASCII characters
      first 2*D hex characters = UTF-8 bytes of description
      remaining 2*U hex characters = UTF-8 bytes of URL
   ```

   `H1` versions the pair codec independently of the document schema. The
   empty pair has exactly one spelling: the empty string; `H1:0:0:` is
   rejected as noncanonical. Parse decimal lengths with checked arithmetic,
   require exact payload length before allocating/decoding, reject uppercase
   or non-hex digits, reject invalid UTF-8, and reject leading-zero lengths.
   Reject all malformed strings (including untagged nonempty hyperlink
   values); never fall back to displaying raw encoded data. Enforce the
   2,048-byte URL limit during domain validation; use checked `usize` lengths
   in the codec and reject overflow or impossible allocation rather than
   wrapping or truncating.

   This ASCII-only payload is deliberately safe as XML character data. It
   keeps Unicode and XML-normalized control characters in hex bytes rather
   than raw XML text, so JSON/XML/YAML all carry the same string without
   format-specific pair rules. Decode restores the exact UTF-8 strings; it
   must not trim, normalize Unicode, normalize line endings, or canonicalize
   the URL. URL validation parses the original string and discards the
   parser's canonical output.

   Codec vectors (exact encoded output):

   | Pair | Expected wire string |
   | --- | --- |
   | description `""`, URL `""` | `""` |
   | description `"Notes"`, URL `""` | `H1:5:0:4e6f746573` |
   | description `"é🧭"`, URL `""` | `H1:6:0:c3a9f09fa7ad` |
   | description `"A\n\t\u{0000}\r\u{0085}"`, URL `""` | `H1:7:0:410a09000dc285` |
   | description `"A"`, URL `"https://e.test/"` | `H1:1:15:4168747470733a2f2f652e746573742f` |
   | description `"x:"`, URL `"https://e.test/"` | `H1:2:15:783a68747470733a2f2f652e746573742f` |

   Also test malformed vectors `H1:00:0:`, `H1:0:0:`, `H1:1:0:4`,
   invalid hex, a payload with a length mismatch, invalid UTF-8, and valid
   and over-limit URL boundary cases.

2. **Validation.** Domain validation accepts an empty URL with any valid
   description (including empty), preserves description when URL is cleared,
   counts `description.chars()` (Unicode scalar values, not bytes or grapheme
   clusters), and rejects descriptions longer than 20 scalars. A nonempty URL
   requires a description for which `trim().is_empty()` is false; do not
   trim/replace the accepted description. A nonempty URL must be valid HTTPS,
   start with `https://`, contain a nonempty host, and be no more than 2,048
   UTF-8 bytes including its prefix. Reject other schemes, relative
   references, malformed URLs, filesystem paths, and over-limit values
   without truncating them. This is not a launch feasibility claim.

   **URL parser gate:** The initially proposed Rust `url` crate is not suitable
   as the sole validator without resolving the original-input issues in the
   parser evidence below. Its observed 4-GiB position bound no longer blocks
   URLs that meet the 2,048-byte product limit. The parsed result must not
   replace the original string. Review the parser and native/WASM tests
   before selecting or pinning a production dependency.

   Required valid vectors include `https://example.com/a?x=1&y=2#part`;
   reject `https://`, `http://example.com`, `mailto:team@example.com`,
   `urn:isbn:9780306406157`, `x://example.com/`, `relative`, `../file`,
   `/tmp/file`, `folder/file`, `C:\docs\file.txt`, `\\server\share\file.txt`,
   `C:/docs/file.txt`, and `C:folder`. Test 2,048- and 2,049-byte URLs,
   including multibyte UTF-8. The HTTPS restriction resolves the earlier
   one-letter-scheme/path ambiguity.

3. **Definition and value wire shape.** Schema-2 definitions use the existing
   shape with `kind: "hyperlink"` and an empty settings object (`settings:
   {}` in JSON/YAML; `<kind>hyperlink</kind><settings/>` in XML). There are no
   configurable hyperlink settings. `default_value` is exactly `""` (the
   canonical empty pair), and schema validation rejects a nonempty hyperlink
   default. Package values remain the existing `value` string field: empty
   for the empty pair, otherwise the codec above. Decode and domain-validate
   every package value during `validate_document`; malformed encoding or an
   invalid pair rejects the whole candidate. Do not partially load or repair
   malformed data. IDs, definition/package ordering, visibility, names, and
   all unrelated fields retain their existing behavior.

4. **Schema readers and version errors.** Implement explicit schema-1 and
   schema-2 acceptance. Schema 1 accepts exactly its existing strict kind set;
   a `hyperlink` kind in a schema-1 document is a schema/structure error even
   though the new application knows the kind. Schema 2 accepts the schema-1
   kinds plus the strict `hyperlink` shape; unknown kinds/fields and
   kind-inappropriate settings remain errors. Schema-2 reading need not
   require a hyperlink to be present. Validate schema-version/kind
   consistency after syntactic parsing but before candidate replacement;
   validate hyperlink defaults and package pairs before constructing a
   candidate.

   Preserve distinct errors for missing and malformed `schema_version`;
   reject `0` and all versions outside `{1, 2}` as unsupported, reporting
   that both 1 and 2 are supported. A recognized version with a kind
   forbidden by that version is invalid structure, not an unsupported
   version. Keep atomic open: any DTO, schema, ID, reference, or value error
   leaves the current project and undo history unchanged.

5. **Writer selection / schema migration.** `NativeDocument::snapshot`
   chooses version 2 when *any* definition is Hyperlink, irrespective of
   whether its default/value pair is empty, whether any package exists, or
   whether the WBS is absent. Otherwise choose version 1, preserving the
   current exact schema-1 shape and behavior. Thus a new empty definition with
   no WBS still requires schema 2. The writer must reject a schema-1 document
   containing the new kind. Application saves must use this content-based
   snapshot choice rather than a global `CURRENT_SCHEMA_VERSION` that would
   upgrade legacy projects. Keep the schema-1 readers and migrations
   lossless: all existing schema-1 fixtures continue to load with no semantic
   changes; save/reopen without Hyperlink remains schema 1. Updated readers
   read both versions; old strict readers reject schema 2, and no old-reader
   compatibility for schema-2 data is promised. A legacy document is not
   silently downgraded if it contains a Hyperlink definition.

6. **Format boundaries.** JSON, XML, and YAML share the same neutral DTO,
   codec string, schema rules, and pair validation. XML's separate
   `XmlAttributeKind`/`XmlSettings` mapping must accept `hyperlink` only with
   empty settings; encoded pair strings contain ASCII only, including when
   the underlying description contains XML-forbidden controls such as NUL or
   CR. JSON/YAML/XML adapters still perform strict syntax and field decoding,
   then the same schema check; the complete-document validator performs
   semantic definition/value checks. Preserve the existing serializer
   distinction between format/syntax failures, schema-shape/version errors,
   and domain value errors. No raw control-character workaround may be added
   to XML or to ordinary (non-Hyperlink) attributes.

### Standalone parser evidence — 2026-12-29

This experiment predates the HTTPS-only and 2 KB decision; results are
historical observations, not the current acceptance rules.

An isolated probe, not the application, compared `url` 2.5.8 and
`iri-string` 0.7.17 on Windows native and `wasm32-unknown-unknown`. A native
Cargo test passed; the same 21 input results and a URL over 64 KiB were
checked by executing the WASM module in Node. The two targets agreed for the
tested inputs. This is not a browser/Iced integration or launch test.

- Both candidates accepted ordinary HTTPS, `mailto:`, `urn:`, Unicode IRI
  and explicit `file:///` examples; both also accepted the two drive-like
  strings that the user rejected.
- `url` also accepted a backslash Windows path and inputs with leading/trailing
  spaces, a newline, malformed `%` escapes, and a raw space in the path. It
  preprocesses or normalizes some of these inputs. It cannot alone establish
  validity of the original string.
- The `url` 2.5.8 source reports `ParseError::Overflow` for URLs over 4 GiB
  and uses a `u32` position bound. This bound is above the new 2,048-byte
  product limit. No 4-GiB allocation was attempted.
- `iri-string` rejected those whitespace, backslash, malformed-percent and
  relative examples, but its generic IRI validation accepted `https://` with
  an empty host. Scheme-specific validity and the exact boundary between
  URLs and IRIs therefore need architecture review; this probe does not
  establish it as a complete validator.
- Both candidate parsers accepted `x://example.com/` in the probe; the new
  HTTPS-only rule rejects it.

The probe downloaded `iri-string` only into Cargo's shared cache; neither
candidate was added to the application's manifest or lockfile. The selected
production parser, HTTPS/length validation, and application-integrated
native/WASM tests remain unverified.

### Compatibility and test matrix for slice 1

| Area | Required cases / expected result |
| --- | --- |
| Codec | All exact vectors above; description-only; non-ASCII; control and CR/LF preservation; delimiters/punctuation; long URL; malformed tag, lengths, leading zeros, hex, UTF-8; no truncation/normalization. |
| Domain rules | Empty pair; description-only; 20/21 Unicode scalars; whitespace-only description with URL; URL-cleared description retained; valid HTTPS; non-HTTPS, malformed, relative and path inputs rejected; 2,048/2,049 UTF-8 byte boundaries without truncation. |
| JSON/XML/YAML | Same pair/definition payload round-trips for multiple Hyperlinks, empty values and no WBS; exact Unicode/control recovery; 2,048-byte URL; malformed or over-limit pair rejects before project replacement. XML fixtures specifically prove controls stay encoded ASCII. |
| Schema and migration | Schema-1 golden fixtures and unchanged legacy values; schema 1 + hyperlink rejected; schema 2 + old kinds accepted; schema 2 + hyperlink accepted; unknown kind/field/settings rejected; schema 2 with empty definition/no packages remains valid. Missing, malformed, 0, 3/future version report the specified categories. |
| Writer selection | Snapshot with any Hyperlink emits 2 (including empty definition, empty pairs, no WBS); without Hyperlink emits 1; attempts to serialize schema 1 + Hyperlink fail; old strict-reader fixture rejects schema 2. |
| Atomicity | For each format, malformed schema/value and invalid Hyperlink default leave the existing project, dirty state, and undo history unchanged through the current candidate/replace boundary. |
| Regression | Existing schema-1 serializer golden outputs, schema errors, legacy kind mapping/normalization, IDs/order/defaults, and non-Hyperlink value behavior unchanged. |

### Decision and handoff

The smallest compatible design is the kind-specific reversible string codec
above plus a typed domain pair; separate maps or two attribute IDs would widen
the existing work-package, draft, persistence, and undo contracts. The
schema-1/2 migration and format boundaries are specified; the present
single-version DTO and adapter gates must be updated deliberately rather than
changing only `CURRENT_SCHEMA_VERSION`.

The HTTPS-only and 2 KB decision resolves the one-letter-scheme/path
ambiguity, but parser choice and validation still require review in light of
the evidence above. Do not treat the standalone probe as validation of a
production parser.
Production implementation also remains subject to the platform feasibility
gate in `implementation-plan.md`.

## 2026-12-29 — Follow-up: URL parser and path-classifier review

**Historical review, superseded:** This review predates the HTTPS-only and
2 KB decision. Its unrestricted-scheme requirements, no-cap requirement,
and requested one-letter-scheme clarification no longer apply. Parser and
platform feasibility still require verification.

**Status: review complete; production parser selection is blocked on one
scope clarification and parser feasibility evidence.** This review is limited
to the URL/path validation contract. No production code, dependencies, or
other feature documents were changed.

### Assessment

The two approved Windows examples expose a genuine lexical ambiguity, not a
parser defect that can be solved by choosing a different generic parser.
`C:folder` is both Windows drive-relative path syntax and a syntactically
absolute URI with the one-letter scheme `c` and opaque part `folder`.
Likewise, rejecting every one-letter scheme would be a scheme restriction
contrary to the approved no-allowlist contract. A classifier can be
deterministic, but it cannot infer which meaning the author intended from this
spelling alone.

A useful proposed classifier, in precedence order, is:

1. The empty URL remains valid without invoking a parser.
2. Reject Windows UNC/device-style paths and any input containing a
   backslash, consistent with the required path vectors and the observed
   parsers' treatment of backslashes.
3. Recognize a drive-rooted path as a path, except that `letter://...` is
   treated as URI authority syntax; this keeps the observed valid
   `x://example.com/` case. A single slash after a drive prefix (for example,
   `C:/docs/file.txt`) is a drive-rooted path.
4. Treat `letter:` followed by a non-slash path component as a
   drive-relative path. This deterministically rejects `C:folder`, but also
   rejects indistinguishable one-letter opaque URIs such as `x:folder`.
   That collateral behavior is a product restriction, not something the
   current approval clearly authorizes. Alternatively allowing the latter
   spelling would mean the classifier cannot reject the former by syntax
   alone. The product owner must decide whether the general drive-relative
   precedence is intended, or specify a narrower exception; do not implement
   an ad hoc `C:`-only exception or silently call the broader rule
   unrestricted URL support.
5. Other path-shaped relative inputs must fail the absolute-URL/IRI check;
   keep explicit regression cases for Unix and Windows paths from the contract.

The drive-rooted exception also needs precise tests for `x:/path`,
`x://host/path`, `C://...`, and slash/backslash variants before coding. In
particular, URI authority syntax must not be rejected merely because the
scheme has one letter, while the exact approved `C:/...` remains rejected.
These rules are a classifier proposal, not evidence that all path spellings
have been resolved.

The parser evidence does not establish either candidate as a production
validator:

- `iri-string` 0.7.17's generic IRI validation is evidence for rejecting
  several malformed raw spellings in the probe, but its acceptance of
  `https://` with an empty host shows that generic IRI syntax is not by itself
  sufficient for URL-specific semantics. It may be a strict syntax layer;
  it is not a complete URL validator on this evidence.
- `url` 2.5.8 supplies URL parsing semantics and accepted the tested HTTP,
  `mailto:`, and `urn:` inputs, but it accepted/normalized inputs that the
  original-string contract must reject. The probe further reports its `u32`
  position bound and overflow beyond 4 GiB. Thus it is not suitable as the
  sole validator, and the observed bound is not compatible with promising no
  parser-imposed length cap.
- A possible design to investigate is strict validation of the original
  spelling first (whitespace/control, backslash, percent-escape, and IRI
  syntax), followed by URL-specific parsing/semantic checks, while retaining
  and storing only the original URL string. This could address normalization
  and the empty-host example, but the available probe does not establish that
  the combination works for every allowed scheme, avoids an arbitrary or
  parser-imposed length ceiling, or behaves identically in the application.
  Do not treat an IRI-plus-`url` composition as selected or proven.

“Any valid absolute URL” also needs a validator boundary: generic IRI syntax
does not define scheme-specific validity for every possible scheme, while a
scheme allowlist is explicitly out of scope. Parser selection must demonstrate
how it validates URL-specific forms (including hierarchical URLs with
authorities) without rejecting valid non-HTTP forms such as `mailto:` and
`urn:` or imposing an undocumented supported-scheme list. Preserve the exact
entered URL; parsed/canonical output is for validation only and must never
replace stored data. Keep the no-application-defined-length-limit requirement;
the 64-KiB probe is only a regression datapoint, not proof of that property.

### Decisions and remaining gates

- **Decision:** retain the approved empty-value, exact-input preservation,
  no-scheme-allowlist, and no-application-defined-length-limit requirements.
  Keep the two drive-path examples rejected. Do not select either standalone
  candidate as the production parser and do not add an HTTP(S)-only fallback.
- **Product blocker:** clarify whether the Windows drive-relative precedence
  applies to all `letter:relative` inputs (therefore also rejecting
  indistinguishable one-letter opaque URI spellings), or define a different
  precedence. This cannot be resolved by a parser choice without changing
  accepted inputs.
- **Technical gate:** evaluate a strict raw-input validator plus
  scheme-aware absolute-URL validation against required and adversarial
  vectors, and establish the parser's actual size behavior. No parser
  implementation or source inspection beyond the recorded standalone
  evidence is claimed here.
- **Platform gate:** native and WASM standalone probe agreement for 21 inputs
  and a URL over 64 KiB is not production integration, browser/Iced behavior,
  arbitrary-length proof, launch validation, or platform feasibility. Run
  application-integrated native and WASM tests after resolving the gates;
  do not infer browser behavior from Node execution.

**Outstanding work:** product-owner clarification of ambiguous
drive-relative/one-letter opaque URI precedence; then select and verify a
parser/classifier combination with exact-input, scheme, invalid-host,
malformed-input, long-input, native, and WASM coverage. No implementation
handoff on parser selection is justified until those blockers are addressed.

## 2026-12-29 — Current HTTPS and length decision

The user now permits only valid HTTPS URLs starting with `https://`, up to
2 KB. The working interpretation is 2,048 UTF-8 bytes of the URL including
its prefix. Empty URLs remain valid. This replaces the earlier unrestricted
scheme and unlimited-length policies, and eliminates the one-letter-scheme
product question. The observed `url` crate 4-GiB position limit is above the
new product limit, but its original-input normalization still needs attention.

Review the selected parser against HTTPS host validity, malformed original
inputs, exact-input preservation, and 2,048/2,049-byte boundaries on native
and WASM. Apply the same rule to drafts, clipboard, persistence and opening.
Do not treat HTTPS as proof that a destination is trustworthy or that
redirects remain secure. Parser selection and the platform launch/clipboard
feasibility gate remain open; no production implementation is claimed.

## 2026-12-29 — Bounded final HTTPS parser review

**Superseded in part:** The subsequent browser-targeted decision resolves
the host-boundary question and replaces the proposed whole-IRI precheck.

**Status: concrete candidate specified; the exact valid-host boundary remains
an acceptance-contract gate.** The 4-GiB position limit is not a blocker for
2,048-byte inputs. The earlier one-letter-scheme/path issue is superseded.
The existing wire/domain and schema recommendation above remains applicable;
this section supersedes its pending parser language, not its platform gates.

### Source evidence and decision

The local `iri-string` 0.7.17 `types/iri.rs` and
`types/generic/normal.rs` define `IriStr` as an absolute RFC 3987 IRI with an
optional fragment. Its `authority_components()` exposes the original host.
Its `parser/validate/authority.rs` validates IRI authority grammar, including
bracketed IPv6 and IPvFuture, but permits an empty host and treats a
syntactically valid registered name separately from DNS/WHATWG validity.
Its port grammar accepts digit strings without imposing a 16-bit range.

The local `url` 2.5.8 `src/lib.rs`, `parser.rs` and `host.rs` implement
WHATWG parsing, a syntax-violation callback, nonempty special-scheme hosts,
IDNA, IPv4/IPv6 parsing, and a 16-bit port. They also show that parsing can
ignore or normalize input. Importantly, the callback reports
`EmbeddedCredentials` even for a single ordinary userinfo separator; treating
**all** callbacks as errors would add an unapproved credentials prohibition.
Comparing a parsed serialization with the input would also wrongly reject
valid noncanonical spellings. Neither parser is currently a direct
dependency in `Cargo.toml` or present in `Cargo.lock`.

**Recommended implementation candidate, pending the host-boundary decision:**

1. Make one pure domain function used by entry, paste, load, Save and Open.
   Empty is valid as a stored URL; the Open and paste callers apply their
   separately approved empty-input feedback. For a nonempty string, reject
   `input.len() > 2_048` before parsing; Rust `str::len()` counts UTF-8 bytes.
   Require the original bytes to begin with the literal `https://`.
2. Validate the entire original string with `IriStr::new(input)`, **not**
   `IriAbsoluteStr` (which excludes fragments). Require
   `authority_components()` and a nonempty original host. This catches
   malformed percent escapes, raw whitespace/control characters, backslashes,
   missing authority, and malformed IRI syntax without silently repairing
   the original. Do not trim or reconstruct the string.
3. If the agreed host contract is the WHATWG browser host contract, also
   parse the original using `url::Url::parse`, with no base, require
   `scheme() == "https"` and `host_str()` nonempty, and use the parsed value
   **only** to decide validity. This supplies HTTPS host, IDNA, IP and port
   semantics beyond generic IRI grammar. Never save `as_str()`, normalized host,
   or a reconstructed URL: retain the exact original bytes. Do not reject
   merely for userinfo, explicit default ports, dot segments, Unicode hosts,
   queries or fragments. The strict IRI check, not an all-violations callback
   policy, is the raw-syntax gate.
4. Domain pair validation separately counts description Unicode scalars,
   requires non-whitespace description only for a nonempty URL, and never
   alters either string. Open validates the URL independently of description.
   The existing kind-specific codec, `AttributeDefinitionType::normalize_value`
   boundary and `src/persistence/validation.rs` candidate validation keep
   the pair atomic and reject invalid loaded data before replacement.

This is a specific native/WASM-compatible *design candidate*, not a claim
that these dependencies were built into this application or that every
accepted input is launchable. The prior isolated native/WASM probe exercised
both crate versions, but not this composition or the new byte boundaries.
No dependency was installed or added for this review.

**Remaining contract gate — host/URL standard:** The two checks above accept
the intersection of RFC IRI syntax and WHATWG HTTPS host semantics. That
intersection is not automatically equivalent to every possible meaning of
“valid HTTPS URL.” For example, `[v1.a]` is accepted by the IRI source as an
IPvFuture host spelling, while `url`'s bracketed-host code attempts IPv6
parsing and rejects it; registered names ending in a numeric label can also
be treated differently by its WHATWG IPv4 classifier. Generic IRI syntax
alone is insufficient in the other direction, for example for an empty host
or an out-of-range port. Thus neither silently choosing the intersection nor
claiming generic IRI syntax proves a valid HTTPS host satisfies the request
without an additional restriction. Resolve whether the intended “valid host”
is the WHATWG browser-host/port interpretation or includes RFC-valid
registered names and IPvFuture before freezing the production acceptance
set. If the latter are required, specify and verify their host/port semantics
and platform behavior rather than inserting an ad hoc exception. This is a
parser-contract decision, not a finding that an IPvFuture destination is
actually reachable.

**Scheme case:** Standards treat scheme names case-insensitively, but the
approved text explicitly says *starting with* `https://`. The candidate
therefore applies that literal, case-sensitive prefix and preserves it.
`HTTPS://example.com/` is syntactically HTTPS but fails that literal prefix;
do not describe that rejection as a universal URL rule. If the user intends
the prefix as scheme notation rather than an exact spelling, obtain
clarification and use an ASCII-case-insensitive check without rewriting the
input. This distinction does not justify changing the approved wording.

### First-slice verification and remaining gates

- On native and `wasm32-unknown-unknown`, execute the same domain tests with
  actual byte-length assertions. With `p = "https://e.test/"` (15 bytes),
  test `p + "a".repeat(2033)` as exactly 2,048 bytes and
  `p + "a".repeat(2034)` as 2,049. Also test `p + "é".repeat(1016) + "a"`
  as 2,048 and `p + "é".repeat(1017)` as 2,049. Accept the first of each
  pair and reject the second, retaining the exact original and never
  truncating. Measure via `.len()` in the tests rather than assuming counts.
- Test ordinary host, IDN, IPv4, bracketed IPv6, credentials, explicit 443,
  path/query/fragment and noncanonical but valid spelling with exact-string
  recovery. Test empty host, malformed IP/port, invalid IDNA, invalid `%`,
  raw space/control/backslash, malformed authority, relative paths and
  non-HTTPS. Include `https:///example.com` to ensure a parser cannot repair
  its missing authority. Include `[v1.a]` and a numeric-ending registered
  name as **decision vectors**, not predetermined acceptance expectations.
  Test `https://` and mixed-case scheme as distinct cases.
- Once the host boundary is decided, exercise the same cases through typed
  input, paste, domain pair, codec, JSON/XML/YAML load and Open validation;
  assert rejection leaves the draft or project unchanged as applicable.
  Execute WASM tests, not merely a target compile. Keep prior schema,
  malformed-codec, atomic replacement and undo tests.
- **Still separate and unverified:** supported-target Ctrl-click and Ctrl+K,
  clipboard permission and stale results, browser gesture/new-window and
  popup/error observability, native non-shell launch, viewport and
  assistive-technology behavior. Follow the isolated platform experiment in
  `implementation-plan.md`; do not claim launch or clipboard feasibility,
  destination safety, accessibility compliance, or full feature readiness.

**Outstanding:** settle the host/URL-standard boundary, then verify the
chosen validator and boundary corpus on both targets before declaring the
first-slice contract complete. No application code, dependency changes,
builds, tests, network access, or platform experiments were performed in this
review.

## 2026-12-29 — Browser-targeted HTTPS decision

**Status: host boundary resolved as a technical decision; implementation
verification and platform gates remain.** The user's reiterated literal
`https://` requirement does not replace the approved valid-URL and nonempty
host requirements. Use WHATWG HTTPS host and port semantics, consistent with
the browser destination, plus strict checks on the original input. No
further abstract host-standard product question is required.

The local `url` 2.5.8 source implements WHATWG host, IDNA, IPv4/IPv6 and
port parsing. Consequently an RFC-grammar IPvFuture spelling such as
`https://[v1.a]/` is not accepted as a WHATWG HTTPS host; the numeric-ending
registered name `https://example.123/` likewise reaches WHATWG's IPv4
classifier and fails rather than being treated as an ordinary registered
name. These are explicit consequences of the browser-host decision, not a
claim that the generic RFC grammar forbids them. No DNS resolution or
destination-reachability check is part of URL validation.

### Implementable validator

Use one pure domain URL validator with this order and the **original** `&str`:

1. Accept an empty stored URL; paste and Open independently report an empty
   input as required. For nonempty input, reject more than 2,048 UTF-8 bytes
   using `str::len()` and require the exact, case-sensitive prefix
   `https://`. Thus `HTTPS://example.com/` is rejected by the user's literal
   prefix even though schemes are normally case-insensitive.
2. Before parser normalization, reject ASCII controls and raw ASCII space,
   backslashes, and any `%` not followed immediately by two ASCII hex
   digits. Extract the original authority between the prefix and the first
   `/`, `?`, `#`, or end of input; require it to be nonempty so
   `https:///example.com` cannot be repaired into a different URL. Do not
   trim, percent-decode, lowercase or rewrite the input.
3. Parse with `url::Url::options().syntax_violation_callback(...)` and no
   base. Reject parse failure, a scheme other than `https`, an empty or
   missing parsed host, and raw-input syntax violations. For the inspected
   2.5.8 API, use an explicit callback match: permit
   `SyntaxViolation::EmbeddedCredentials` alone, and reject
   `C0SpaceIgnored`, `TabOrNewlineIgnored`, `Backslash`,
   `ExpectedDoubleSlash`, `NonUrlCodePoint`, `PercentDecode`,
   `NullInFragment`, `UnencodedAtSign`, and the file-specific violations.
   The enum is non-exhaustive: treat a future unknown violation
   conservatively and review dependency updates rather than silently changing
   acceptance. The callback and the explicit original-input checks are
   complementary; test their coverage rather than assuming callback
   completeness. A single ordinary userinfo separator is not by itself a
   reason to reject.
4. On success retain and return the **original** URL bytes, never
   `Url::as_str()` or a reconstructed URL. Use that same validation for
   typed, pasted, saved, loaded and opened URLs. Pair validation separately
   enforces the description's 20-scalar and non-whitespace rules; Open
   validates the visible URL independently of description.

The earlier whole-string `IriStr` precheck is **not** recommended. It would
also impose RFC IRI character rules on path/query/fragment beyond WHATWG
validation. For example, the inspected `url` source treats U+E000 as a URL
code point, while RFC IRI syntax does not permit that private-use character
in a path. Rejecting that browser-valid spelling solely through the IRI
precheck would add an unapproved restriction. Conversely, WHATWG parsing
alone can repair malformed inputs; the original-input checks above prevent
the identified repairs. Browsers may still interpret valid noncanonical
URLs using normal URL processing, such as IDNA or dot-segment handling:
preserving stored and handed-off bytes does not promise that the browser
will preserve their spelling during navigation.

This recommends `url` 2.5.8, not a dependency change made by this review.
The source and earlier isolated native/WASM probe support the design, but
the composed validator and application integration have not been executed.
If implementation tests reveal a callback gap or a browser-valid original
rejected by these rules, fix the classifier rather than silently narrowing
the accepted set; report any actual conflict with the approved malformed-URL
rule.

### Required verification and outstanding gates

- Execute identical native and WASM validator tests, including the measured
  2,048/2,049-byte ASCII and multibyte vectors in the preceding section;
  assert acceptance/rejection and unchanged exact strings. Include a valid
  raw U+E000 path, Unicode/IDNA host, IPv4, IPv6, credentials, explicit 443,
  query/fragment and dot segments. Test raw `https://`,
  `https:///example.com`, invalid host/IDNA/port, malformed percent escapes,
  ASCII space/control/backslash, non-HTTPS and uppercase prefix. Test
  `https://[v1.a]/` and `https://example.123/` as rejected under the chosen
  browser-host semantics. Check that empty paste and Open produce feedback
  while an empty stored value remains valid.
- Test the shared rule through entry, paste, codec and JSON/XML/YAML loading,
  Save and Open; invalid input must not truncate, replace a valid draft, or
  mutate the committed project. Preserve the existing schema, transaction,
  undo and exact-round-trip test requirements.
- Native/browser Ctrl-click, Ctrl+K and clipboard permissions, gesture and
  popup behavior, observable launch failure, viewport behavior and assistive
  technology remain separate, unverified gates. Follow the platform
  experiment in `implementation-plan.md`; a parser decision does not
  establish launch, clipboard, accessibility, or destination safety.

**Outstanding:** implementation and executed native/WASM tests, followed by
the separate platform and accessibility feasibility work. No production
code, dependency, build, test, network access, or platform experiment was
performed in this follow-up.

## 2026-12-29 — Isolated HTTPS validator probe

An isolated prototype of the browser-targeted validator used `url` 2.5.8
with the original-input checks above. It allowed the observed
`EmbeddedCredentials` syntax callback and rejected all other callback
violations. Native Windows tests passed and the same 32-case corpus passed
when the compiled WebAssembly module was executed in Node.

The corpus included empty values, exact lowercase prefix, valid HTTPS with
Unicode/IDNA, IPv4/IPv6, credentials, explicit 443, query, fragment, dot
segments and U+E000 in a path; invalid hosts and ports, missing authority,
malformed percent escapes, space/control/backslash, non-HTTPS and uppercase
prefix; and the browser-host decision vectors. It asserted exact original
string preservation and measured both ASCII and multibyte 2,048-byte
acceptance and 2,049-byte rejection.

This was a prototype, not the application domain function or a browser/Iced
test. It does not prove complete URL coverage, persistence, browser launching,
clipboard behavior, or accessibility. Neither the application manifest nor
its lockfile changed. The domain, format, native/WASM integration and platform
tests above remain required before feature completion.

## 2026-12-29 — Grid pointer routing follow-up

**Status:** Bounded design only; modifier delivery and external opening remain
unverified platform gates. No application code or tests were changed or run.
This follows the existing full-feature route in `implementation-plan.md`; it
does not authorize new Spec Kit initialization.

### Minimal design

- In `src/ui/components/stdwidget_wbs_table.rs`, replace only the hyperlink
  cell's left-press `SelectRow` path with one typed pointer intent carrying
  `WorkPackageId`, `AttributeId`, and a trusted pointer-time Ctrl classification.
  Keep the entire cell, including a blank description, as the hit target;
  preserve its ID, right-click menu, and focusable Space `EditAttribute` path.
  Publish and capture one left-press intent, rather than allowing both the
  existing `mouse_area` selection and a second activation to fire.
- A candidate Iced 0.14 implementation is a small table-local advanced widget
  that observes `keyboard::Event::ModifiersChanged`, stores the latest state in
  widget-tree state, and snapshots it on a hit-tested left press. Delegate
  layout, drawing, focus, other events, and overlays appropriately. This is
  viable only after testing event ordering and delivery, including captured
  keys, widget recreation and focus loss; reset or mark modifier state unknown
  on focus loss. Unknown must not be interpreted as a confirmed normal click.
  Do not assume the app subscription supplies the needed state: `forward_event`
  forwards ignored events and only selected captured events.
- Browser qualification is essential: `src/startup.rs::browser::handle_keydown`
  captures canvas keydown and stops propagation of reserved Ctrl/Alt/Meta
  shortcuts when the attribute editor is closed. Thus the widget approach
  may miss Ctrl transitions in the browser. Measure the actual adapter, Winit
  and Iced sequence first. If necessary investigate a pointer-time browser
  `ctrlKey` bridge in `src/startup.rs`, correlating each DOM pointer event to
  exactly one Iced press and clearing state on cancellation/focus loss; neither
  that correlation nor its timing is established. Do not silently classify a
  missing/stale browser modifier as an ordinary click.
- Route the typed intent through `WbsTable::update` and a matching `Outcome`,
  then `src/view/mod.rs`'s `.map(Event::Table)` and `.map(route_event)` to
  `app::Message::Workspace(workspace::Message::Table(...))`; `App::update`
  delegates to `Workspace::update` and `update_table_view` in
  `src/app/workspace/table/events.rs`. Existing modal, import and drag guards
  continue to apply.
- At the workspace, resolve both IDs and verify the current definition is
  Hyperlink. Refactor the existing selection/inline-commit coordination to
  return explicit success or blocked-with-focus-task: `select_table_row`
  currently returns only a `Task`, and checking selected row alone cannot
  detect a failed draft on the same row. On failure retain and focus the
  invalid draft; do not activate. On success select the row and dispatch
  exactly one branch: normal invokes `select_attribute`/`edit_attribute`;
  Ctrl requests the committed pair's open without opening the editor.
  Opening is not implemented by this slice. Resolve and decode again at the
  point of use; an empty URL reports “No URL is set” without changing data.
- The existing direct editor owns its draft and stale-value guard; keep its
  Save/Cancel and undo behavior. Initial focus is
  `focus_first().map(value_editor::Event::Hyperlink)
  .map(workspace::Message::ValueEditor)`, then
  `.map(app::Message::Workspace)` at the app boundary. Cancellation restores
  the existing hyperlink-control ID. Do not discard a blocked-draft focus
  task or open-editor focus task; avoid relying on `Task::chain` to establish
  synchronous selection success.

### Affected files and tests

Core implementation: `src/ui/components/stdwidget_wbs_table.rs`,
`src/app/workspace/table/events.rs`, and, only if selection coordination needs
extraction, `src/app/workspace/value_editor.rs`. `src/view/mod.rs` already
maps Table events; update its Grid hint when pointer editing actually works.
`src/startup.rs` is conditional on the browser probe; `web/bootstrap.js`
only if a verified browser bridge needs host code. Launch adapter files cannot
be specified responsibly before its separate platform experiment.

- Add widget-event tests alongside
  `focused_hyperlink_control_emits_its_cell_identity_on_space`: normal/Ctrl
  press snapshots and ordering, blank hit target, right press, Space, no
  duplicate intent, modifier release/focus loss and widget reconstruction.
- In `src/app/tests.rs`, exercise real mapped table intents for selected and
  unselected rows, normal versus Ctrl, invalid inline drafts on the same and
  different rows, stale IDs, modal/drag guards, focus tasks, and Save/Cancel/
  undo regression. An injected open-intent test must not claim OS launch.
- Run `cargo fmt --check`, `cargo check`, targeted tests and the practical
  full suite; check WASM where the target is installed. Manual native Windows
  and supported Chrome/Edge/Firefox tests must establish actual pointer
  modifiers, delivery, focus, duplicate prevention and blank-cell editing.

**High — open gate:** browser transient user activation may expire before an
Iced update or `Task`; popup blocking, opener isolation and observable failure
need separate evidence. Native non-shell HTTPS handoff and error reporting are
also unverified. Do not claim Ctrl-click opens anything or ship a fake success.
If the approved behavior cannot be delivered, stop for a product decision.
Ctrl+K, Tree Ctrl-click, clipboard permissions and accessibility remain
separate gates.

## 2026-12-29 — Root modifier tracking source inspection

**Status:** Conditional design; not proven reliable on the supported targets.
No application code was changed, and no tests or platform experiments ran.

- Locked `winit` 0.30.13 web `window_target.rs::on_mouse_press` compares the
  DOM pointer modifiers with its cached state even when unfocused. On change
  it queues `ModifiersChanged`, then `CursorMoved`, then `MouseInput`; it
  emits no modifier event when the cache already matches. Blur clears a
  nonempty cache before `Focused(false)`. The browser's capture-phase keydown
  adapter can still suppress keyboard transitions, but a later mouse press
  can resynchronize the Winit cache.
- In the locked Windows `event_loop.rs`, the early
  `mods_changed_callback` does handle only key messages, but the separate
  `WM_LBUTTONDOWN` branch also calls `update_modifiers` **before** emitting
  `MouseInput`. `gain_active_focus` updates modifiers before `Focused(true)`;
  loss emits empty modifiers before `Focused(false)`. The update uses
  `GetKeyState` and emits only on cache change. Whether it reports Ctrl held
  before focus acquisition correctly in this app is an empirical gate.
- `iced_winit` 0.14.1 converts `ModifiersChanged` to the corresponding Iced
  keyboard event, converts `MouseInput` without modifiers, and queues events
  in order before `UserInterface::update`. A root wrapper outside
  `ShellView::view`'s `responsive` can keep its own same-tag tree state across
  ordinary rebuilds; `Tree::diff` replaces state if its tag changes. The
  responsive widget diffs its own child at layout, so a cell-local tracker
  does not have the root's continuity.
- Candidate: root tracker records modifier transitions before forwarding each
  event; a child emits a raw hyperlink pointer intent, and the root wraps its
  per-event child `Shell` and uses `Shell::merge` to attach that event's
  snapshot to only that intent. Preserve all shell status/effects and
  keyboard events. This avoids asynchronously reading a workspace field or
  depending on `forward_event` subscription delivery.
- **Blockers:** (1) A root created/recreated after a transition can miss it
  because Winit only reports changes; initial state and window recreation need
  a justified synchronization strategy, not an assumed empty state.
  (2) Iced `UserInterface::update` delivers each batch to overlays first and
  skips the base root for events captured by the overlay; a root wrapper
  therefore does not automatically observe every transition or focus event.
  Sharing one tracker with an overlay wrapper is not automatically safe:
  the overlay's entire batch is processed before base events. Prove capture
  cannot hide relevant events, or design ordered per-event synchronization.
  (3) On blur/focus changes preserve Winit's exact ordering: setting unknown on
  `Focused(true)` would discard a Windows transition immediately before it;
  clearing to unknown on loss may leave normal presses unknown indefinitely
  if the cached state remains empty. Only use a reset rule established by
  observing the matching event stream, with explicit remount recovery.
  (4) Pointer-time Windows `GetKeyState` semantics and cross-focus delivery,
  plus web event timing and browser adapter interference, need live evidence.
  Unknown modifier state must not silently become normal or Ctrl activation.

Smallest proof: temporary, non-launching instrumentation at Winit/Iced event
delivery and the proposed wrapper/activation boundary, recording ordered
modifiers, focus, raw pointer and chosen intent with sequence IDs, never URLs.
Use real Ctrl and mouse input on Windows and current Edge, Chrome and Firefox:
Ctrl before entering focus, press/release while focused and unfocused, blank
and selected/unselected cells, blur/refocus, open/close overlays, resize and
Grid/Tree transitions while Ctrl remains held; include deliberately forced
root remount while the cache is unchanged. Check every pointer against the
actual Ctrl state and exactly one intent. Add deterministic widget tests for
batch ordering, captured overlays, remount, focus transitions and `Shell`
effect propagation. Fail or retain the gate for any missed/stale state;
this probe does not establish browser opening or transient user activation.

## 2026-12-29 — Platform open-button launch design

**Status:** Source inspection and bounded recommendation only. The user
approved replacing Ctrl-click in Grid and Tree with a separate visible open
icon; widget and workspace routing are outside this review. Browser and
Windows launching have not been tested or implemented.

Use the committed hyperlink URL for a Grid/Tree icon, and the current visible
URL draft for the editor Open button, without saving or closing the editor.
Immediately before any launch, reject empty values with “No URL is set” and
apply `src/model/attribute_definition/hyperlink.rs::validate_url` to the URL
independently of its description: exact `https://`, valid nonempty host, and
at most 2,048 UTF-8 bytes under the existing validator. Do not log the URL;
credentials and other private data may be present. HTTPS validation does not
establish destination trust or constrain redirects.

### Browser candidate

`src/startup.rs` already provides synchronous WASM-to-JS bindings and
`web/bootstrap.js` hosts file/download adapters, but neither establishes
opening support. Winit 0.30.13 web `runner.rs::send_events` can process input
immediately or queue it; Iced processes window-event batches at
`AboutToWait`. Therefore an Iced update can sometimes still be in the browser
gesture turn, but this is not guaranteed. First try a synchronous launch
binding called during the actual Iced Open action, with no Task, timer,
subscription, or promise boundary. Instrument
`navigator.userActivation.isActive` immediately before launch where available;
measure the real trusted mouse and keyboard paths on supported browsers.

For the experiment, evaluate `window.open("about:blank", "_blank")` without
the `noopener` feature; treat a null handle or exception as a generic
unavailable/failed request, not proof of a specific blocker. For a non-null
handle, clear and verify its `opener` before navigating the blank context with
`location.replace(validatedUrl)`; on an exception, close the blank context if
possible and report failure. Verify opener isolation at the controlled target
after navigation, including COOP/CSP/sandbox and blocked-popup cases before
adopting this candidate. `window.open(url, "_blank", "noopener")` may itself
return null on a successful isolated open, so null alone cannot identify
blocking for that variant. A non-null handle and accepted navigation request
mean only handoff, not destination load; the browser may choose a tab rather
than a separate window. Never fall back to navigating the app window.

If actual Iced input arrives without the necessary activation, stop. A
gesture-synchronous browser bridge or DOM control would require a separately
verified approach to authoritative URL/draft freshness, hit testing, modal
guards and exactly-once activation; do not pre-open on unrelated canvas
events or assume asynchronous completion preserves activation. If isolation,
new-window behavior or required observable error feedback cannot be delivered,
return evidence for a product decision rather than reporting false success.

### Windows candidate

Use the Windows URL association API `ShellExecuteW` with the validated URL as
the single UTF-16 `lpFile`, `open` verb and no command parameters or command
interpreter; it is an OS Shell API, not a `cmd.exe`/PowerShell invocation.
The existing `windows-sys` dependency needs the appropriate Shell and
WindowsAndMessaging features. Values greater than 32 are accepted handoffs;
values at or below 32 are observable failures, not proof a page loaded. Verify
thread/COM requirements, host UI behavior, Unicode/long URL behavior and
responsiveness; if blocking, use the existing `spawn_blocking` and typed
completion pattern, with a request/session guard so a late result cannot
replace a newer action's or closed editor's feedback. No native launch occurs
for an invalid URL. Confirm whether the prior “non-shell” wording intended to
exclude the Windows Shell API itself; if so, this candidate needs approval.

### Smallest tests and files

- Candidate platform boundary: `src/startup.rs` and `web/bootstrap.js` with
  corresponding `web/bootstrap.test.js`; Windows API features in `Cargo.toml`
  and a narrowly scoped native adapter. Workspace/visual integration is
  intentionally not specified here.
- Pure mocked adapter tests: empty, malformed/non-HTTPS, exact 2,048/2,049
  byte limits, valid draft regardless of description, different draft and
  committed URLs, null/throw, opener isolation and cleanup, exactly one call,
  failure feedback and no save/close/data changes. Mock native accepted and
  failed return values and stale completions.
- With a benign consented controlled HTTPS destination, test trusted pointer
  and keyboard activation through the actual Iced app in current Edge,
  Chrome and Firefox, popups allowed/blocked, isolation, URL received, and
  activation state. On Windows test default-browser handoff and a controlled
  observable failure. Record versions and distinguish handoff from page load.
  Unit mocks cannot establish browser activation or native integration.

## 2026-12-29 — Windows association and web scheduling clarification

**Status:** Source inspection only; no launch or browser test was run.

**Decision:** Windows `ShellExecuteW` is an acceptable OS association API for
the plan's non-shell-launch intent: pass a separately validated HTTPS URL as
`lpFile`, `open` as the verb, and null parameters; never build a command line
or invoke `cmd.exe`/PowerShell. The plan also explicitly forbids “shell
interpolation”; interpreting the ambiguous “non-shell API” as excluding
`shell32.dll` itself would add a technical restriction not required by the
approved behavior. This clarification does not need a product decision unless
an actual policy explicitly prohibits the Windows Shell API. The registered
handler and redirects remain outside the application's control. Test return
codes, COM/thread requirements and observable failure; successful handoff is
not proof the URL loaded.

**Actual web scheduling, locked dependencies:** `winit` 0.30.13's web
`web_sys/pointer.rs` and `canvas.rs` invoke registered handlers from DOM
`pointerdown`/`pointerup` and `keydown`. `window_target.rs` sends the
corresponding events to `runner.rs::send_events`. When the runner can process
immediately, `send_events` calls `run_until_cleared` inline, which emits
`AboutToWait` before returning. `iced_winit` 0.14.1 `Runner::process_event`
sends each event to its channel and directly polls its instance future; the
`AboutToWait` branch calls `UserInterface::update` and then synchronously
calls `program.update` for emitted messages. Thus the usual ready/immediate
route can reach application update on the original DOM callback stack.

This is not unconditional: Winit buffers events when its runner is pending,
busy or in `Poll`; Iced's instance can also be waiting on an earlier future.
The transient-activation state after such delay depends on browser rules and
elapsed time; deferred does not itself prove activation is lost. Existing
Iced buttons publish pointer activation on release, while this app's
`FocusableAction` publishes Space on key press. Browser keydown interception
in `src/startup.rs` remains relevant to actual delivery.

**Recommendation:** Implement the browser adapter as a synchronous direct
call from the accepted Open update, with no Task/timer/promise hop; validate
the actual current URL immediately before the call. Measure trusted
pointer-release and Space activation at the adapter and verify allowed/blocked
popup and opener isolation in current Edge, Chrome and Firefox. If activation
or required observable feedback fails, keep launch unsupported and escalate
the measured failure rather than assume this stack is guaranteed. Native
handoff and browser results remain unverified.

## 2026-12-29 — Bounded routing and focus review

**Status:** One actionable current-code finding; diff membership could not be
verified with the review tools. Tests were not run. Review limited to the
requested routing/focus files, with no application changes.

- **Medium — nested Tree focus:** In
  `src/ui/components/stdwidget_dialog.rs:514`, the enclosing card assigns
  pointer focus from its bounds before the captured-event check at line 521.
  A nested hyperlink control (`src/view/org_chart.rs:247`, within the card at
  line 376) can therefore focus itself while leaving the card focused too.
  Reproduce by clicking the Tree hyperlink edit/open control; inspect both
  focus states and indicators. Make parent pointer focus assignment exclude
  focused descendants; retain ordinary card click and keyboard activation.
  Regression test should prove one focused owner after nested activation and
  after editor cancellation/focus restoration.

**Outstanding:** Confirm the finding's membership in the current diff and
verify the fix with widget-level focus operations. Invalid-draft/selection
behavior has no verified finding from this review; this is not clearance of
that path. Independent native/browser tests remain the caller's responsibility.

## 2026-12-29 — Descendant-focus fix review

**Status:** No substantive issue found in the inspected fix. Tests not run.
`FocusableAction::update` now dispatches to exposed content first, queries
descendant focus through the existing operation helper, and excludes focused
descendants when assigning parent pointer focus. The Tree test queries the
card, edit and open IDs after an edit-target click, covering the reported
double-focus regression. Additional useful coverage is an open-icon click
and a subsequent ordinary card click, verifying focus transfers back to the
card. Review was bounded to this fix, not broader routing clearance.

## 2026-12-29 — Resumed Grid/Tree context-menu architecture

**Status:** Bounded design handoff only. Source and installed Iced APIs
inspected; no implementation, agents, compilation, tests, or platform
verification. Outstanding: implementation, focused routing/state tests,
native/browser interaction verification, and the decisions/gates below.

### Assumptions and decision

Approved `scope.md` AC-5 is authoritative over superseded proposals in
`ux.md`: separate Grid and Tree menus, Open link followed by a
keyboard-navigable attribute-name choice, including hidden and empty
Hyperlink definitions, Context Menu/Shift+F10, committed values outside
editors, and no save/close from Open. Keep the Tree first-visible-attribute
display rule. No domain, persistence, undo, clipboard, or editor changes are
part of this slice.

Smallest recommendation: retain both menu owners, both event types and both
presenters. Append Open link after each menu's existing actions. Activating
it replaces that menu's panel contents with the attribute-name choices;
this is a second phase of the same menu, not another modal, a cascading
submenu, or a merged Grid/Tree component. Escape, Tab/Shift+Tab and outside
press dismiss the whole menu, preserving existing dismissal semantics.
Up/Down wrap; Enter/Space activate the highlighted item. Entering the
choice phase never launches, even for one attribute. Preserve Grid's
disabled root sibling actions and original action order; retain Tree Add
child. Use existing shared control/panel styles and visible active styling.

This same-panel realization and declaration-order choice ordering are
implementation recommendations, not separately recorded UX approval.
If a back-to-actions interaction or a different choice order is required,
obtain UX agreement rather than inventing additional keys or controls.

### Actual APIs and concrete existing trace

`Cargo.toml` selects Iced 0.14 with advanced widgets and native/WASM
features. `src/main.rs` uses `iced::application`, `App::update`, and
`App::subscription`; do not introduce Command/Application-trait code.

Existing Grid flow:

```text
row/cell mouse_area.on_right_press
-> stdwidget_wbs_table::Event::OpenRowMenu(package_id)
-> view::Event::Table
-> view::route_event
-> app::Message::Workspace(workspace::Message::Table(event))
-> App::update
-> Workspace::update
-> WorkspaceState::update_table_view
-> table.update
-> Outcome::OpenRowMenu
-> package_code -> open_row_menu
```

`open_row_menu_at` currently changes the hierarchy-code selection directly.
Do not extend that behavior without the existing inline-selection guard.
Tree already stores a stable ID in `ChartMenuState`; its Previous/Next
events currently do nothing in `ChartState::update`.

`open_committed_hyperlink` in `workspace/value_editor.rs` currently calls
`select_table_row` and refuses to launch while any draft remains. Therefore
it cannot simply be reused unchanged for a same-row menu action that must
read committed data while preserving an inline draft.

### Component tree and state ownership

```text
App
WorkspaceState: project, errors, selection coordination, launch and guards
  table::State: Grid selection/drag/resize and Grid menu session
    WbsContextMenu: read-only Grid menu presentation
  ChartState: hover/hold and ChartMenuState
    ChartContextMenu: read-only Tree menu presentation
```

Proposed local types (design notation, not application edits):

```rust
enum GridMenuItem { Insert(RowMenuAction), OpenLink }
enum TreeMenuItem { AddChild, OpenLink }
enum GridMenuPhase {
  Actions { active: GridMenuItem },
  Links { active: Option<AttributeId> },
}
enum TreeMenuPhase {
  Actions { active: TreeMenuItem },
  Links { active: Option<AttributeId> },
}
struct LinkChoice { attribute_id: AttributeId, name: String }
```

Each existing owner holds an optional open-menu record: monotonic `u64`
session, `WorkPackageId` target, position, its own phase, `Vec<LinkChoice>`
and scroll viewport observation. Grid additionally stores the root-action
availability snapshot. Keep the existing hierarchy-code selection for the
rest of the app; it is not the menu's target identity.

| State | Owner | Initial/mutations | Reset/cancel and invalid/stale handling |
| --- | --- | --- | --- |
| Committed URLs/definitions | ProjectState | Existing domain edits only | Menu never writes them |
| Inline/modal draft and errors | Existing value editor/workspace | Existing editing/validation | Menu neither replaces nor clears draft errors |
| Selected hierarchy code | table::State, coordinated by workspace | Resolve stable target at opening/action | Failed inline commit leaves old selection |
| Grid menu session/phase/active ID | table::State | Closed; fresh session on open; navigation/activation events | Clear on close/reset/view change; reject wrong session |
| Tree menu session/phase/active ID | ChartMenuState | Same, with Tree action enum | Same; opening also cancels pending card hold |
| Choice labels/IDs | Respective menu session | Snapshot all Hyperlink definitions in declaration order | No visible/URL/nonempty filtering; never store URLs |
| Scroll offset/list bounds | Respective menu session | Observed through local Viewport event | Fresh scroll widget ID per session and phase; discard stale observations |
| Return-focus destination | Respective menu session, resolved by workspace | Grid selected-row scope or surviving inline input; Tree card ID | Recheck target, mode, newer session and modal/drag guards before restoration |
| Failure feedback | WorkspaceState.attribute_error | Synchronous validation/launch result | Do not erase an existing inline validation error merely to show/open a menu |

Build choices from committed definition IDs/names, not visible Grid columns
or Tree card presentation. An empty URL is a selectable choice and yields
`No URL is set.` Use current ID lookup on activation, never a cached name,
URL, list index, hierarchy code or current selection as authority.

### Typed events, outcomes and Tasks

Keep the local enums distinct. Extend each context event to carry a session
and a local intent:

```rust
// Grid:
enum GridMenuIntent {
  Dismiss,
  Previous,
  Next,
  Activate(GridMenuItem),
  ChooseLink(AttributeId),
  Viewport(iced::widget::scrollable::Viewport),
  RestoreFocus,
}
// Tree has the same navigation/choice intents, with Activate(TreeMenuItem).
struct ContextMenuEvent { session: u64, intent: GridMenuIntent }
```

The Tree module defines its own `ContextMenuEvent` and `TreeMenuIntent`;
it must not import the Grid enum or workspace messages. Button messages
identify their item; keyboard events choose the current action/attribute
from that menu's phase. A late ChooseLink must match session, Links phase
and an offered attribute ID. Closed/wrong-session Activate is inert.

Preserve `WbsTable::update -> Outcome` and `ChartState::update -> Outcome`
instead of changing every caller to a new update signature. Extend their
outcomes narrowly:

- menu changed, optionally requiring scroll-to-offset;
- menu dismissed, carrying session and stable target;
- Grid insertion / Tree Add child, carrying the stable menu target;
- menu Open hyperlink, carrying session, package ID and attribute ID.

Workspace builds effects from these outcomes; the local synchronous updates
do not return and discard Tasks. Keep direct cell/card OpenHyperlink outcomes
distinct so ordinary buttons do not require a menu session.

```text
Grid menu button / RowMenuKeyboard
-> Grid ContextMenuEvent
-> .map(stdwidget_wbs_table::Event::ContextMenu)
-> .map(view::Event::Table)
-> view::route_event
-> App::Message::Workspace(Workspace::Message::Table)
-> App::update -> Workspace::update -> update_table_view
-> table.update -> typed outcome -> workspace coordination

Tree menu button / menu keyboard capture
-> Tree ContextMenuEvent
-> .map(org_chart::Event::ContextMenu)
-> .map(view::Event::Tree)
-> view::route_event
-> App::Message::Workspace(Workspace::Message::Tree)
-> App::update -> Workspace::update -> update_chart
-> ChartState::update -> handle_chart_outcome
```

Keep ignored menu keys on the existing subscription path:
`forward_event -> App::Message::Event -> App::handle_event -> handle_key ->
WorkspaceState::handle_key -> Message::Table/Tree -> Workspace::update`.
Give each physical key exactly one emitter. Extend the existing Grid
keyboard wrapper to capture its menu navigation/activation keys, including
Escape, and apply the same bounded capture to Tree; captured keys must not
also be forwarded by the ignored-event subscription. Unhandled keys while a
menu is open must not fall through to editor, structural, undo or shell
navigation. Modal dispatch remains ahead of menu dispatch.

For a scroll request, the workspace creates
`Task<GridContextMenuEvent>` with
`iced::widget::operation::scroll_to(widget_id, AbsoluteOffset {
x: None, y: Some(offset) })`, maps through
`Event::ContextMenu`, `workspace::Message::Table`, then
`App::Message::Workspace`. Tree uses its own ContextMenuEvent,
`org_chart::Event::ContextMenu` and `Message::Tree`. Installed
`iced_runtime-0.14.0/src/widget/operation.rs::scroll_to` accepts this
optional-axis offset and returns `Task<T>`; the scrollable takes
`widget::Id`, not an invented `scrollable::Id`.

Dismissal/launch queues a local `RestoreFocus` via `Task::done`, mapped
through the same boundaries. Its recipient is the owning component and
workspace. Retain the last session counter after closing; permit this
completion only if it is still the last session, no menu/modal/drag/file
operation supersedes it, the view mode matches and the package still exists.
Then create `Task<LocalContextMenuEvent>` using the existing generic
`focus_first_owned` helper or `iced::widget::operation::focus`, and map it
through those boundaries too. Focus/scroll operations themselves need no
invented success completion or async launcher result.

No menu text inputs or blur state are introduced. Existing editor blur
collection stays typed to its editor's local events; never collect it as
the context-menu event type.

### Selection, drafts, stale targets and existing actions

At opening, run workspace guards before menu mutation. Resolve the package
ID and use existing `select_table_row(package_id, None, false)` selection
coordination when changing packages; a failed inline commit must return its
input-focus Task and open no menu. Same-package opening leaves the inline
draft untouched. Do not clear its error, validate it as a hyperlink, or
commit it merely because a link choice is activated.

Close the other view's menu and shell menu; stop resize; cancel Tree press
before showing a menu. Retain root/modal/about/definitions/native-file,
import-reading, export-running and drag guards both at opening and at
terminal action handling, not just in the view. Closing menus on view,
document and definition changes invalidates their sessions/scroll IDs.

At activation re-resolve the stable package ID to its current hierarchy
code. Do not operate on whichever package is now selected. If necessary,
apply the same guarded package-selection coordination; on failure keep the
old draft and selection and perform no structural action/launch. Recompute
root availability for Grid insertion. Existing insertion remains the
existing transactional save/undo path; Tree Add child retains its existing
new-card focus outcome. Menu Cancel never cancels an inline editor.

For Open, extract/reuse only the committed-value lookup/decode/launch tail
of `open_committed_hyperlink`, after guarded selection, without its draft
presence veto or another call that commits/switches the active attribute.
Do not change the editor's current-draft Open behavior. Resolve current
definition/type and value by IDs, decode with `HyperlinkValue::decode`,
and call `startup::open_hyperlink` synchronously. Missing package,
removed/retyped attribute, missing value or invalid encoding gets actionable
feedback and zero launch calls. Do not fall back to the first visible link
or a different selection. Successful/failed launch ends the menu and
restores appropriate focus; neither saves nor closes an editor.

Return Grid focus to a stable selected-row focus target; use the surviving
inline input when that row still owns a draft. The current hierarchy
mouse_area is not focusable: add a stable row focus target using the existing
focusable-action pattern if there is no usable cell scope, including a
hierarchy-only/all-hidden-attribute table. Tree uses the existing
`org_chart::chart_card_scope_id`. Do not restore focus to a hidden hyperlink
cell solely because that hyperlink was chosen. A deleted target gets
feedback, no synthetic selection and no attempt to focus a different row.

### 360 x 320 geometry

Keep panel geometry derived in the read-only responsive view. Bound width
to available width (retain 180px preference for existing actions; permit the
link phase to use a wider bounded panel for names). Bound height to the
viewport minus shared padding; clamp x/y using the actual bounded panel
size, not `ROW_MENU_HEIGHT`. Place the choice list in a bounded vertical
scrollable; any Open link header remains outside it.

Use fixed-height choice rows with a single-line name and a way to reveal
the full name without widening the viewport. Track absolute offset/list
bounds through `on_scroll` and a session-stamped initial layout observation.
On keyboard navigation, compute the minimum offset making the active row
fully visible; emit a scroll request only when needed. Refresh geometry on
resize. Fresh widget IDs for each menu session/phase make late scroll
operations harmless. Use an initial bounds observation, not an assumption
that `on_scroll` always fires for an unscrolled/new list.

### Browser activation and a necessary adjacent change

Launch directly in terminal workspace handling:

```text
ChooseLink -> current ID/value validation -> startup::open_hyperlink
-> startup::browser::open_link -> synchronous wbsOpenLink bridge
-> web/bootstrap.js::openLink -> window.open/location.replace
```

Never put launch in `Task::perform`, `Task::done`, a chained Task,
subscription, timer or promise. Return focus/scroll Tasks only after the
synchronous launch attempt. Preserve the existing platform bridge and
opener-isolation behavior; accepted handoff is not proof of destination
load. Iced/Winit scheduling can still defer delivery: source routing
does not prove browser transient activation remains active.

Concrete blocker outside the five named menu files:
`startup.rs::browser_handles_key` currently excludes ContextMenu and F10;
the capturing `handle_keydown` listener stops their propagation whenever
no attribute editor is open. Add narrowly recognized Context Menu and
Shift+F10 canvas delivery. The browser adapter's Tab-exit policy also only
knows ShellState, not local context menus. Synchronize a small menu-active
policy flag on all open/close/reset paths so Tab dismissal reaches Iced
while a context menu is active. Keep this as keyboard delivery policy,
not a browser URL cache, global shortcut, or new domain owner.

### Module layout and incremental plan

1. Extend local state/events in
 `src/ui/components/stdwidget_wbs_table.rs` and
 `src/view/org_chart/context_menu.rs`; preserve
 `stdwidget_wbs_table/model.rs::RowMenuAction`.
 Add pure phase/navigation/session tests first.
2. Wire target-bearing outcomes and guards in
 `src/app/workspace/table/actions.rs`,
 `src/app/workspace/table/events.rs`,
 `src/app/workspace/chart.rs`; narrowly factor the committed launch tail
 in `src/app/workspace/value_editor.rs`. Add workspace draft/stale tests.
3. Pass the read-only menu presentation in `src/view/mod.rs`; bound
 geometry, add typed scroll/focus effects and single-delivery keyboard
 capture; adjust existing key dispatch in `src/app/workspace.rs`.
 Add only the necessary browser key/menu-policy delivery in
 `src/startup.rs`. Verify native/browser paths before acceptance.

No new application root variants, subscriptions, reusable menu framework,
ViewModel, event bus, domain type or persistence migration are needed.

### Focused tests and risks

- Grid retains exact old insertion ordering/root enablement; Tree retains
Add child. Both offer every Hyperlink definition, including hidden,
empty and blank-description values, in definition order; exclude other
types. No auto-launch for the single-link case.
- Both phases: Up/Down wrapping, disabled-item skipping, Enter/Space
exactly once, Escape/Tab dismissal, Context Menu/Shift+F10 invocation,
unrelated keys do not edit/promote/drag/navigate the background.
- Opening a different target with invalid inline data leaves draft,
validation error, selection and focus intact and menu closed. Same-row
committed Open does not save/cancel any inline draft. Valid selection
coordination is distinguished from Open itself; insertion still uses
existing transactional behavior.
- After renumber/reorder, all terminal actions use the original package ID;
deletion, removed/retyped attributes, old-session activation and late
viewport/focus completion cannot target newer state.
- Empty choice produces `No URL is set.`; decode/URL validation and
platform failure produce visible feedback and zero project/undo changes.
Mock launcher records exactly one call and committed, not draft, URL.
- 360x320 with many long names: bounded panel, first/last item reachability,
pointer wheel/scrollbar, keyboard auto-scroll/wrap, resize, active-row
visibility and dismissal/focus return. Include hierarchy-only Grid.
- Real Iced widget tests exercise event status and subscription
non-duplication. Mocked browser delivery tests cover ContextMenu,
Shift+F10, menu-active Tab and modal/editor priority.
- Real Windows and browser trusted pointer/keyboard paths verify popup
success/failure, activation immediately at the adapter, exactly-once
launch, focus return and card-hold non-interference. Screen-reader
roles/announcements remain unverified; keyboard tests do not establish
accessibility compliance.

**Blocker:** Browser capture currently prevents required shortcuts.
**High:** Reusing the entire current committed-open helper can save another
inline attribute or refuse same-row committed launch; direct selection in
menu opening can bypass draft guards. **High:** selected hierarchy-code
targeting or unsessioned events can act on a stale/different package.
**High:** a deferred launch can lose browser activation. **Medium:**
fixed-height panel math and untracked scrolling can hide the active choice;
unguarded late focus can override a newer modal.

Implementation verification, not run here: `cargo fmt --check`,
`cargo check`, applicable menu/workspace/launcher tests, `cargo test`,
and `cargo check --target wasm32-unknown-unknown` when available.

### Outstanding decisions / feasibility gates

- Zero Hyperlink definitions: recommend a disabled Open link action in
each action menu; confirm this unrecorded presentation detail with UX.
Do not confuse zero definitions with definitions whose URLs are empty.
- Same-panel choice presentation, full-name revelation and any requested
back-to-actions behavior need UX confirmation if they differ from the
minimal recommendation above; they do not justify reopening approved
multiple/hidden/empty link scope.
- Browser user activation, reserved-key delivery and required failure
reporting are measured feasibility gates, not established guarantees.
If actual supported browsers cannot launch synchronously after typed
Iced routing, stop for a product decision; do not silently substitute a
deferred launch, global shortcut, DOM URL cache or navigation of the
application window.

Handoff: software engineering for this bounded slice, focused state/routing
tests before integration. No implementation or test execution claimed.

## 2026-12-29 — Read-only Grid/Tree menu routing review

**Status:** One high-confidence Tree keyboard-routing risk identified; no
application code or tests changed.

- **High:** The Tree context-menu view (`src/view/org_chart/context_menu.rs`)
  maintains visual menu focus but does not capture keyboard events. Root
  handling in `src/app/workspace.rs` depends on events reaching the app
  subscription, while `src/app/events.rs::forward_event` forwards only
  ignored events (apart from undo). A focused Tree hyperlink control can
  therefore consume Space as Edit/Open instead of activating the menu.
  Minimum fix: route Tree menu keys through a session-stamped, capturing
  local wrapper, as Grid does, so the same key cannot also reach the
  background control.
- Grid/Tree session checks and synchronous committed-link launch paths appear
  consistent on source inspection. Browser menu-open synchronization is
  updated after each `App::update`; no separate high-confidence stale-session
  or deferred-launch defect was found.

**Outstanding:** Add a focused Tree widget/routing test with a focused
hyperlink control, verifying Space activates the menu exactly once and does
not edit/open the background control; then implement the minimum fix.

## 2026-12-29 — Ctrl+K clipboard slice architecture

**Status:** Conditional design; platform feasibility remains a blocker.
Read-only inspection only. No clipboard access, browser launch, application
code changes, external services, compilation, or tests were performed.
Feature 023's approved plan selects the full workflow because this slice
introduces root routing and asynchronous effects; no new feature artifacts
or branch are proposed.

### Scope and existing path

AC-4 and `ux.md` require Ctrl+K anywhere while the hyperlink child is active,
not only when URL has focus. A nonempty valid HTTPS URL of at most 2,048
UTF-8 bytes replaces the complete URL draft; empty, invalid, or inaccessible
text leaves it intact and shows an actionable error beside the URL. No
description change, save, focus movement, project commit, or launch follows
from the shortcut. Grid/Tree activation and their separate context menus
remain independent and unchanged.

`src/main.rs` uses `iced::application`; the manifest pins Iced 0.14.
Current child view emission follows:

`stdwidget_hyperlink_editor::Event::Url` ->
`ValueEditorView::view().map(stdwidget_value_editor::Event::Hyperlink)` ->
`src/view/mod.rs` `.map(view::Event::ValueEditor)` ->
`ShellView::view().map(route_event)` ->
`app::Message::Workspace(workspace::Message::ValueEditor(...))` ->
`App::update` -> `Workspace::update` -> `update_value_editor` ->
`stdwidget_value_editor::State::update` -> hyperlink child `State::update`.

The existing keyboard route is instead
`forward_event` -> `app::Message::Event` -> `App::handle_event` ->
`App::handle_key` -> `WorkspaceState::handle_key` -> `editor_key`.
Higher-priority modal/file/drag guards must continue to win.
`forward_event` forwards ignored keys but not arbitrary captured keys;
`forward_editor_escape` forwards captured Escape only. The existing
`sync_attribute_editor` browser flag covers other editors too, so it is
insufficient authorization for a clipboard read.

### Ownership, validation and outcomes

- `stdwidget_hyperlink_editor::State` owns URL, existing `session:
  AttributeId`, touched/domain errors and a separate transient URL clipboard
  error, initially absent. Add a URL revision and latest-request identity;
  reset them with each new child. Keep platform clipboard contents ephemeral,
  never log or persist them. No loading indicator or focus change is required.
- Local request/completion events carry session and request identity plus the
  revision observed when the request was made. A result is accepted only for
  the current active child/session, latest request and unchanged URL revision.
  Increment/invalidate the revision on every actual URL change, including
  typing, blur/Open/Save normalization and accepted replacement; cancellation,
  close, replacement child, document reset and later request invalidate prior
  work. This also prevents a late error from obscuring newer edits.
- Test empty explicitly before calling
  `model::validate_hyperlink_url`: `hyperlink.rs::validate_url` deliberately
  accepts empty stored values. Validate the original clipboard text unchanged;
  do not apply the editor's typed-input HTTPS-prefix normalization, trimming,
  truncation, or pair validation. Pair validation on Save still requires a
  description for a nonempty URL. Success replaces the URL and revalidates
  dependent fields under existing touched rules; failure changes neither
  draft field. Do not copy invalid clipboard contents into an error message.
- Render the separate clipboard error through the existing
  `stdwidget_dialog::text_field` URL error argument so it is beside the field
  with the existing border/text treatment. Preserve existing domain errors
  rather than overwriting them in `refresh_errors`; clear the transient error
  on a new request, URL edit or successful replacement. Existing `notice`
  and `dialog_error_message` are dialog-level Open errors, not the approved
  URL-adjacent clipboard feedback.
- Child Save/Cancel and their existing direct-commit versus nested-staging
  outcomes stay unchanged. No new focus or blur Task is needed; retain the
  existing session-stamped blur, mapped focus Tasks and their local message
  type. If Save/Cancel occurs while reading, the platform operation may
  finish but its result must be ignored.

### Native routing and error observability

Use the existing subscription route, with an exact Ctrl+K predicate
(case-insensitive K; no Shift/Alt/Logo), restricted to an active topmost
hyperlink child. Preserve `KeyPressed.repeat` long enough to reject repeats;
`App::handle_event` currently discards it. Extend forwarding so exactly one
of ignored and captured delivery handles each native press: either extend
`forward_event` for this captured key once, or add a captured-only filter
active only for the hyperlink child; do not make both subscriptions forward
the same status. Confirm definitions/editor modal predicates cannot overlap.
`editor_key` delegates the semantic request to the child via
`update_value_editor(Event::Hyperlink(...))`, rather than treating K as
navigation or routing it to Grid/Tree.

The installed Iced 0.14 runtime provides `iced::clipboard::read() ->
Task<Option<String>>`; `iced_winit-0.14.1/src/clipboard.rs::read` converts
backend read errors to `None`, as it also does for an unavailable clipboard.
Create a request identity before starting the Task and map completion through
`Event::Hyperlink` -> `workspace::Message::ValueEditor` ->
`app::Message::Workspace`. Explicitly handle `Some(\"\")`, invalid
`Some(text)` and `None`; for `None`, use truthful generic feedback such as
“Clipboard text is unavailable or could not be read.” Do not claim permission
denial or an empty clipboard specifically. If product requires distinguishing
native failure from absent text, Iced's API cannot provide it: investigate a
separate fallible native adapter and obtain approval before adding one.

### Browser gesture-safe candidate

`src/startup.rs::browser::install` already installs a capturing window
`keydown` listener. With any attribute editor open, `handle_keydown` currently
returns and leaves delivery to Winit; a later Iced subscription/Task is not
proof that a clipboard call remains in the trusted gesture. Recommended
candidate, subject to experiment:

1. Synchronize a **narrow topmost hyperlink-child policy snapshot** after
   every relevant `App::update`, including opening, nested child transitions,
   closure, higher-priority modal activation, edits and reset. It contains
   only active session and URL revision, not clipboard data or project URLs.
   The policy must follow the actual priority in `WorkspaceState::handle_key`
   and never authorize a background editor.
2. In that existing capture listener, only for canvas-targeted exact Ctrl+K
   and an authorized snapshot, suppress the browser default and stop delivery
   to Winit. Also suppress matching repeat events without starting reads.
   Invoke `navigator.clipboard.readText()` **synchronously during the trusted
   keydown callback, before any Task, channel, promise continuation or
   await**. Handle missing API, synchronous throws and Promise rejection.
   Catch rejections so `web/bootstrap.js`'s global `unhandledrejection`
   handler does not turn a permission denial into startup failure.
3. Allocate a monotonic request ID in the capture path and enqueue a typed
   Started notification with snapshot and ID before any completion. Bridge
   promise settlement to one typed success/failure notification, retaining
   callbacks safely until settlement. Deliver via an always-live browser
   notification subscription analogous to `BrowserFileEvent` in `startup.rs`;
   map to `workspace::Message::ValueEditor(Event::Hyperlink(...))`. Never
   route the same browser press through the native/Iced shortcut path.
4. On Started, the child checks active session and snapshot revision and
   records only a newer request; on completion it checks session, latest ID,
   and revision again. Close/replace or a more recent request/edit makes late
   success **and** failure inert. Ensure notification ordering and buffering,
   including synchronous API failure, are testable. Release callbacks and
   message payloads on settlement; if the host cannot cancel a promise, do
   not retain closed-editor state on its behalf.

The snapshot/notification ordering relative to queued Iced input, Save,
Cancel and reopening is a specific implementation risk, not an established
guarantee. An input already delivered to Winit but not yet reflected in the
snapshot could otherwise be overwritten. Demonstrate ordering with an
actual browser event-loop probe and integration tests; if it is not reliable,
introduce an explicit ordered invalidation handshake at the host boundary or
stop for architecture review before implementation. Merely guarding with
the last processed revision is not sufficient proof.

### Verification and gates

- Unit tests: exact modifiers/case/repeat; nonempty valid exact-byte
  replacement; empty/invalid/2,048/2,049-byte and `None`/rejected reads;
  URL-adjacent feedback and correction; preexisting URL/domain errors;
  unchanged description/project; nested and direct Save/Cancel.
- Routing tests: ignored and captured key produce one read, not two; other
  editors and higher-priority modals produce none; each Task maps through
  both parent boundaries; no Grid/Tree action or launcher is invoked.
  Exercise old session, second request, edit/blur normalization, close/reopen,
  late success and late failure. Browser bridge tests mock API unavailable,
  synchronous throw, resolve, reject, request ordering and event suppression
  without reading the real clipboard.
- Actual Windows and each supported browser require a separately authorized,
  isolated manual experiment: genuine Ctrl+K delivery/interception and repeat,
  secure-context/API/permission availability, invocation during trusted
  activation, permitted/empty/invalid/denied read, focus, errors, lifecycle
  races and no duplicate reads. A site script cannot prevent browser-reserved
  shortcuts that never reach it. Permission policy, iframe context, browser
  differences or a never-settling permission prompt may prevent the approved
  behavior or observable feedback. Escalate demonstrated infeasibility or
  unresolved timeout semantics to product/UX; do not silently remap Ctrl+K.
  Screen-reader announcement remains separately unverified.
- Engineering handoff: implement after the feasibility gate, then run
  `cargo fmt --check`, `cargo check`, targeted tests, `cargo test` and
  `cargo check --target wasm32-unknown-unknown` when available; run browser
  bridge tests and real target checks separately. None were run here.

**Decision:** Keep the child as draft and result owner, use Iced's observable
native result with honest generic failure, and use a narrowly scoped,
gesture-time browser bridge only if ordering and platform experiments pass.
Do not use a global Ctrl+K handler, asynchronous browser read started from
an Iced Task, inferred native error categories, a global clipboard cache, or
changes to Grid/Tree hyperlink activation. Outstanding: authorized
experiments, potential host-ordering resolution, implementation and all tests.

## 2026-12-30 — Ctrl+K feasibility and ordering reassessment

**Status: browser ordering remains a blocker for the integrated slice.**
The user reports that a temporary capture-phase probe on the actual WASM
editor, using CDP-dispatched Ctrl+K, reached synchronous `readText()` in
headless Windows Chrome 159 and Edge 159 with `isTrusted` and active user
activation. Controlled valid, invalid and empty clipboard values matched;
denial produced `NotAllowedError`. The probe intercepted the key before Iced,
so it did not test Iced delivery or ordering. Physical keyboard delivery,
Firefox, and actual native Iced shortcut delivery remain unverified. A native
PowerShell clipboard read/write is not an Iced integration test. These are
user-reported results; this reassessment ran no experiments.

Previous user authorization permits proceeding despite outstanding platform
checks; it does not establish an ordering mechanism or justify shipping a
known race. The browser probe materially supports gesture-time feasibility,
but does not close the ordering blocker in the preceding handoff.

### Why the previous candidate is insufficient

In installed `iced_winit-0.14.1/src/lib.rs`, converted window events enter
`events`; asynchronous actions can independently append to `messages`.
At `AboutToWait`, `UserInterface::update` processes window events and appends
widget messages, after which interaction events are broadcast to
subscriptions; the program then drains the accumulated messages. The
clipboard notification and its snapshot are therefore not ordered with
respect to previously captured but unprocessed keyboard or pointer events
merely because their DOM events happened first.

For example, URL edit **E**, Ctrl+K **K**, and clipboard completion **R** can
occur in that DOM order while E is still queued. A host Started/Result
notification can be ahead of E's eventual `Event::Url` in the app message
queue. Checking the revision captured at K against the last *processed*
revision can accept R before E; E can then overwrite the pasted URL even
though E happened before K. The inverse timing can also make stale errors or
modal transitions appear in the wrong order. Session, revision, request ID
and a FIFO clipboard notification channel alone do not establish the needed
cross-queue ordering.

### Required invariant before browser integration

For every accepted K, identify its **own** DOM-started read and its position
in the same ordered application event stream as URL edits, blur/normalization,
Save, Cancel and editor replacement:

1. Process every relevant event preceding K before registering K against the
   active session and URL revision.
2. Buffer R if it arrives before K is registered. Accept R exactly once only
   if that same session and request remain current and no later relevant URL
   edit or terminal transition has been processed. A later request supersedes
   an earlier one. Otherwise discard success and failure alike.
3. If R is processed before a later edit, the later edit must still win; if
   the edit is processed first, R must be discarded. Save/Cancel and
   close/reopen likewise take effect according to their actual event order.
4. Prove a one-to-one correlation between each trusted DOM K/read and its
   in-band marker, including key repeats, multiple rapid requests, dropped
   or intercepted keys, modal changes and closure. An unmatched marker or
   result must fail closed; an unverified FIFO cannot be shifted onto the
   next K and treated as that next key's read.

A possible design to investigate is a capturing widget around the actual
hyperlink modal that publishes a session-stamped in-band K marker in widget
event order, while the DOM listener starts the read synchronously and the
bridge buffers early results. However, the Iced `KeyPressed` event does not
itself carry the DOM request ID. This review has not established a
collision-free, loss-detecting way to associate those markers with
individual DOM reads, nor proven all relevant terminal events share the
same ordering boundary. Do not implement that sketch as if correlation or
queue ordering were already guaranteed. Also do not rely on an arbitrary
timer, redraw, `requestAnimationFrame`, snapshot resync after `App::update`,
or a subscription notification as an ordering barrier.

### Handoff and remaining gates

- **Stop integrated browser implementation** until engineering supplies an
  implementable correlation/ordering protocol with explicit failure behavior,
  and demonstrates it with deterministic queue/race tests against the actual
  Iced path. Return to architecture review if it cannot be expressed without
  an assumption about matching or queue order. This is a correctness stop,
  separate from the user's permission to proceed with unverified platforms.
- Native may be developed as an independent bounded increment under that
  permission, but must also preserve event ordering: a native in-band modal
  widget marker can initiate its own `iced::clipboard::read()` without any
  DOM-read correlation problem. A subscription-only K may be broadcast
  after later widget input in the same batch, so the prior native shortcut
  suggestion is not by itself sufficient. Test the marker against URL,
  blur and terminal events, single delivery and stale results; actual native
  keyboard delivery remains an acceptance gate, not established by
  PowerShell.
- Once ordering is resolved, verify E/K/R permutations, rapid K/K with
  reversed completions, captured and ignored keys, queued Save/Cancel and
  close/reopen, stale errors, nested/direct editing, and no Grid/Tree launch.
  Actual physical input, supported browser coverage, native UI and
  accessibility checks remain outstanding. Browser clipboard denial must be
  reported without leaking promise rejection to the global startup handler.

No application code was edited, and no tests or further experiments were run
in this reassessment.

## 2026-12-30 — Native synchronous in-band clipboard follow-up

**Status: conditionally approve the native-only architecture increment, not
platform acceptance.** A single synchronous widget-stream clipboard result
removes the native clipboard completion-versus-queued-Save race. Merely
changing the read while leaving all keyboard cancellation routing untouched
does not establish the requested complete ordering guarantee. Browser
correlation/ordering remains blocked and is not changed by this recommendation.

### Local API and backend evidence

- `Cargo.toml` enables Iced 0.14 advanced widgets; `Cargo.lock` selects
  `iced_core` 0.14.0, `iced_runtime` 0.14.0, `iced_widget` 0.14.2,
  `iced_winit` 0.14.1, `window_clipboard` 0.5.1 and `clipboard-win` 5.5.0.
- Installed `iced_core-0.14.0/src/clipboard.rs`, `Clipboard::read`, is
  synchronous: `fn read(&self, kind: Kind) -> Option<String>`. The widget's
  `&mut dyn iced::advanced::Clipboard` can call
  `read(iced::advanced::clipboard::Kind::Standard)` directly. Do not write,
  use Primary, connect another clipboard, or introduce unsafe application code.
- Installed `iced_winit-0.14.1/src/clipboard.rs` delegates Standard reads to
  `window_clipboard::Clipboard::read().ok()`; disconnected state returns None.
  Errors and missing text are not distinguishable through this API.
- `window_clipboard-0.5.1/src/platform/windows.rs` calls
  `clipboard_win::get_clipboard_string()`. `clipboard-win-5.5.0/src/lib.rs`,
  `get_clipboard` and `Clipboard::new_attempts_for`, open the clipboard with
  ten retries and 5-ms sleeps between failures. The contention retry budget
  includes about 50 ms of sleeps, not a bound on the entire read.
  `src/raw.rs::get_string` retrieves CF_UNICODETEXT and allocates/converts
  the clipboard buffer before application validation.
- The macOS and Linux platform adapters also expose synchronous provider
  reads; their platform timing has not been established here. The locked
  Windows dependency graph does not demonstrate Linux clipboard availability.

### Smallest ownership and message flow

Keep the wrapper feature-local in
`src/ui/components/stdwidget_hyperlink_editor.rs`, or minimally extend the
existing `stdwidget_keyboard::intercept` handler to receive Clipboard without
changing unrelated callers' behavior. Preserve child widget tree, layout,
operate, drawing, mouse interaction and overlay delegation.

```text
Actual hyperlink modal wrapper Widget::update, exact nonrepeat Ctrl+K
  -> synchronous Standard clipboard read
  -> shell.publish(single local ClipboardRead { session, result })
  -> shell.capture_event(); do not forward K to the input
  -> .map(stdwidget_value_editor::Event::Hyperlink)
  -> .map(view::Event::ValueEditor)
  -> .map(view::route_event)
  -> app::Message::Workspace(workspace::Message::ValueEditor(...))
  -> App::update -> WorkspaceState::update
  -> WorkspaceState::update_value_editor
  -> stdwidget_value_editor::State::update
  -> active hyperlink State::update
  -> local draft/error mutation, Outcome::None, Task::none at workspace
```

The result must be accepted by matching the active session directly, not by
the current pending-request check. Do not emit RequestClipboard followed by
a second message. Remove the native read Outcome/Task route and native
pending-request state; an asynchronous browser protocol, if later approved,
needs a distinct path. Existing focus Tasks remain explicitly mapped through
`Event::Hyperlink` and `Message::ValueEditor`, then `app::Message::Workspace`.
No clipboard Task, subscription completion, timeout or request correlation
is necessary for this native path.

| State | Owner | Initial/mutation/reset |
| --- | --- | --- |
| Session | Hyperlink State | Fresh on open; compare before applying any clipboard success/error; closing removes owner |
| URL, description, touched/errors | Hyperlink State | Initialize from pair; mutate only in State::update; existing blur/Save validation; Cancel discards |
| Clipboard error | Hyperlink State | None initially; generic unavailable/empty/invalid feedback; valid paste or changed URL clears as currently defined |
| Optional cancellation latch | Wrapper widget Tree | Session-local; suppress further reads after locally captured cancellation until rebuilt for a new session |
| Staged pair | Value-editor package draft | Child Save stages; child Cancel does not change it; parent Save commits/Cancel discards |
| Committed pair/undo | Workspace/project | Direct Save commits one pair/undo step; paste alone never commits |

Use an explicit typed result category for empty, unavailable, invalid and valid
text if convenient. Validate byte length before URL parsing. Avoid publishing
large invalid raw clipboard strings when only a generic/field error is needed.
Domain validation remains independent of Iced and is authoritative on Save.

### Ordering assessment and necessary caveats

1. **Native clipboard race removed.** Installed
   `iced_winit-0.14.1/src/lib.rs:1123-1218` appends widget messages after
   pre-existing asynchronous messages. Installed
   `iced_runtime-0.14.0/src/user_interface.rs::UserInterface::update` processes
   base events in sequence. With no clipboard completion in the asynchronous
   queue, base-stream E/K/Save produces E/result/Save; Save/K produces
   Save/result. The latter result is ignored after successful close, but may
   update the still-open draft after failed Save. K/E lets the later input
   message win. K/K results follow K order. Session mismatch or no active child
   rejects both success and error after close/replacement.
2. **High if left unresolved — keyboard Cancel is currently out of band.**
   `src/app/events.rs::forward_editor_escape`, `App::subscription` and
   `WorkspaceState::editor_key` deliver Escape through subscriptions;
   `stdwidget_keyboard::capture` deliberately excludes it. An earlier
   Escape and later widget Save can therefore still be processed as Save then
   Cancel. To claim terminal ordering, capture Escape in the hyperlink modal
   and publish a session-checked local Cancel, exactly once, before child
   handling. Do not also forward its captured Escape through the existing
   subscription. A narrow hyperlink-only subscription exclusion is sufficient;
   leave package/other editor behavior intact. Pointer Save/Cancel already
   use the child stream. Session-check terminal events as well where stale
   rendered messages could otherwise target a replaced child.
3. **Blur/focus are not all synchronous.** Pointer blur from
   `stdwidget_dialog::BlurObserver::update` is published in widget update;
   check its relative position to action messages in full-modal tests.
   `stdwidget_dialog::move_focus/collect_blurs` uses operation Tasks, so
   programmatic blur collection is not a physical-input ordering barrier.
   Retain its child message mapping/session guard. Save must continue to
   normalize and validate the whole current draft without waiting for blur.
   Do not reintroduce clipboard-request invalidation on delayed blur:
   this native result has already been applied in band. Test Tab/blur/K
   batches; if a required observable result depends on stricter focus ordering,
   bring that narrow issue back rather than claiming this read solves it.
4. **Overlay scope matters.** `view::modal_overlay` is a stack/opaque base
   widget, not an advanced overlay; the nested hyperlink view replaces the
   package-editor view (`ValueEditorView::view`) and the wrapper surrounds the
   whole child panel, including action focus. Background messages are guarded
   by WorkspaceState. But UserInterface processes advanced overlays for the
   entire batch before base events and skips base handling for captured events.
   A future interactive overlay may swallow K or reorder its own messages
   against base messages. Existing Open-link tooltip is presentational, not
   a justification for assuming arbitrary overlays are safe. Verify tooltip
   hover and background menu layers; do not add an interactive overlay or
   capture K in both overlay and base paths without another ordering proof.
5. **Privacy and timing.** Read only on exact Control+K (no Alt/Logo/Shift),
   case-insensitive K, in the rendered active hyperlink modal. Capture repeats
   without reads/messages; delegate unrelated keys. No monitoring, startup
   read, cache, clipboard write, URL opening or telemetry. Raw clipboard text
   in the current Debug event may be exposed by debugging/tracing, so redact
   clipboard payloads and do not log invalid clipboard contents. A queued K
   after Cancel can still reach the old widget before app updates rebuild it:
   session checks prevent mutation, not that read. A cancellation latch is
   appropriate if avoiding those reads is required; do not indiscriminately
   latch Save, since failed Save must leave Ctrl+K usable.
6. **Performance limitation, not proven bounded latency.** Synchronous reads
   are normal Iced widget practice, but clipboard contention, delayed OS
   rendering and huge content can block the UI or allocate substantial memory.
   The 2,048-byte accepted URL limit does not bound backend allocation.
   Reject over-limit data without truncating or echoing it; benchmark actual
   Windows behavior. If the product requires hard read deadlines or bounded
   memory, this trait cannot satisfy them: a separately approved adapter is
   needed, not a return to the known-racy Task design.
7. **Snapshot semantics.** This reads the clipboard at widget processing time,
   not at the instant of physical keydown. No claim of physical clipboard
   snapshot or global ordering of unrelated asynchronous events is warranted.

### Increment and verification handoff

1. Add a counting fake Clipboard and failing native wrapper/full-UI batch
   tests, then implement the feature-local synchronous read and direct
   session-checked result. Retire native Task/request routing.
2. Include narrow in-band Escape cancellation and duplicate-subscription
   prevention if complete Save/Cancel ordering is claimed. Preserve keyboard
   navigation/focus Tasks, child staging and direct commit contracts.
3. Verify with actual `UserInterface::update` batches, retaining a pre-seeded
   unrelated asynchronous message: E/K, K/E, K/K with changing fake values,
   K/Save, Save/K (success and validation/commit failure), Cancel/K, K/Cancel,
   Escape/Save, Save/Escape, pointer and programmatic blur, and close/reopen
   stale successes/errors. Assert both published message order and final
   owner state, not only manually arranged State::update calls.
4. Test exact modifiers, focused Description/URL/Open/Save/Cancel, repeats,
   unavailable/empty/invalid/2,048-/2,049-byte values, unchanged description,
   no incidental input K, no duplicate read, no underlying package/Grid/Tree
   action, and tooltip-active routing. For direct editing assert no paste
   commit and one successful Save undo; for nested editing assert child-only
   staging/Cancel, parent Cancel discard and atomic parent Save/failure.
5. Engineering should run `cargo fmt --check`, `cargo check`, focused tests,
   the full applicable suite and WASM check for cfg/API regressions. Manually
   verify physical Windows Ctrl+K, rapid terminal sequences, clipboard
   contention/delayed rendering and large text, focus/blur and tooltip behavior.
   These are requirements for handoff, not executed checks in this review.

**Decision:** Approve the synchronous native result as the smallest viable
ordering correction, conditional on the terminal-route caveat and focused
verification above. Do not approve the existing Task path, an in-band marker
followed by an asynchronous native result, subscription-only K, or a browser
implementation inferred from this native API. No product behavior or
persistence representation needs to change. Outstanding: implementation,
executed queue/integration tests, measured native responsiveness and physical
platform checks; browser ordering/correlation remains a separate blocker.

No application code was edited and no compilation, tests or experiments were
run. Only this required architecture handoff was appended.

## 2026-12-30 — Clipboard worktree review

**Status:** No concrete critical clipboard defect identified in the reviewed
implementation, within the user's accepted timing limitations. No essential
fix identified.

The native interceptor reads in-band; the browser callback carries the
initiating editor session and the editor checks it again. Unavailable, empty,
and invalid clipboard text produce editor errors; clipboard event debug output
redacts the contents. This review does not establish physical platform
behavior.

**Outstanding:** Verify Ctrl+K and clipboard failure feedback interactively on
supported native and browser targets. No tests were run in this review.
