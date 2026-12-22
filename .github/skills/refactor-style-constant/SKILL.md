---
name: refactor-style-constant
description: Refactor a constant defined in src/ui/style.rs and update its Rust usage sites. Use when moving, renaming, or otherwise changing a shared style constant and its references.
---

# Refactor a style constant
1. Follow the steps below to factor a style constant into the `Style` struct.
2. The style constant should be moved from a module-level declaration to an associated constant within the `Style` struct.
3. Update all usage sites to reference the constant through the `Style` struct, i.e., `Style::CONSTANT_NAME`.

   ## Example
   in style.rs
   ```
   pub(crate) const BAR: Color = color!(0x181818);
   ```

   If we find in a source file:
   ```
   use crate::ui::style:
   ```
   Then act as follows:
   if `BAR` is imported directly, then
   1. Remove `BAR` from the import list.
   2. Update all references to `BAR` to use `Style::BAR`.
   3. Ensure `Style` is in the import list if it is not already imported.

