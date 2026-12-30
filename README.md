# WBS Builder

A Rust 2024 / Iced application with a dark workspace and a File, Edit, View, Help menu
bar. Open and save complete JSON, XML, and YAML WBS projects; import Excel work
breakdowns; edit custom attributes; and switch between a grid and an org chart on
Windows or WebAssembly. No sign-in or backend is needed.

## Prerequisites

- Rust and Cargo via rustup. Build verification used Rust/Cargo 1.99.1.
- The `wasm32-unknown-unknown` target.
- Trunk 0.22.2.
- Node.js 24 LTS for dependency-free startup-controller tests only.
- An up-to-date desktop Edge, Chrome, or Firefox with WebAssembly and graphics acceleration.
  Earlier native and browser tree/grid smoke checks were owner-verified; the updated
  table still requires native interactive verification.
- Optional: Python 3 for independent static-file serving.

Install missing Rust prerequisites:

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.2 --locked
```

Run all following commands from the repository root.

## Shared agents and skills

The `.github` directory is a Git submodule of
[skills-and-agents](https://github.com/peter-stevens-bh/skills-and-agents).
Initialize it after cloning:

```powershell
git submodule update --init --recursive
```

Alternatively, clone this project with `git clone --recurse-submodules`.
Each project commit pins a specific shared-configuration commit. Commit and push
changes inside `.github` first, then commit the updated submodule pointer here.
Use `git submodule update --init --recursive` after switching project revisions;
preserve any uncommitted submodule changes before updating it.

Project-specific `.specify` scripts and templates remain dependencies of this
project; moving agents and skills does not restore missing Spec Kit scripts.
The `.specify` configuration is version-controlled, except for the worktree-local
selected-feature file `.specify/feature.json`. Shared scripts, templates, and
memory files should be committed here when added.

## Run Locally

```powershell
trunk serve --locked --address 127.0.0.1 --port 8080
```

Open `http://127.0.0.1:8080`. Use Ctrl+C to stop the server. If this port is already in
use, choose another port; do not terminate unrelated processes.

The application uses a compact dark workspace theme inspired by VS Code. Menu and dialog
behavior remains unchanged, and the loading and recovery screens use the same visual palette.

On Windows, `cargo run --locked` opens a native window. The WBS hierarchy icon appears
in the window, the Windows executable, and at the left of the app menu. **View > Expanded**
moves the menu into the title bar; a check mark shows when this mode is active. Select it again to restore
the original layout. It starts unchecked on each run. In expanded mode, drag the title to
move the window, or drag an edge or corner to resize it. Tab moves through the menus and
window controls; Enter or Space activates the focused control. The browser version retains
its in-page menu bar. In the browser, **View > Expanded** switches to a compact menu at the
top of the page; the browser's own title bar and window controls remain unchanged.

**View > Tree view** toggles the checked tree-mode preference. Grid is the default;
switching modes preserves imported data and edits. The tree view is a scrollable org chart
with blue box outlines and white connectors. Parents are centered over their child subtrees.
The first visible attribute is centered in each box; the hierarchy code is at the bottom-left.
With no visible attributes, only the hierarchy code is shown.
In Grid view, columns have fixed pixel widths. Drag near a column separator, or the right
border of the last column, to resize it (minimum 80 pixels). The cursor changes to a
horizontal resize indicator over the drag target. Header and cells stay
aligned. Widths survive view switching and
attribute additions; successful imports reset them, while failed imports preserve them.

## Open, Save, and Import

Choose **File > Open** to replace the current project with a validated JSON
(`.json`), XML (`.xml`), YAML (`.yaml`), or YML (`.yml`) WBS file. Native files
preserve definitions, values, UUIDs, hierarchy order, settings, visibility, and
defaults. The complete file is validated before the current project changes.

Choose **File > Save** to write to the current native-file association, or
**File > Save As** to select a native format and destination. An unnamed project
uses Save As. Browser downloads are reported as handed off rather than verified
unless the File System Access API confirms the write. Opening another file while
the current project has unsaved committed changes requires Save, Don't Save, or
Cancel; after a verified Save, explicitly continue opening or stop after saving.

