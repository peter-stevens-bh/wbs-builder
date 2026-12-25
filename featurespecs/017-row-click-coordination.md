# 017 Row click coordination

## Outcome

Correct the architecture of feature 016 so any table-cell click is coordinated
atomically through one typed row/cell-selection path.

## Required corrections

1. Carry clicked-column context in the row-click event so hierarchy/Date
   clicks focus the nearest visible editable cell to the right.
2. Validate/commit the active inline draft before changing selection or focus,
   including clicks on another cell in the same row.
3. Route choice opening through the same coordinator before the pick-list
   captures the press.
4. Apply the active workbook-import guard consistently to table click/edit
   routes.

## Preserved behavior

- Successful text/number/currency click behavior.
- Yes/No toggle and committed choice behavior.
- Existing row menu, drag, resize, modal, and final-row Enter behavior.
- Invalid drafts remain visible and focused on failure.

## Route

Lightweight architectural refactor. No Spec Kit artifacts. Base branch:
`016-click-row-selects`; completion merges into 016 before final feature 016
completion.

## Completion

- Added semantic clicked-cell context to row selection.
- Hierarchy and Date targets find the next visible non-Date attribute to the
  right.
- Same-row and cross-row draft changes validate before focus/selection.
- Choice open emits through the same coordinator.
- Active import rejects table click/edit routing.
- Focused click tests and full `cargo test --bin wbs-builder` passed.
- WASM, formatting, and diff checks passed.
