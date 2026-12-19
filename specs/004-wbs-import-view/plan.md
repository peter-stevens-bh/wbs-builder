# Implementation Plan: WBS Import and Hierarchical View

**Branch**: `004-wbs-import-view` | **Date**: 2026-12-08 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/004-wbs-import-view/spec.md`

## Summary

Add an in-memory `.xls` import flow and hierarchical work-package view to the existing Iced
WebAssembly application. The implementation will add a hierarchy-code type to `model.rs`,
parse a single worksheet in browser memory, validate the complete import atomically, and render
a dark-themed tree with package boxes and parent-child connector lines.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: Iced 0.14, wasm-bindgen, web-sys, calamine 0.40.0 for `.xls` workbook parsing

**Storage**: In memory only; no browser persistence or application backend

**Testing**: Cargo unit tests for hierarchy validation, model relationships, parsing, and view
layout helpers; wasm target build; existing startup and menu tests

**Target Platform**: Desktop browser WebAssembly

**Project Type**: Single-project browser application

**Performance Goals**: Import and validate up to 1,000 workbook rows within 30 seconds;
layout remains usable for large hierarchies through viewport scrolling

**Constraints**: Exactly one worksheet, exactly three ordered input columns, root code `1`,
no partial imports, existing menu behavior and styling preserved

**Scale/Scope**: One import flow, one in-memory work-package collection, one hierarchical view

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Gate | Result | Rationale |
|---|---|---|
| Rust 2024 and Iced remain in use | Pass | No edition or framework change |
| Model remains in `model.rs` | Pass | Hierarchy codes and work-package data are modeled in `model.rs` |
| Public identifiers use distinct strongly typed UUID-backed types | Pass | Existing `WorkPackageId` remains UUID-backed; no raw UUID identifier is introduced |
| Public classes derive from traits and use dependency injection | Pass | Work-package parsing and view logic keep traits and constructor boundaries |
| Unit tests cover all logic | Pass | Hierarchy, validation, parsing, relationships, and layout helpers require tests |
| Minimal dependencies | Pass | A dedicated workbook parser is required; no parser rewrite |
| Reproducible delivery | Pass | Existing Cargo/Trunk/Node validation plus browser smoke checks |

No unjustified constitution violation is expected.

## Project Structure

### Documentation (this feature)

```text
specs/004-wbs-import-view/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── contracts/
    └── import-ui.md
```

### Source Code (repository root)

```text
src/
├── app.rs
├── main.rs
├── model.rs
├── startup.rs
└── view.rs

index.html
web/
```

**Structure Decision**: Keep the existing single-project WebAssembly structure. Data types and
hierarchy-domain logic belong in `src/model.rs`; app import state belongs in `src/app.rs`;
Iced file/import/tree presentation belongs in `src/view.rs`; browser file reading is isolated
behind startup or dedicated browser adapter code.

## Complexity Tracking

No constitution violations require complexity justification.
