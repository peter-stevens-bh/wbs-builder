# Feature 016 Human-Review Handoff

## Status

Feature 016 implementation includes the merged feature 017 row-click coordination refactor.
**Code review was approved by the user on 2026-12-25. Strict Clippy failed.**
The file-by-file detail below was expanded after that approval. The user
explicitly approved completing feature 016 with the unrelated strict-Clippy
failures recorded as an exception; Clippy is not represented as passing.

On 2026-12-25, the user reported that manual testing passed on all platforms.
The user did not specify individual scenarios or platform names; this report
was not independently witnessed.

The handoff is based on the current `016-click-row-selects` branch diff against `master`.
The completion evidence update is documentation-only.

## Diff scope

The implementation handoff comparison spanned from `master` at
`5867b01ce19a5ab56135811e0128e4f437a284ef` to branch HEAD at
`2420ef9e96e943e1f98358a824f21aad784a9969` and contained nine tracked files.
No PR was used for this handoff. Inspect the branch diff with:

```powershell
git --no-pager diff master...HEAD
```

To inspect all branch changes against master, use:

```powershell
git --no-pager diff master
```

## Implementation changes

The excerpts below show the resulting code, not a complete diff. Use the
commands above for all additions and removals.

### [src/app/workspace/table/events.rs](../src/app/workspace/table/events.rs)

- [update_table_view](../src/app/workspace/table/events.rs#L13) blocks table
  events while an import is reading and delegates `SelectRow` with its package,
  clicked attribute and focus intent to the workspace coordinator.
- [select_table_row](../src/app/workspace/table/events.rs#L107) checks whether
  the click changes the active draft's row or attribute. It commits before
  changing selection; if validation fails, it returns focus to the existing
  editor and leaves the selection unchanged:

  ```rust
  if current.is_some() && changes_cell && !self.commit_attribute() {
      return iced::widget::operation::focus(crate::ui::ATTRIBUTE_EDITOR_INPUT_ID);
  }
  self.table.selected = Some(code.clone());
  ```

- When focus is requested, the coordinator searches after the clicked
  attribute, or from the first attribute for a hierarchy click, skipping hidden
  and Date attributes. It focuses the cell without opening an inline editor.
  Modal guarding and the existing edit, menu, resize and drag routes remain.

### [src/ui/components/stdwidget_wbs_table.rs](../src/ui/components/stdwidget_wbs_table.rs)

- [SelectRow event](../src/ui/components/stdwidget_wbs_table.rs#L487) and
  [outcome](../src/ui/components/stdwidget_wbs_table.rs#L546) carry
  `package_id`, `clicked_attribute_id` and `focus_after`.
- [Hierarchy clicks](../src/ui/components/stdwidget_wbs_table.rs#L775) send no
  attribute ID and request focus. [Date clicks](../src/ui/components/stdwidget_wbs_table.rs#L1046)
  send their attribute ID and request focus to the right.
- [Choice open](../src/ui/components/stdwidget_wbs_table.rs#L1059) maps
  `Opened` to row selection and still maps `Selected(value)` to
  `ChooseAttribute`. Choice and Yes/No presses select without requesting a
  separate focus-only edit. Right-click continues to open the row menu.

### [src/ui/components/stdwidget_choice.rs](../src/ui/components/stdwidget_choice.rs)

- [Event](../src/ui/components/stdwidget_choice.rs#L18) adds `Opened` alongside
  `Selected(String)`.
- [view_with_open](../src/ui/components/stdwidget_choice.rs#L65) opts into
  [the pick-list `on_open` callback](../src/ui/components/stdwidget_choice.rs#L120).
  Existing `view` does not opt in; option construction and value selection
  remain shared.

### [src/ui/components/stdwidget_choice_settings.rs](../src/ui/components/stdwidget_choice_settings.rs)

- [Maps](../src/ui/components/stdwidget_choice_settings.rs#L159) the new
  shared `Opened` event to its own event and [returns `Outcome::None`](../src/ui/components/stdwidget_choice_settings.rs#L117)
  for it; opening the selector does not change settings.

### [src/ui/components/stdwidget_value_editor.rs](../src/ui/components/stdwidget_value_editor.rs)

- Adds `ChoiceOpened`, [maps](../src/ui/components/stdwidget_value_editor.rs#L440)
  the shared event to it and [returns `Outcome::Unchanged`](../src/ui/components/stdwidget_value_editor.rs#L178).
  Selecting an option remains a separate value-change event.

## Tests

- [src/app/tests.rs](../src/app/tests.rs#L2281) adds scenarios asserting:
  - hierarchy/read-only selection requests focus without opening a draft;
  - control selection and the choice-open selection event select a row without
    creating another editor;
  - invalid drafts block selection changes across rows and between attributes
    on the same row, retaining the editor and requesting focus;
  - no visible attributes produces selection without a focus task;
  - an active import blocks the selection route.

  These tests dispatch table events directly; they do not themselves exercise
  a physical mouse click or prove that a pick-list opens.

## Documentation and artifacts

- [featurespecs/016-click-row-selects.md](./016-click-row-selects.md)
  - **Changed:** Added the approved feature 016 brief with scope, ten acceptance criteria, reuse route, and approval record.
  - **Preserved:** The artifact records existing table, selection, editor, focus, validation, menu, drag, and guard behavior without changing runtime code.
- [featurespecs/017-row-click-coordination.md](./017-row-click-coordination.md)
  - **Changed:** Added the merged refactor brief documenting clicked-column context, atomic draft coordination for same-row and cross-row clicks, choice-open routing, active-import guarding, and completion checks.
  - **Preserved:** The brief explicitly retains text/number/currency editing, toggles, committed choices, menus, drag, resize, modal behavior, final-row Enter, and invalid-draft focus behavior as surrounding scope.
- [featurespecs/016-review-summary.md](./016-review-summary.md)
  - **Changed:** Updated this human-review handoff for the completed feature 016 branch plus merged refactor 017, grouped all changed files with relative links, and recorded the current diff and checks.
  - **Preserved:** This file remains documentation only and does not alter implementation or test behavior.

## Automated checks completed

- `cargo test --bin wbs-builder` — 312 tests passed, 0 failed.
- `cargo check --target wasm32-unknown-unknown --bin wbs-builder` — passed for WASM.
- `cargo fmt --all -- --check` — passed.
- `git diff master...HEAD --check` — passed.

## Additional readiness check

- `CARGO_INCREMENTAL=0 cargo clippy --bin wbs-builder --tests -- -D warnings`
  — failed on 2026-12-25: seven `needless_return` diagnostics in
  `src/model/attribute_definition.rs` and `single_element_loop` and
  `needless_update` diagnostics in `src/model/attribute_definition/text.rs`.
  These files are outside the feature diff.

## Completion exception and disposition

- Strict Clippy did not pass. On 2026-12-25, the user explicitly approved
  treating the reported failures in unrelated model files as an exception to
  feature 016 completion. The failures remain visible above and are not claimed
  as passing checks.
- The user reported manual testing passed on all platforms, approved code
  review, and explicitly approved completion and merge on 2026-12-25.
