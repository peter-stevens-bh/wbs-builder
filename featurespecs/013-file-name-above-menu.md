#013- filename-above-menu

##User Story
As a user I want to see the name of the WBS in the top bar of the application, so that I know its name

## Acceptance critera
1. Only show the name
2. When the WBS is new, the the name is "Unsaved"
3. Otherwise, so when it is either opened or save, it should show the name, excluding extension


## Examples
1. Say the path is "C:/Documents/mywbs.json, then it would show as "mywbs"
# 013 File name above menu bar

## Approved scope

- Show a read-only document-name line centered immediately above the existing
  menu row.
- Active unassociated WBS: `Unsaved`.
- Active associated WBS: filename basename without the final extension.
- No active WBS: show no document-name line.
- No dirty marker for associated files.
- Cancelled, failed, stale, and unverified browser saves preserve the previous
  name.
- Preserve menu, keyboard, dragging, window controls, native title, and browser
  tab title.

## Acceptance criteria

1. A new/imported active WBS shows `Unsaved`.
2. Opening `C:/Documents/mywbs.json` shows `mywbs`.
3. A verified save as `quarter.v2.yaml` shows `quarter.v2`.
4. Editing an associated WBS keeps the same name without `*`.
5. Failed/cancelled/unverified operations preserve the previous display.
6. Startup or Close with no active WBS shows no document-name line.
7. The line is centered above the menu, remains readable at supported widths,
   is non-clickable, and adds no keyboard tab stop.

Route: lightweight UI presentation using existing native-file state.

## UX and architecture

- Add a 24 px centered read-only row immediately above the existing menu row.
- Omit the row when no active `ProjectState.wbs` exists.
- Use `Unsaved` for an active unassociated WBS.
- Use the verified association basename without only the final extension.
- Preserve the existing name when edits, failed/cancelled save, or Blob handoff
  occur; no dirty marker is displayed.
- Long names are single-line clipped and expose the full value on pointer hover.
- The row adds no tab stop or event and preserves existing menu, drag, window,
  native-title, browser-title, and keyboard behavior.

## Completion

Automated verification passed:

- 124 library, 270 binary, and 2 integration tests.
- Native and WASM checks.
- Rustdoc, formatting, diff checks, and Clippy baseline.

Human review approved on 2026-12-24. Manual visual verification passed on
2026-12-24.

Status: Complete.