---
name: rust-iced-undo-redo
description: design, implement, review, or refactor multi-level undo and redo in rust applications, especially iced 0.14 applications with nested widgets and elm-style message routing. use for command history, grouped edits, hierarchical routing, undo bugs, redo invalidation, and tests.
---
# Rust / Iced undo-redo engineering

Apply the following conventions when designing or refactoring undo/redo. Produce concrete Rust code or targeted diffs when project code is supplied, not just architectural advice.

## Architecture
1. Keep document/domain state separate from transient UI state (hover, focus, selection highlight unless selection is a domain action).
2. Prefer a typed `enum EditCommand` with variants carrying stable object IDs and required before/after data. Use `Box<dyn Command>` only when commands must be extended independently across crates or plugins. Never store references to ephemeral widget instances in history.
3. Keep one history per document by default, owned by the document/application coordinator. Route nested widget intent upward as messages; child widgets must not independently mutate undoable document state.
4. Implement `execute`, `undo`, `redo` with explicit error semantics. Do not push a failed operation. If operations can partially mutate before failure, validate first or provide rollback/transaction guarantees.
5. Maintain `undo: Vec<EditCommand>` and `redo: Vec<EditCommand>`. A successful new user edit clears redo. Undo moves an entry from undo to redo only after successful reversal; redo moves it back only after successful replay. Failed undo/redo must preserve history and document consistency.
6. Use composite commands for a single logical action spanning multiple objects or widgets. Execute children in order and undo in reverse order. Make composite execution atomic or roll back previously applied children on failure.
7. Keep history bounded by a configurable entry count and, when payloads are large, approximate byte budget. Do not silently discard recent entries.
8. For commands that use external state, time, randomness, generated IDs, or async I/O, capture deterministic results in the command. Do not assume replaying a side effect is safe. Treat external side effects separately from document edits.

## Iced 0.14 integration
- Child widgets emit domain intent, e.g. `Message::Document(DocumentMessage::Edit(EditCommand))`, rather than owning history.
- The root `update` handler dispatches `Edit`, `Undo`, `Redo` to the active document's coordinator. Return an appropriate `Task<Message>` for UI work; never represent undoable state solely in a widget's view-local state.
- Avoid borrowing model and history through the same mutable reference: structure document state and history as distinct fields, or use a coordinator method that safely splits mutable borrows.
- Ensure keyboard shortcuts, toolbar buttons, and context menus all call the same dispatch path. Scope undo to the active document, not whichever widget last received a keystroke.
- For text editing, distinguish widget-native text undo from application-level domain undo; define explicit ownership to avoid double undo.

## Implementation workflow
1. Identify undoable domain mutations and their authoritative state owner; map child messages to domain commands.
2. Decide whether commands store inverse deltas or before/after snapshots; prefer deltas for large models, snapshots for small bounded objects.
3. Implement typed commands, reversible apply/revert, coordinator, and optional composite transaction.
4. Integrate into Iced `update`, including enabled/disabled undo-redo UI state.
5. Add tests for invariants listed below; run `cargo fmt`, `cargo clippy`, and `cargo test` if a Rust project is available.
6. Report API assumptions and any untested integration points. Do not invent Iced APIs when version-specific signatures are uncertain; consult project dependencies or current official docs as necessary.

## Required tests
- Multiple edits, multiple undos, multiple redos reproduce exact states.
- New edit after undo clears redo; unsuccessful edit does not.
- Undo/redo on empty history is a no-op.
- Composite undo reverses child order and failure is atomic.
- A failed execute/undo/redo leaves model and history coherent.
- Commands work across nested widgets and multiple documents without cross-document history leakage.
- Stable IDs survive reorder/delete/reinsert; large histories obey retention bounds.
- Repeated redo does not regenerate IDs or duplicate external side effects.

## Response format
For design questions: recommend ownership, command shape, history semantics, Iced message flow, failure handling, and tests. For code tasks: provide compilable edits, identify exact integration points, and summarize tradeoffs. Prefer minimal changes to the user's existing model architecture.
