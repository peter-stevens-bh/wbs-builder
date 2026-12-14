# Hide Iced from the WBS table

## Plan

1. **Define a framework-neutral table model** in `src/view/wbs_table.rs`: rows,
   columns, selection, editing state, menu actions, and coordinates, without
   Iced types.
2. **Move rendering into an Iced adapter** under `src/ui/components`. It will
   translate the table model into widgets and map interactions back to
   application messages.
3. **Move Iced-specific behavior**—cell input, hierarchy connectors, styling,
   context menus, and pointer-coordinate translation—into the adapter or
   reusable components.
4. **Update integration** in `src/view.rs` and `src/app.rs`, converting
   coordinates and events at the boundary. Preserve width, editing, undo,
   selection, and menu state.
5. **Verify** that `src/view/wbs_table.rs` contains no Iced imports, types, or
   macros. Run focused tests, the existing suite, WASM checks, and
   native/browser interaction checks.
