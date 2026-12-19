# Implementation Plan: VS Code-Style Application Styling

**Branch**: `003-vscode-style` | **Date**: 2026-12-08 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/003-vscode-style/spec.md`

## Summary

Apply a cohesive VS Code-inspired dark visual theme across the Iced application shell, menus,
dialogs, loading state, and recovery state. Preserve all existing state-machine behavior and
keyboard interactions while replacing the current light presentation with reusable palette,
surface, typography, focus, and disabled-state styling.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: Iced 0.14, WebAssembly tooling, existing `web/bootstrap.js`

**Storage**: N/A - presentation-only feature with no application data persistence

**Testing**: Cargo unit tests, Node.js startup-controller tests, Rust formatting/check/clippy,
Trunk release build, and manual browser validation

**Target Platform**: Desktop browser WebAssembly application

**Project Type**: Web application, Iced UI

**Performance Goals**: Initial usable shell within the existing 3-second launch target;
style changes must not introduce layout shifts or interaction delay

**Constraints**: Preserve existing menu and startup behavior; no external assets or services;
maintain visible focus and no horizontal page scrolling at 640px effective width

**Scale/Scope**: One application shell, four menu labels, existing menu items, About dialog,
loading screen, and recovery screen

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Gate | Result | Rationale |
|---|---|---|
| Rust 2024 and Iced remain in use | Pass | No edition or UI framework change |
| Public identifiers remain strongly typed UUID-backed types | Pass | No model or trait identifiers change |
| Model remains in `model.rs` | Pass | Styling stays in view, HTML, and startup assets |
| Dependency injection and trait contracts remain intact | Pass | No public service or entity contract changes |
| Logic has unit tests | Pass | Existing menu/state tests remain; focused pure style tests may be added where practical |
| Minimal and maintainable design | Pass | Reuse a single theme/palette and existing style helper patterns |
| Reproducible validation | Pass | Use existing Cargo, Node, and Trunk commands |

No constitution violation is expected. The change is presentation-only and does not introduce
dependencies, persistence, APIs, or entity identifiers.

## Project Structure

### Documentation (this feature)

```text
specs/003-vscode-style/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── tasks.md             # Created by /speckit-tasks, not /speckit-plan
```

### Source Code (repository root)

```text
src/
├── app.rs
├── main.rs
├── model.rs
├── startup.rs
└── view.rs

web/
└── bootstrap.{js,test.js}

index.html
```

**Structure Decision**: Keep the existing single-project WebAssembly structure. Styling
changes belong in `src/view.rs` and `src/main.rs`; loading/recovery presentation belongs in
`index.html`; startup status behavior remains in `web/bootstrap.js` with no behavior changes.

## Complexity Tracking

No constitution violations require complexity justification.
