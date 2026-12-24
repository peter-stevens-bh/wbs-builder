# Implementation Plan: File Close

**Branch**: `010-file-close` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

## Summary

Add File > Close as an extension of the existing native-file state machine.
Reuse Save/Save As completions, add a two-step dirty/discard prompt sequence,
and clear the complete workspace through one atomic reset only after a verified
save, confirmed discard, or clean close.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: Existing Iced 0.14, native-file state and Tasks,
`rfd`, and browser save bridge

**Storage**: Existing in-memory `ProjectState` and platform file association

**Testing**: Focused state/workspace tests, `cargo test`, WASM check, Node
browser bridge tests, formatting, rustdoc, and manual native/browser scenarios

**Target Platform**: Native Windows and WebAssembly/browser

**Project Type**: Single Rust Iced application

**Performance Goals**: Close prompts and reset remain immediate; save work uses
the existing asynchronous platform Tasks

**Constraints**: No new persistence format; no data clearing on cancellation,
failure, stale completion, or browser Blob handoff; preserve current Save,
Open, Import, and window-close behavior

**Scale/Scope**: One command, one Close state extension, two modal prompts, and
one workspace reset boundary

## Constitution Check

Pre-design gate: passed.

- Reuses Rust 2024, Iced, and both supported targets.
- Keeps model/domain state independent of UI and infrastructure.
- Uses existing typed IDs and file association types unchanged.
- Uses test-first state transitions and application routing tests.
- Adds no dependency or new persistence contract.
- Uses one atomic workspace reset and explicit Task/message mapping.
- Splits state, view, and tests under existing files without speculative
  abstractions.

No constitution violation requires justification.

## Project Structure

### Documentation

```text
specs/010-file-close/
├── abstract.md
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── close-workflow.md
└── tasks.md
```

### Source Code

```text
src/
├── app/
│   ├── project.rs
│   ├── tests.rs
│   └── workspace/
│       ├── mod.rs
│       └── native_file.rs
├── ui/
│   ├── mod.rs
│   └── components/
│       └── stdwidget_menu_bar/
└── view.rs
```

**Structure Decision**: Extend the existing workspace-owned native-file state
machine. `ProjectState` only answers whether content exists; workspace owns the
atomic reset of project, file association, editors, selection, and table state.

## Phase 0: Research

See [research.md](./research.md). No product or technical unknowns remain.

## Phase 1: Design

See [data-model.md](./data-model.md),
[contracts/close-workflow.md](./contracts/close-workflow.md), and
[quickstart.md](./quickstart.md).

Post-design Constitution Check: passed.

## Implementation Sequence

1. Add failing state-machine tests for empty, clean, dirty, discard, verified
   save, failed/cancelled save, Blob handoff, and stale completion.
2. Add Close prompt states and pending-close-after-save to
   `src/app/workspace/native_file.rs`.
3. Add content detection and atomic reset helpers in `ProjectState` and
   `WorkspaceState`.
4. Add `CommandId::Close`, menu routing, prompt views, initial focus, Escape,
   and File-menu focus restoration.
5. Add workspace integration tests for reset completeness, invalid draft
   blocking, modal isolation, and unchanged Open/Save/Import behavior.
6. Run automated checks and record manual native/browser scenarios.

## Complexity Tracking

No violations.
