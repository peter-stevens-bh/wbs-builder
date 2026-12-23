# Implementation Plan: initial-empty-attributes-draft

**Branch**: `006-initial-empty-attributes-draft` | **Date**: 2026-12-19

**Input**: Approved [specification](./spec.md), [UX specification](./ux.md), and
[architecture](./architecture.md)

## Summary

Preserve the existing Iced 0.14 definitions-editor boundary. When its fresh
draft is constructed from zero saved definitions, it will contain exactly one
unsaved Text row with an empty name and no type-level default. The workspace
will return a Task that focuses that row's name input after the modal state is
installed. Existing saved definitions continue to use the current generic
first-focus path without an automatic row. Save and Cancel continue to commit
or discard the whole draft respectively.

No model, dependency, or component-tree redesign is required.

## Technical Context

- Language: Rust 2024
- UI: Iced 0.14 with `Task`, explicit `.map(...)`, and Elm-style local updates
- Platforms: native Windows and WebAssembly/browser
- Persistence: in-memory `ProjectState::definitions`, existing Apply/Edit
  history flow
- Scope: draft construction, validation focus, modal open/close Task routing
- New dependencies: none
- Async work: none for this feature

## Architecture Gate

- **State ownership**: Pass. `definitions_editor::State` owns draft rows and
  validation; `WorkspaceState` owns modal orchestration; `ProjectState` owns
  saved definitions.
- **Explicit routing**: Pass. Existing view/workspace/editor mappings remain
  typed; no implicit bubbling or global bus is introduced.
- **Task preservation**: Pass. Opening, invalid-Save, and close focus Tasks are
  explicitly returned or chained.
- **Save/Cancel safety**: Pass. The automatic row remains `id: None` until a
  valid Save; Cancel drops only the draft.
- **Accessibility**: Design pass; platform verification remains required.
  Keyboard focus and modal behavior are testable, while screen-reader behavior
  is not claimed without manual verification.
- **Minimality**: Pass. No new component, persistence layer, subscription, or
  dependency is needed.

## Implementation Shape

1. Add one private constructor for a new empty Text `DraftRow`.
2. Reuse it for `Event::Insert` and during editor construction only when saved
   definitions are empty.
3. Expose the constructor's initial focus decision without exposing private
   rows.
4. In both modal-open paths, choose direct `definition_input_id(0)` focus for
   the automatic row or retain existing `focus_first` behavior otherwise.
5. On invalid-name Save, preserve the existing `Outcome::FocusName` route and
   ensure the task focuses the first invalid row before collecting blurs.
6. Retain existing valid Save and Cancel outcomes and draft disposal.
7. Add stable opener IDs/focus return only as needed to turn the existing shell
   `Edit` fallback into an actual Iced focus restoration.

See [architecture.md](./architecture.md) for state tables, exact flows, and
risks.

## Test Plan

- Component tests: one-row construction, non-empty construction, empty Text default,
  untouched validation, blur, invalid Save, valid Save, Cancel, reopen, and
  normal Insert.
- Application tests: both opening routes, Task return/mapping, modal blocking,
  Save/Cancel/Escape, focus restoration, existing-project no-extra-row, and
  draft-to-project commit boundary.
- Full checks: `cargo fmt --check`, `cargo check`, targeted tests, `cargo test`,
  native and WASM checks.
- Manual: native/browser keyboard, focus visibility, scrolling, no background
  event leakage, and screen-reader checks from `ux.md`.

## Out of Scope

- Auto-naming or auto-saving
- New type defaults
- Refactoring the table or type-settings editors
- New async services, repositories, bindings, or state stores
- Task generation in this phase

## Decision

The recommended architecture is complete and ready for architecture approval.
After that approval, task generation and implementation can proceed. The
smallest implementation stays inside the existing definitions editor and
workspace coordinator.
