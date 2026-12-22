---
name: refactor-style-constant
description: Move one or more module-level constants in src/ui/style.rs into the Style struct and update all Rust usage sites. Use for a named style constant or the remaining eligible module-level style constants.
---

# Refactor style constants into `Style`

Move module-level constants from for instance `src/ui/style.rs` into the existing `Style`
struct without changing their names, types, values, visibility requirements,
or UI behavior.

1. Establish scope:
   - For a named constant, refactor only that constant.
   - For a request such as "the remaining constants" or "all style constants",
     inventory all module-level constants and refactor only those intended to
     become `Style` associated constants. Exclude unrelated helper constants and
     functions.
   - Treat the user request as a move, not permission to rename, change values,
     or reorganize unrelated style code. Clarify ambiguous scope before editing.
2. Inspect `src/ui/style.rs` before changing it:
   - Record each target's name, type, value, attributes, and visibility.
   - Check the `Style` impl for an existing associated constant with the same
     name.
   - If an associated constant already exists, verify that its type and value
     match. Do not remove the module declaration when a collision differs;
     resolve that ambiguity explicitly.
   - If it does not exist, add an associated constant that preserves the
     original declaration's semantic value and necessary visibility.
3. Find every Rust usage before editing. Include:
   - direct imports and glob imports;
   - qualified references through `style`, `ui::style`, or `crate::ui::style`;
   - renamed imports (`CONSTANT as ALIAS`);
   - references inside `style.rs`;
   - tests, examples, and platform-specific code.

   Distinguish the target declaration from same-named locals, associated
   constants, comments, and unrelated symbols.
4. Apply the smallest coherent refactor:
   - Remove the module-level declaration only after its replacement exists.
   - Replace each target use with `Style::CONSTANT`.
   - Remove direct and aliased target imports. Ensure `Style` is imported when
     needed, while preserving unrelated imports.
   - Inside `impl Style`, use another associated constant through `Self::...`
     only if that matches the surrounding style; otherwise use `Style::...`
     consistently.
   - Do not convert unrelated module-level constants or change their values.
5. Re-scan for stale names and broken imports. Run `cargo fmt --check`, the
   smallest relevant test, and a native compile check. Run the WebAssembly
   check when the affected code is shared with the browser target or the
   repository supports that target. Use `CARGO_INCREMENTAL=0` on Windows when
   needed.
6. Review the diff for accidental formatting churn. Report the migrated
   constants, affected files, event or UI behavior preserved, checks run, and
   any manual UI verification still needed.

## Example

Given:

```rust
pub(crate) const BAR: Color = color!(0x181818);
```

and an existing or newly added:

```rust
impl Style {
    pub const BAR: Color = color!(0x181818);
}
```

change:

```rust
use crate::ui::style::{BAR, Style};

background: Some(BAR.into()),
```

to:

```rust
use crate::ui::style::Style;

background: Some(Style::BAR.into()),
```

Use the same pattern for every constant in the approved scope.

