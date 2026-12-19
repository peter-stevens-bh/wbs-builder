# Implementation Plan: WebAssembly Application Foundation

**Branch**: `master` | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/002-wasm-app-foundation/spec.md`

**Status**: Source implementation and automated/build validation complete. The owner resolved
the prior compile blocker, approved strongly typed WorkPackage relationship IDs under
constitution 1.1.0, and explicitly requested skipping browser validation. See
[execution results](quickstart.md#execution-results-2026-12-08) for remaining acceptance limits.

## Summary

Extend the Rust binary into an Iced browser application with a responsive light shell,
empty workspace, File/Edit/View/Help menus, disabled future commands, and working About.
Use Trunk for local serving and static distribution. Preserve domain types and separate
testable interaction state from rendering. No application code changes in this planning phase.

## Technical Context

**Language/Version**: Rust 2024; installed compiler and Cargo 1.99.1. Retain edition and
toolchain support; verify selected dependencies against the existing compiler.

**Primary Dependencies**: Iced 0.14 stable line with WebGL and embedded font support;
Trunk 0.22.2 as a pinned contributor tool; wasm-bindgen/web-sys for the browser startup bridge.
Preserve existing serde, strong_id, and uuid dependencies.

**Storage**: None; no persistence or backend.

**Testing**: Native unit tests, wasm compilation, formatting/linting, dependency-free
JavaScript bootstrap tests, and real-browser acceptance checks.

**Target Platform**: `wasm32-unknown-unknown`; latest stable desktop Edge, Chrome, Firefox.
Record exact tested versions during implementation.

**Project Type**: Single-package browser application.

**Performance Goals**: Usable shell within 3 seconds after resources are locally available
on all 10 measured launches per browser; keyboard tour under 60 seconds.

**Constraints**: Minimum effective viewport 640 by 480; 200% zoom coverage; enabled text
contrast at least 4.5:1; no account, native installation, backend, or external data service.

**Scale/Scope**: One shell, four menus, six disabled commands, one About command.
No domain editor, persistence, theme picker, offline installation, or deployment automation.

**Observed Baseline (planning history)**:

- The existing binary prints Hello World and imports `src/model.rs`.
- `cargo test --locked` fails with E0425: `C4Picture` is undefined in the `CFour` trait,
  while `CFourPicture` is defined. The model contains existing uncommitted user changes.
  Leave those edits intact; obtain owner resolution or authorization for the correction
  before implementation can claim passing validation. Do not hide the model module.
- Native and wasm targets are installed; Trunk is not on PATH.
- `specs` and `.specify` are ignored: planning artifacts persist locally, not in Git.
  Do not change ignore rules as part of this plan.
- Setup reports feature identifier `002-wasm-app-foundation`; the actual Git branch is
  `master`. No branch hook is configured and no branch was created.

**Implementation update**: The owner corrected `C4Picture` before implementation resumed.
Native tests now pass. The approved WorkPackage ID contract changes are applied; other
domain behavior is preserved. The owner's browser-validation waiver supersedes browser
proof gates below, without converting them into passing acceptance checks.

## Constitution Check

*Reviewed before research and again after Phase 1 design.*

| Principle | Design result |
|-----------|---------------|
| Rust 2024 and WebAssembly | Pass: retain edition; ship wasm and required static host/loader. |
| Iced UI | Pass: shell, menus, focus styling, and About are Iced-rendered. |
| Trait-based public classes and dependency injection | Pass: add only crate-private concrete application types; inject readiness notification into the application constructor as a callback. No new public service hierarchy. |
| Model in model.rs | Pass: domain types and added shell-state value types stay in `src/model.rs`. |
| Commits should not exceed 200 lines | Planned: split implementation into coherent commits below this limit; this workflow creates no commits. |
| Test-first and unit-tested logic | Planned: transition/guard tests precede behavior; add focused bootstrap-logic tests. |
| Minimal and reproducible delivery | Pass: one package, no third-party menu library, documented locked builds and smoke checks. |
| Preserve behavior and pass validation | Historical E0425 resolved by owner; automated tests and native/wasm build checks pass. Browser verification explicitly skipped. |

Post-design review requires no constitutional exception. Browser loader code is limited to
loading/status/error presentation; application UI and behavior remain in wasm.
Design approval is not renderer or keyboard validation.

## Project Structure

### Documentation (this feature)

```text
specs\002-wasm-app-foundation\
  spec.md
  plan.md
  research.md
  data-model.md
  quickstart.md
  contracts\shell.md
  checklists\requirements.md
```

The next workflow creates `tasks.md`, not this phase.

### Source Code (repository root)

```text
Cargo.toml               dependencies and browser features
Cargo.lock               reviewed resolution
Trunk.toml               local address and output configuration
index.html               static loading/error host and Trunk entry
web\bootstrap.js         watchdog and browser failure listeners
web\bootstrap.test.js    focused dependency-free host-logic tests
src\main.rs              composition root and Iced entry
src\model.rs             existing domain and added shell-state types
src\app.rs               pure transitions and unit tests
src\view.rs              layout, menus, About, keyboard/focus adapters
src\startup.rs           wasm bridge and post-render readiness
README.md                setup, commands, support, keyboard guide
```

**Structure Decision**: Extend the binary in place. No workspace split, backend, database,
DI container, or domain refactor. Use one reducer and ordinary Iced widget composition.

## Phase 0: Research

See [research.md](research.md). Selected Iced 0.14 and Trunk based on upstream examples.
Main integration risks are asynchronous renderer boot, actual widget/browser focus, and
UUID wasm compatibility. These require implementation verification, not speculative fallbacks.

## Phase 1: Design

- [data-model.md](data-model.md) defines state, invariants, transitions, and effects.
- [contracts/shell.md](contracts/shell.md) defines UI, keyboard, and browser-host contracts.
- [quickstart.md](quickstart.md) defines intended validation commands and acceptance evidence.
- The first implementation slice proves wasm rendering, actual widget focus, Tab exit to
  browser chrome, and post-render readiness before expanding the menu implementation.
- Prefer a top row and layered panels with input-blocking backdrops. If standard widgets
  cannot satisfy keyboard focus, implement only the needed Iced advanced widget behavior.
  Do not substitute DOM menus or relax keyboard requirements without approval.
- Notify readiness only after verified frame presentation. Canvas creation or an initial
  update/view call is not sufficient. Show actionable errors for resource, graphics, panic,
  and startup-timeout failures.
- Keep all state types in the existing model module and preserve user-owned domain edits.
- Measure all success criteria in browsers; unit tests alone cannot establish readiness.

## Delivery Gates

1. Resolve the pre-existing compile blocker with the owner, preserving their changes.
2. Verify the small browser/focus/readiness slice on supported browsers.
3. Implement test-first state transitions, guarded commands, full keyboard flow, and layout.
4. Pass native tests and wasm compilation; identify baseline warnings separately.
5. Execute measured browser acceptance checks and document results and versions.
6. Deliver reproducible build/run instructions and static output. Keep planning artifacts
   local unless the user requests changing version-control treatment.

## Complexity Tracking

No constitutional exceptions or extra architectural layers are proposed.