Choose **File > Import** and select an Excel `.xls` or `.xlsx` workbook containing one worksheet.
The worksheet requires a hierarchy-code header; all other columns are optional attributes
(see Workbook Format below).
The shortest code is the single root, which may have multiple segments (for example, `1.2`).
Every other code must have its immediate parent in the worksheet: for example, `1.2.1` is a child of `1.2`.
Codes must be unique and contain positive dot-separated integers.
Enter hierarchy codes as text in Excel to preserve segments such as `1.10`.
Excel Import remains separate from native Open and Save; a workbook import is
not a native-file association. Workbooks may be imported, but workbook export is
not available.

Date definitions support locale-aware short, medium (the default), long, and
custom Gregorian presentation. Custom patterns use lowercase `d`, `dd`, `mm`,
`mmm`, `yy`, or `yyyy`, each component at most once, separated by `-` or `/`.
The custom-pattern field shows a live example in the current locale.
Date settings allow optional inclusive minimum and maximum dates and an optional
default. Settings accept numeric dates in local order with `/`, `-`, or `.`,
localized month names, and ISO `YYYY-MM-DD`; a missing year uses the current
year. Two-digit years use the Windows regional cutoff when available; otherwise
enter four digits. Changing bounds rejects existing out-of-range values without
changing the project. Date value editing, conversion of existing nonempty values,
and importing into Date columns are not yet supported; those operations are
rejected without replacing project data. Native and browser dialog interaction
and focus still require manual verification.

Hyperlink definitions can be created with empty values. In the Tree work-package
editor, **Edit hyperlink** stages a description and HTTPS URL for the parent Save.
In Grid, click a hyperlink description or focus it and press Space to edit it
directly. In Tree, the first-visible Hyperlink has the same edit action.
The adjacent open button opens the committed HTTPS URL; the icon beside the
editor's URL field uses its current URL draft. Platform opening still requires
native and browser verification. In the hyperlink editor, Ctrl+K replaces the
URL with a valid HTTPS URL from the clipboard. Browser access requires a secure
context and clipboard permission; wait for the URL to appear before editing or
saving.
The editor adds `https://` to scheme-less URLs on validation; explicit
non-HTTPS schemes are rejected. Hyperlinks are displayed by description.
Converting existing definitions to Hyperlink and importing matching Excel columns
are rejected, as is converting a Hyperlink with nonempty values to another type.

Tree construction sorts codes in numeric hierarchy order and reports duplicate codes, invalid
codes, multiple roots, and missing parents. Parsing an empty code also fails.

## Build and Serve Static Files

```powershell
trunk build --release --locked
python -m http.server 8080 --bind 127.0.0.1 --directory dist
```

The generated `dist` contains the HTML, wasm, loader, and startup script. Serve that
directory over HTTP(S); opening the HTML through a file URL is unsupported.
The Python command uses only the standard library and does not rebuild the application.
Any static HTTP host serving `.wasm` as `application/wasm` can replace it.

No application server, remote font service, secret, or external data service is required.
`target` and `dist` are ignored build output.

## Validate

```powershell
cargo fmt --all -- --check
cargo test --locked
cargo check --locked --target wasm32-unknown-unknown
cargo clippy --locked --all-targets
cargo doc --locked --lib --bins --no-deps --document-private-items
node --test web\bootstrap.test.js
trunk build --release --locked
```

The library crate is named `wbs_builder_core`; the executable remains `wbs-builder`.
Their documentation is generated separately under `target\doc`.

