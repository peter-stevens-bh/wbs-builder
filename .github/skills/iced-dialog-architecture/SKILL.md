---
name: iced-dialog-architecture
description: Create maintainable Iced 0.14 dialogs with clear state ownership, typed child contracts, separated view modules, rustdoc, and correctly placed tests. Use for new dialogs and substantial dialog component rewrites.
---

# Iced dialog architecture

Use this skill together with `dialog-rules` for observable behavior and
accessibility. This skill covers component structure and maintainability.

## 1. Define the dialog contract before widgets

Identify:

- the complete domain value owned by the dialog;
- the editable draft, if valid input and display input differ;
- local UI state such as selected row, open menu, focus intent, and notices;
- local messages and the parent-facing outcome;
- Save, Cancel, focus, and asynchronous effects.

Keep the complete domain value as the stable identity. A child settings dialog
must receive that complete value and return that complete value on Save. Cancel
returns no edited value. Do not pass only one field and reconstruct identity,
name, visibility, or other unchanged properties in the parent.

Name the two commit boundaries explicitly:

- **Child commit**: validates the child draft and returns/stages a complete
  value in the parent. It must not persist project/domain state.
- **Parent commit**: persists the staged collection after cross-entity and
  existing-data compatibility validation.

Keep domain validation in domain types. Store UI-specific draft strings only
where parsing, formatting, or temporarily invalid input requires them.

## 2. Assign one clear owner to each state value

Follow these ownership rules:

- The dialog component owns its draft and transient UI state.
- A row owns row-local validation and its complete row value.
- The parent owns collection ordering, selection, drag coordination, nested
  dialogs, and modal lifecycle.
- A child component never mutates parent state directly.
- Framework-owned widget interaction state stays in the widget.
- A copied `AttributeDefinition`, project entity, or other domain value must be
  the source of truth, not a parallel collection of flattened fields.

Do not keep several independent fields for one type-specific structure. If a
definition already contains its type and settings, retain that definition and
derive an editable draft lazily.

## 3. Use typed message and outcome adapters

Give each component a local event enum. Parent and child communication must be
explicit:

```rust
ParentEvent::Child(child::Event)
```

Map child views with `Element::map`.

Normalize identical child outcomes behind an adapter component when possible.
For example, if all active type-settings dialogs return
`DialogOutcome<AttributeDefinition>`, one adapter should dispatch by active
variant instead of producing six nearly identical parent handlers.

Focus and effect outcomes should describe intent:

```rust
Outcome::MoveSettingsFocus(reverse)
```

Do not create one outcome variant per child type when the active child is
already known. Keep parent outcome variants only when their consumers need
different behavior.

The child and parent must use different save semantics. A child `Save` outcome
must mean "validated child value available," not "persisted." A parent failure
after child staging must retain the staged draft, keep the parent dialog open,
report an actionable parent-level error, and leave persisted definitions and
work-package values unchanged. Route that failure through a typed parent error
path rather than swallowing it or reconstructing the child state.

## 4. Keep `update` as a dispatcher

Each top-level event should delegate to one descriptively named handler:

```rust
fn update_select_handler(...)
fn update_open_type_settings_handler(...)
fn update_save_handler(...)
```

The main `update` should contain routing and modal guards, not large business
logic blocks.

For complex nested dialogs, put typed child dispatch in a private adapter such
as `settings_dialog.rs`. The parent should handle one normalized outcome.

Do not convert type names into a second parallel enum when the domain enum can
serve as the selector. Add constructors, display behavior, and `kind_only()`
representatives to the domain type when needed.

## 5. Use a directory module for substantial dialogs

For a non-trivial dialog, use:

```text
stdwidget_<name>/
    mod.rs
    view.rs
    row.rs              # when the dialog contains repeated editable rows
    settings_dialog.rs  # when it hosts nested type-specific dialogs
```

Use standard `mod row; mod view;` resolution; do not use `#[path]`.

Responsibilities:

- `mod.rs`: state, public contract, event routing, validation, save/cancel.
- `view.rs`: panel composition, overlays, confirmation dialogs, actions.
- `row.rs`: row state, row-local validation, table presentation, cell widgets.
- `settings_dialog.rs`: active nested-dialog adapter, event mapping, focus
  routing, and normalized child outcomes.

Move a block when it has a stable responsibility, not merely because it is
long. Keep collection selection, ordering, removal, and modal lifecycle in the
parent.

## 6. Extract repeated semantic view behavior

Prefer semantic extension methods and helpers over repeated fluent chains.

Examples:

```rust
text("Format").dialog_label()
text("Currency settings").dialog_title()
column![...].dialog_help([...])
content
    .dialog_error_message(error)
    .into_save_cancel_panel(scope, width, height, Event::Dialog)
```

Add methods to one shared trait for one widget responsibility:

- `TextStyleExt` for text color methods;
- `DialogStyleExt` for dialog layout and semantic text methods.

Do not create one trait per color or spacing value. Keep constants in
`Style`, and let semantic methods encapsulate the complete repeated chain.

## 7. Make view code declarative

Views must:

- read state without mutating it;
- build only presentation;
- map child events explicitly;
- use centralized style helpers rather than repeated magic numbers;
- keep semantic headings, help blocks, labels, errors, and actions distinct.

Do not hide different domain behavior in a visually convenient helper. Keep
width, height, scope, and action messages explicit when they differ by dialog.

## 8. Document with rustdoc

Every module starts with a responsibility header. Document crate-visible
contracts:

- state ownership and copy/staging semantics;
- event meaning;
- outcome meaning, including what Save and Cancel return;
- view borrowing and non-mutation;
- child adapter normalization;
- focus and task routing;
- row state and table adapter roles.

For a settings child, explicitly document:

- which complete domain value is accepted;
- that it is cloned and not mutated in place;
- that Save returns the complete updated value;
- that Cancel returns no value.

Do not use comments to repeat obvious Rust syntax.

## 9. Place tests with the responsibility

- State and cross-component integration tests: `mod.rs`.
- View mounting, layout composition, and visibility: `view.rs`.
- Row rendering and row-local interaction: `row.rs`.
- Nested child dispatch and shortcut routing: `settings_dialog.rs`.
- Child dialog validation and draft behavior: the child module's tests.

Keep a test in the parent only when it genuinely crosses parent and child
boundaries.

## 10. Verification checklist

For a new dialog:

1. Exercise Save, Cancel, invalid Save, reopen, and stale/in-progress states.
2. Verify focus entry, cycling, Escape, and active modal boundaries.
3. Verify the child receives and returns a complete domain value.
4. Verify child Save alone does not persist domain state.
5. Verify the parent collection is unchanged after child Cancel or failed
   parent commit, and the staged draft remains available for correction.
6. Include one successful parent-commit test and one failed parent-commit test
   after child staging.
7. Run focused tests, the full relevant test suite, `cargo check`, and the
   supported WebAssembly check.
8. Run `cargo doc --document-private-items` for this component's rustdoc.
9. Run `cargo fmt --check`; avoid unrelated formatting churn.

## Apply with existing skills

Use this skill with:

- `dialog-rules` for observable UX and accessibility requirements;
- `iced-component-architecture` or `iced-elm-mvvm-architecture` for broader
  component ownership and routing;
- `iced-message-routing` for nested message/task propagation;
- `refactor-constant-method` for repeated dialog styling chains.
