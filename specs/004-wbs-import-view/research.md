# Phase 0 Research: WBS Import and Hierarchical View

## Decision: Use calamine for legacy `.xls` parsing

**Decision**: Use calamine 0.40.0, a maintained Rust workbook library that supports legacy
Excel `.xls` bytes and is compatible with the project's Rust 1.99 toolchain. Validate it
against the wasm target before final dependency lock.

**Rationale**: The source format is binary BIFF data used by `.xls`; rewriting a workbook
parser would duplicate complex format handling and exceed the feature's scope.

**Alternatives considered**:
- JS Excel library with JavaScript interop: rejected because it adds runtime JavaScript
  dependencies and splits parsing behavior across the Rust and browser layers.
- Accept `.xlsx` only: rejected because the specification explicitly requires `.xls`.
- Preload or server-side workbook parsing: rejected because the application is a static
  WebAssembly application without an application backend.

## Decision: Read browser files into Rust bytes

**Decision**: Add a browser file-input adapter that reads the selected `.xls` file as an
`ArrayBuffer`, copies it into Rust byte data, and sends a single import message containing
those bytes or a clear read error.

**Rationale**: This keeps workbook parsing and validation in Rust and ensures no partial
model state is committed until validation succeeds.

**Alternatives considered**:
- Decode the file by JS and pass cells as strings: rejected because workbook format and
  worksheet validation are best handled together in the Rust parser.
- Upload the file to a server: rejected because no backend is permitted by the project baseline.

## Decision: Validate the complete hierarchy before committing

**Decision**: Parse all rows into candidates, validate worksheet count and columns, hierarchy
syntax and uniqueness, root code `1`, and every parent code before replacing the in-memory
model collection.

**Rationale**: Atomic validation satisfies the no-partial-import requirement and keeps invalid
workbooks out of the existing view.

**Alternatives considered**:
- Incremental commit while rows parse: rejected because later validation failures could leave
  a partial import visible.
- Infer missing parents or reorder rows: rejected because the specification requires each
  hierarchy level to exist and hierarchy code to determine relationships.

## Decision: Render a scrollable tree in Iced

**Decision**: Build an ordered hierarchy from the validated work-package collection and render
root-first package boxes with child indentation or columns and visible connector lines.

**Rationale**: A scrollable Iced layout supports large hierarchies without clipping and keeps
the view in the existing Rust UI stack.

**Alternatives considered**:
- A simple flat list: rejected because it does not satisfy hierarchical display.
- A canvas-only custom renderer: rejected for the first implementation because Iced widgets
  provide more maintainable text, focus, and scrolling behavior.

## Dependency verification

Calamine 0.40.0 is selected. It has a Rust-version floor of 1.89 and the default feature set
is sufficient for workbook reading. The implementation must still compile for
`wasm32-unknown-unknown` and add a lockfile dependency only after the wasm build passes.