The existing domain model has pre-existing unused-import/dead-code warnings; they are
not suppressed by the foundation. Menu state and startup-controller logic have focused tests.
`WorkPackageData` contains attributes only and can be used as `tree_struct::Node` content.
`WorkBreakdownStructure` owns a `tree_struct::Tree<WorkPackageData>` and exposes preorder
traversal, hierarchy-code lookup, and parent/child access. Relationship codes are derived from the tree.
Import construction now assembles `NodeBuilder` values and builds the WBS only after all
hierarchy checks pass. Workbook import, application storage, and rendering use the WBS directly.
Rendering follows preorder and calculates indentation from tree depth rather than code length.
`tree_struct` is the sole owner of parent/child relationships; no parallel shared-node
representation or stored relationship IDs are maintained.
Attribute definitions are ordered and identified by GUID-backed IDs. Each work
package stores its values in a map keyed by those IDs. `WorkPackageData` contains
only a hierarchy code and attribute values;
fixed Abstract/Description fields and work-package UUIDs have been removed.
`attribute(&code, name)` provides named lookup, and `parent_code` / `child_codes`
derive relationship codes from tree links. WBS construction validates unique, non-empty
attribute names and matching value counts on every node. Rendering shows Hierarchy Code
followed by all attributes in definition order, with aligned column headers and horizontal
and vertical scrolling. Hierarchy-only workbooks display codes without attribute columns.
Preorder traversal and tree-link indentation are preserved.
WebAssembly enables Iced's `web-colors` feature so its palette matches the native
application. Hierarchy connectors use drawn lines rather than font-dependent glyphs,
so both platforms display the same branch symbols.
Automated tests cover hierarchy-only imports, custom columns, empty values, invalid headers,
value alignment after sorting, and attribute changes that preserve tree relationships.
Application tests cover view switching, batch Save, validation errors, cancellation,
column drag limits, release/focus-loss handling, and width lifecycle across imports.
Chart geometry tests cover single-node, wide, and uneven trees, ordering, non-overlap,
connector endpoints, deterministic positions, and content bounds.

The owner verified earlier native and browser smoke checks with `test_resources/import_valid.xlsx`:
grid/tree switching, blue boxes and white connectors, whole-package Save and Cancel/Escape,
and draggable column separators all passed. The updated table needs native interactive verification.
Automated desktop interactions could import
the browser fixture but could not reliably exercise menus/drags because focus was restored
between actions; the owner's manual checks supplied this interactive verification.

## Workbook Format

Import accepts `.xls` or `.xlsx` workbooks with exactly one worksheet. The first used
row contains column headers:

- `Hierarchy Code` is mandatory and may appear in any column. `Code` is accepted
  for compatibility with existing workbooks. Header matching is case-sensitive.
- Every other column supplies an optional attribute; previously unknown names
  are added in worksheet order.
- Headers are trimmed and must be non-empty and unique. Supplying both hierarchy
  header aliases is an error.
- Attribute values are stored as trimmed strings; empty cells are valid, including
  Abstract and Description. Spreadsheet error cells are reported, not treated as blanks.
- A workbook may contain only the hierarchy column, but must contain at least one
  work package. Every row requires a valid hierarchy code, and the existing single-root,
  duplicate-code, and immediate-parent checks still apply.

Packages are sorted into numeric preorder without changing their attribute-value alignment.
**File > Import** opens a native Excel file picker in the desktop application and the
browser file picker on the web. Cancellation or read failures are reported without
discarding the current WBS. Browser cancellation requires the file input's `cancel`
event; if a browser does not emit it, the import can remain in progress.

## Editing Attributes

