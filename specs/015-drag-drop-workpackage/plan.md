# Implementation Plan: Drag/drop of selected workpackage

**Branch**: `015-drag-drop-workpackage` | **Date**: 2026-12-25 | **Spec**: [spec.md](./spec.md)

## Summary

Add pointer and keyboard package reparenting in Grid view. Resolve stable
package IDs to rows, maintain transient drag state in the WBS table, perform
one clone-based domain reparent plus pending edit transaction, remap undo
codes, and preserve all values and stable IDs.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: Iced 0.14/iced_widget 0.14.2, `mouse_area`,
`tooltip`, existing table focus operations, `tree-struct`

**Storage**: Existing in-memory WBS plus existing native persistence

**Testing**: Domain/project/table/workspace tests, full Cargo test, WASM,
rustdoc, formatting, diff, native/browser manual drag and keyboard verification

**Target Platform**: Native Windows and WebAssembly/browser

**Project Type**: Single Rust Iced application

**Constraints**: No new schema; no structural undo; no touch; stable IDs for
source/target; no mutation during hover; one synchronous project commit

**Scale/Scope**: One table interaction, one domain operation, one project
transaction, and existing persistence adapters

## Constitution Check

Passed pre/post design:

- Rust 2024 and native/WASM compatibility retained.
- Stable IDs are strongly typed.
- Table owns transient drag state; ProjectState owns committed WBS.
- Elm-style events/outcomes and explicit Tasks remain.
- Model operation is clone-atomic; Iced state never mutates project directly.
- No new dependencies or serializer behavior.
- Focus, cancellation, validation, and edge cases receive tests.

## Project Structure

```text
specs/015-drag-drop-workpackage/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── drag-move.md
└── tasks.md

src/
├── model/work_breakdown_structure.rs
├── app/project.rs
├── app/workspace.rs
├── app/workspace/value_editor.rs
├── app/workspace/table/{actions,events}.rs
├── ui/components/stdwidget_wbs_table.rs
├── ui/components/stdwidget_wbs_table/model.rs
└── view/mod.rs
```

## Implementation Sequence

1. Domain `validate_reparent` and `reparent`, with clone-atomic code mapping.
2. Project transaction applying valid pending cell edit and move together.
3. Table-owned drag session, stable IDs, token, target and selection snapshot.
4. Pointer grip/target events and keyboard pickup/drop events.
5. Workspace modal guards, dirty state, errors, focus, and editor lifecycle.
6. Visual valid/invalid target and moving-source feedback.
7. Persistence round-trip, stale-event, cancellation, and undo-code tests.

## Complexity Tracking

No constitution violations.
