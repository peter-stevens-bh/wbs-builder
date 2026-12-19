# Implementation Plan: Common Table Component

**Branch**: `005-common-table-component` | **Date**: 2026-12-14 | **Spec**: [Common Table Component](./spec.md)

**Input**: Feature specification from `/specs/005-common-table-component/spec.md`

## Summary

Create a reusable Iced table component under `src/ui/components` that owns shared sizing, borders, separators, hit-testing, presentation, and widget lifecycle. The component will follow a port/adapter shape: generic table ports define columns, rows, render hooks, presentation, and resize messages, while `src/view/wbs_table.rs` provides the WBS adapter that maps domain values and existing application messages. Keep WBS domain types outside the reusable component and preserve all current table behavior.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: Iced 0.14, existing `iced::widget::table`

**Storage**: In-memory application state only

**Testing**: `cargo test --locked`, focused unit tests in source modules, native and browser smoke checks

**Target Platform**: Native Windows and WebAssembly

**Project Type**: Desktop and browser Rust UI application

**Performance Goals**: Preserve interactive editing and resizing; no measurable table rendering or resizing regression

**Constraints**: No behavioral changes; no new dependencies; native and WASM parity

**Scale/Scope**: One WBS table migration plus reusable widget structure for future widgets

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Baseline and targets**: Pass. Rust 2024 and native/WASM targets remain unchanged.
- **UI and architecture**: Pass. The common component belongs under `src/ui/components`; WBS-specific adapters remain in `src/view`.
- **Test-first**: Pass. Existing table tests constrain migration; new focused component tests cover centralized behavior and Iced lifecycle/state.
- **Minimal design**: Pass. The refactor extracts existing reusable presentation and hit-testing without introducing a framework or dependencies.
- **Port/adapter**: Pass. Domain types stay in WBS feature code; the common widget receives generic row and column data.

### Post-Design Gate

- **Re-evaluated**: Pass. The design keeps domain types outside shared UI code, preserves existing state ownership, and defines focused tests and validation before implementation.

## Project Structure

### Documentation

```text
specs/005-common-table-component/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── common-table.md
└── tasks.md
```

### Source Code

```text
src/
├── ui/
│   ├── mod.rs
│   └── components/
│       ├── mod.rs
│       └── stdwidget_table.rs
├── view/
│   ├── wbs_table.rs
│   └── org_chart.rs
└── model/
    └── work_breakdown_structure.rs

tests/
└── workbook_import.rs
```

**Structure Decision**: Use the existing single-project Rust application. The reusable Iced component implementation goes in `src/ui/components/stdwidget_table.rs`; WBS-specific columns, cells, row actions, and data mapping remain in `src/view/wbs_table.rs` as the adapter.

## Component Boundary

### Port

The reusable component port exposes only generic, framework-facing inputs:

- `TableColumn`: header element, width, optional minimum width, and cell renderer.
- `TableRow<Row>`: generic row value supplied through a typed row/column renderer.
- `TableOptions`: separator width, border width, hit margin, minimum width, and enabled state.
- `TableMessage`: a resize/start-resize message emitted with the affected column index.
- Presentation hooks: centralized theme-based border and separator styles, with explicit customization hooks for exceptional tables.

The port must not expose `WorkBreakdownStructure`, `WorkPackageData`, hierarchy code, attribute names, or WBS application messages.

### Adapter

The WBS adapter in `src/view/wbs_table.rs`:

- Converts preordered WBS nodes and attribute names into generic table columns and rows.
- Supplies hierarchy-code and attribute cell renderers.
- Maps active editor, selection, right-click menu, and resize interactions back to existing `Message` variants.
- Keeps hierarchy indentation and context-menu behavior feature-specific.

### Iced Widget Ownership

The custom Iced widget owns:

- Iced child-widget tree initialization and diffing.
- Layout delegation to the wrapped `iced::widget::table`.
- Component-local interaction state in Iced's widget `Tree`, rather than in the application store.
- Separator geometry, pointer hit-testing, cursor affordance, border drawing, and event capture.
- Cleanup naturally through Iced widget-tree teardown; no global resource or timer lifecycle is introduced.

External state that must persist across view switches and imports remains in `App.table.column_widths`. The adapter passes widths into the component and publishes resize changes back to the app. Draft edit state and undo history remain application concerns.

### Integration Steps

1. Create `src/ui/components/mod.rs` and `src/ui/components/stdwidget_table.rs`.
2. Move reusable separator constants, border construction, separator hit-testing, table assembly, and custom Iced wrapper mechanics into the component.
3. Define generic component configuration and extension hooks with no WBS imports.
4. Add a WBS adapter function that constructs generic columns/rows and wraps feature-specific cell elements.
5. Replace direct `iced::widget::table` assembly and `ResizableTable` ownership in `wbs_table.rs` with the component adapter.
6. Move or forward existing table tests so reusable geometry/presentation tests stay in `ui/components` and WBS adapter tests stay in `wbs_table.rs`.
7. Add focused tests for generic column/row assembly, width mismatch and empty-column behavior, separator hit-testing with scrolling, cursor interaction, border presentation, and state diff/cleanup.
8. Run the existing table/application tests unchanged as regression coverage.
9. Run formatting, tests, WASM check, Clippy, Trunk build, and native/browser smoke checks.

## Lifecycle and Test Plan

- Initialization: component state is created by Iced with an empty or default widget `Tree`.
- Updates: generic configuration changes are diffed and child widgets are updated without recreating WBS/application state.
- Resize interaction: pointer-down resolves one configured separator and publishes a typed column index; subsequent width updates come back through app state.
- Teardown: Iced removes the widget tree and component-local state; no resource leak or explicit cleanup owner is required.
- Test points: pure geometry functions, component state transitions, generic assembly, WBS adapter mapping, and existing editing/resizing/menu regression tests.

## Complexity Tracking

No constitution violations are expected. Any extraction that adds abstraction beyond the existing Iced table wrapper must be justified against simpler alternatives during implementation.