Select **Edit > Attributes** or **Add attribute** to manage Text, Yes/No, Integer, Number,
Currency, and Choice definitions,
even before importing a workbook. Select a row and choose **Insert** (also
available by right-clicking a row) to add a definition below it. With no
selection, Insert appends. Enter a unique, non-empty name and choose **Save**;
names are trimmed and every work package receives the configured default (empty
by default). **Cancel** or
Escape discards the draft. Ctrl+Up/Down selects rows, F2 inserts, and F9
saves. Edit an existing name in the table to rename it; saving preserves its
values, column width, and value-edit undo history. To remove an attribute,
select it and choose **Remove** (also available by right-click, F4, or Ctrl+D).
Confirm with **Yes**, then save the draft to delete the definition
and its work-package values. Choose **No** or cancel the draft to keep them.
Undo history retains edits to remaining attributes, but cannot restore removed
values or values invalid under newly saved constraints. Other attribute types
are not yet available.
Use **Show** to hide or show an attribute in the grid and tree. Hiding keeps its
definition, values, and column width; Save applies visibility changes.
Drag the `::` handle onto a row, or use **Up** / **Down** or
Ctrl+Shift+Up/Down, to reorder definitions. Save applies the order; Cancel
discards it. Column widths remain attached to their attributes.
Text definitions accept optional inclusive minimum and maximum lengths and a
default value. Length counts Unicode scalar values; empty values remain valid.
Choose **Edit...** in the Text row's Settings column, click that control, or
select the row and press F3 to edit all three settings in a child dialog.
Save stages the complete Text definition for the parent Save; Cancel or Escape
discards child-only changes.
Saving rejects constraints that existing work packages violate and identifies
their codes. Invalid workbook values use the configured default.
Yes/No values use checkboxes in the grid and whole-package editor. Their default
is No. Empty values remain empty until edited; `1`/`true` convert to Yes and
`0`/`false` to No when changing types or importing. Choose **Edit...** in the
Yes/No row's Settings column, click its default cell, or select it and press F3
to edit the default in a dialog. Save stages the change for the parent Save.
When changing a Yes/No definition to a numeric type, its default changes from
No to 0 or Yes to 1; an empty default stays empty.
Dialogs initially focus the first editable control, or the first action if there
is none. Tab and Enter move focus forward; Shift+Tab moves backwards. Up/Down
also move focus, and Space activates an action or checkbox. In Date settings,
Choice settings, and the work-package editor, Space opens a focused choice;
Up/Down select an option and Enter confirms it. Ctrl+Enter saves definition
settings. The definitions table's Type, Currency, and Format selectors support
the same keyboard controls. Long choice lists do not yet scroll automatically
to follow the keyboard highlight, and focused table cells may need manual
scrolling into view.
Number, Integer, Yes/No, and Choice settings validate fields when they lose
focus and show errors beside the field; dependent bounds and defaults are
rechecked when edited. Attribute names, work-package values, and Date settings
are checked on focus loss and Save. Date pattern, bounds, and default errors
appear beside their fields. Other definition fields still validate on Save.
Integer attributes accept signed 64-bit whole numbers and optional inclusive
minimum and maximum values. Empty values are allowed. Choose **Edit...** in
the Integer row's Settings column, click one of its parameter cells, or select
it and press F3 to edit its bounds and default in a dialog. **Save** stages
the settings; save the definitions dialog to commit them, or cancel either
dialog to discard its changes.
Number attributes have optional inclusive bounds and 0–9 decimal places
(default 2). Values round to the nearest configured precision, with midpoints
away from zero. The original and rounded values must both fit the range.
Entry and display use the device or browser locale, including grouping
separators; workbook numeric cells are locale-independent. Values use exact
96-bit decimal arithmetic with up to 28 fractional digits. Choose **Edit...**
in the Number row's Settings column, click a parameter cell, or select the row
and press F3 to edit its settings. Save stages them for the parent Save.
Currency definitions select an ISO 4217 currency (default USD), symbol or ISO-code
presentation, and 0 or 2 decimal places (default 2). Placement and separators use
the device or browser locale. Values may be entered with or without the displayed
currency marker and round with midpoints away from zero. Currency has no range settings.
Choice definitions require a comma-separated list of non-empty, distinct choices.
Choices and entered values are trimmed, matched case-insensitively, and stored
using the configured spelling. Choose **Edit...** in the Choice row's Settings
column, click its Choices or Default cell, or select it and press F3 to edit
choices and select the default in a dialog. The default may be a listed choice
or **(empty)**. Save stages changes for the parent Save.
Select **(empty)** in either value editor to clear a choice (the label is
numbered if a configured choice already uses it).
Choice pick lists, including the default selector, currently require pointer or
touch interaction; keyboard selection is not supported by the Iced pick-list control.
Workbook import retains existing definitions and their IDs in order, and appends
new workbook names as Text definitions; existing names missing from the workbook
receive their configured defaults.

Click an attribute cell to edit its value in place;
the caret appears at the clicked position. Click another cell or press Enter to save,
or press Escape to discard the current draft. Tab and Shift+Tab save and move between cells.
Empty values are valid; Text value whitespace is preserved.
Validation errors keep the editor open.
In Tree view, click a box to edit all its attributes together. The hierarchy code is
read-only. Save applies all fields atomically to both views; Cancel/Escape discards them.
Dialogs use the height their content needs, up to a maximum; overflow scrolls
while the actions remain visible.
Status feedback appears after saving or cancelling a definitions or work-package dialog.
Use **Edit > Undo** or Ctrl+Z to undo committed edits; a saved tree-view package edit is
undone as one action. While editing a cell, undo applies to its draft instead.
Successful imports clear undo history; failed imports preserve it.

