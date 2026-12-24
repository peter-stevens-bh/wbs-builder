# Implementation Plan: Open a new WBS

**Branch**: `011-open-new-wbs` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

## Summary

Enable File > New by reusing the existing Save/Don't Save/Cancel protection and
Save completion pipeline, then atomically install a new unnamed project with one
hierarchy-1 root package, no definitions, no file association, and dirty state.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: Existing Iced 0.14, native-file Tasks, `tree-struct`,
and domain `WorkBreakdownStructure`

**Storage**: In-memory `ProjectState`; New does not write a file

**Testing**: Focused state/model/application tests, `cargo test`,
WASM check, rustdoc, formatting, and manual native/browser verification

**Target Platform**: Native Windows and WebAssembly/browser

**Project Type**: Single Rust Iced application

**Performance Goals**: New and atomic reset complete within one update; no
additional asynchronous work beyond an existing Save

**Constraints**: No new persistence schema; no hard-coded package ID; Blob
handoff is not verified Save; preserve display/view preferences

**Scale/Scope**: One new command, one domain constructor, one replacement
intent extension, prompt reuse, and workspace reset

## Constitution Check

Pre/post-design gate: passed.

- Reuses Rust 2024 and native/WASM Iced patterns.
- Keeps domain construction in `src/model`.
- Uses typed UUID generation through existing `WorkPackageData::new`.
- Adds no dependency or serializer.
- Uses one atomic workspace update and explicit Tasks/messages.
- Adds test-first coverage for state, validation, and integration.
- No public contract or migration is introduced.

## Project Structure

```text
specs/011-open-new-wbs/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── new-workflow.md
└── tasks.md

src/
├── app/
│   ├── project.rs
│   ├── tests.rs
│   └── workspace/
│       ├── mod.rs
│       └── native_file.rs
├── model/
│   └── work_breakdown_structure.rs
├── ui/
│   └── mod.rs
└── view.rs
```

## Phase 0: Research

See [research.md](./research.md). No unresolved unknowns remain.

## Phase 1: Design

See [data-model.md](./data-model.md),
[contracts/new-workflow.md](./contracts/new-workflow.md), and
[quickstart.md](./quickstart.md).

## Implementation Sequence

1. Add failing `ProjectState::new_untitled` and root-content tests.
2. Extend native-file pending intent from Close-only state to
   `Close | New`, keeping request IDs and save-completion guards unchanged.
3. Enable `CommandId::New` and route New through workspace/modal guards.
4. Reuse Save/Don't Save/Cancel and discard confirmation, with New-specific
   first-prompt title and existing discard wording.
5. Add one atomic workspace `install_new` path and mark its native-file state
   dirty and unassociated.
6. Add focus, view-reset, accessibility, and regression tests.

## Complexity Tracking

No violations.
