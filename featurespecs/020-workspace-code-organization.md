# 020 - Refactor

execute the following plan:

1. **Extract chart coordination** from `table/actions.rs` into a workspace chart module. Keep chart rendering and its separate menu where they are.
2. **Extract shared movement logic** into a workspace movement module used by both Tree and Grid.
3. **Keep Grid-specific behavior**—row menus, resizing and cell interactions—under the workspace table module. Keep project transactions in the project layer.
4. **Preserve current state and routing initially.** Selection and drag state are currently shared through the table; moving their ownership is a separate, larger refactor, not a prerequisite for organizing the files.
5. **Verify after each step:** chart and Grid menus, moves, editing, focus, cancellation, undo and persistence; finish with native and WebAssembly checks.

## Completion

Status: Complete.

- Chart coordination and shared movement are separate workspace modules. Grid
  actions remain under the table module; project transactions remain in the
  project layer. Selection and drag state retain their existing ownership.
- Automated verification passed: formatting, `cargo test --locked` (488
  tests), native and WebAssembly checks, `cargo clippy --locked --all-targets`,
  browser bootstrap tests (15 tests), and the Trunk release build. Existing
  compiler and Clippy warnings remain.
- Manual UI verification: complete, as reported by the user. Individual
  platforms and scenarios were not specified.