Edits update the in-memory WBS, not the source workbook; workbook export is not yet available.
**Save** in the definitions editor applies changes in memory. Closing the application
or reloading the browser discards definitions and edits; successfully importing another
workbook replaces work-package values but retains definitions. Failed imports preserve
the current WBS and definitions.
The WBS owns schema and value updates. Because `tree_struct` has no safe mutable-content
API for its pinned nodes, Save rebuilds the tree without changing hierarchy codes,
preorder, or parent/child relationships.

The reusable Iced table implementation is kept in `src/ui/components/stdwidget_table.rs`.
The WBS table adapter in `src/ui/components/stdwidget_wbs_table.rs` renders WBS-specific
cells and menus using the model in `src/view/wbs_table.rs`. Pointer events and menu
coordinates are converted at the application and rendering boundaries. New Iced
components should follow the same module and port/adapter convention.

## Editing and Inserting Rows

In Grid view, click an attribute cell to begin editing it in place. The text caret follows
the clicked character position, including after horizontal or vertical scrolling. Click
another cell or press Enter to commit the draft; Escape cancels it. Tab and Shift+Tab save
and move between cells. The hierarchy-code column is read-only. Use **Edit > Undo** or
Ctrl+Z to undo the most recent committed cell edit. Undoing while a draft is active operates
on that draft instead.

Drag an actual column separator to resize Grid view; the cursor changes to a horizontal
resize indicator over the separator. The outer table border has the same column-separator
color and a slightly thicker line. Column widths remain in place when switching views or
adding attributes; a successful import resets them and a failed import preserves them.

Right-click a row to open **New parent** or **Add child**. **New parent** replaces the
selected row's position with a new empty node and makes the selected row and its
descendants children of that node; siblings remain in place. **Add child** inserts a
new empty node as the first child of the selected row. These commands are available on
the root and on non-root rows. After either action, the table and tree refresh and the
new node is selected.

New and edited values are retained in memory for the current application session. Reloading
the browser, closing the native application, or successfully importing another workbook
discards them. Failed imports leave the current workbook and edit history unchanged.
Workbook export and persistence to disk are not yet available.

## Menu Controls

These are the implemented controls; actual browser focus behavior remains unverified:

| Input | Action |
|-------|--------|
| Pointer click | Toggle a menu; switching labels closes the previous one |
| Click outside / Escape | Dismiss a menu and restore its label's focus |
| Tab / Shift+Tab | Traverse menu labels; leave the application at the ends |
| Left / Right | Move between labels with wraparound; switch an open menu |
| Enter / Space | Open a focused label or activate an enabled command |
| Down on closed label | Open its menu |
| Up / Down in menu | Highlight commands with wraparound |
| Escape / Close in About | Dismiss About and return to Help |

Disabled commands may be highlighted for discoverability but never execute.
About blocks background interaction and keeps internal Tab focus on its close control.
Browser-reserved shortcuts are left to the browser.

## Startup and Recovery

A static loading screen remains until the Iced frame notification has been processed and
the next browser animation frame occurs. An error, rejected startup, Rust panic, or a
15-second startup deadline shows recovery guidance rather than leaving permanent loading.
A failed startup cannot be hidden by a late readiness notification.

Reload to retry. If startup continues to fail, check the browser console, use an up-to-date
supported browser, and enable graphics acceleration. Required startup assets must be served
with the application. Browser frame presentation and failure paths have not been verified.

## Additional Browser Foundation Checks (Not Run)

1. Open the local URL and confirm WBS Builder, the four top labels, and an empty workspace.
2. Toggle/switch menus, click outside, and try every disabled command.
3. Use only the keyboard to visit every menu, open About, dismiss it, and Tab back to
   the surrounding browser. Confirm a visible focus indication throughout.
4. Inspect all menus and About at 640x480, 1280x720, 1920x1080, and actual 200% zoom
   with effective viewport at least 640x480; check for clipping or horizontal page scroll.
5. Block the wasm resource and reload; confirm recovery text. Repeat with unavailable graphics
   support and with startup delayed beyond 15 seconds, then restore normal settings.
6. Record exact browser versions and ten usable-shell timings per browser after assets
   are locally available. The acceptance target is at most 3 seconds on every launch.

Automated tests and a successful wasm build do not establish browser usability, rendering,
zoom, keyboard timing, contrast measurement, or performance acceptance.
