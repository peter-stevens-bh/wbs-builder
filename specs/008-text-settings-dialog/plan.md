# Implementation Plan: Text settings dialog

**Branch**: `008-text-settings-dialog` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

**Input**: Approved feature specification from `specs/008-text-settings-dialog/spec.md`

## Summary

Add a nested Text settings child to the Attribute Definitions editor. The child
accepts a complete `AttributeDefinition`, edits optional minimum length, maximum
length, and default text in an isolated draft, and returns a complete updated
definition only after valid Save. Cancel/Escape returns no definition.

The implementation will follow the existing `DialogOutcome<AttributeDefinition>`
pattern used by the other settings children, add Text to the normalized
`SettingsDialog` adapter, and keep the parent editor responsible for collection
staging and final persistence.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: Iced 0.14, `iced::widget`, existing `stdwidget_dialog`
helpers, existing `NumberLocale` where applicable (not required for Text)

**Storage**: In-memory `AttributeDefinition` and `AttributeDefinitions`

**Testing**: `cargo test --bin wbs-builder`, focused dialog/editor tests, rustdoc

**Target Platform**: Native Windows and `wasm32-unknown-unknown`

**Project Type**: Single Rust Iced application with a core library

**Performance Goals**: Interactive 60 fps behavior; no observable added latency
opening or validating this small child dialog

**Constraints**: Fixed-width, content-sized modal; 1280 x 720 minimum viewport;
Save/Cancel and keyboard behavior must match existing type settings; source files
should remain below 500 lines excluding tests; public contracts require rustdoc

**Scale/Scope**: One new child dialog, one normalized adapter variant, one
domain-text adapter, focused tests and integration routing

## Constitution Check

*GATE: Passed before design and rechecked after Phase 1.*

- **Rust 2024 / native + WASM**: Complies; no manifest or toolchain changes.
- **Iced 0.14 ownership**: Complies; local state/event enum, child `Element::map`,
  typed parent routing.
- **Strong identifiers**: Complies; complete `AttributeDefinition` preserves its
  `AttributeId`.
- **Each Iced view has own struct/message enum**: Complies with a dedicated
  `stdwidget_text_settings::State` and `Event`.
- **Domain in `src/model`**: Complies; Text settings validation belongs in a
  model text adapter, not in the view.
- **Correctness before convenience**: Complies; failed Save stages nothing and
  retains the draft.
- **Test-first validation**: Complies; focused domain, child dialog, adapter,
  and parent integration tests are required.
- **Minimal design**: Complies; reuse existing `DialogOutcome`, dialog helpers,
  style helpers, and `AttributeDefinition` contract.
- **File/method guidance**: The new files remain small; event handlers and
  validation helpers remain focused.
- **Rustdoc**: Complies; module/state/event/outcome/constructor and ownership
  contracts are documented.
- **No new dependencies**: Complies.

No constitution violations or exceptions are required.

## Project Structure

### Documentation (this feature)

```text
specs/008-text-settings-dialog/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── text-settings-dialog.md
└── tasks.md              # created later by speckit-tasks
```

### Source Code (repository root)

```text
src/
├── model/
│   ├── attribute_definition.rs             # Text module declaration/re-export
│   └── attribute_definition/
│       └── text.rs                         # Text settings/draft/type adapter
└── ui/
    └── components/
        ├── stdwidget_text_settings.rs      # local state, events, view, tests
        └── stdwidget_attribute_editor/
            ├── mod.rs                      # Text event/open/save routing
            ├── row.rs                      # Text settings action availability
            ├── view.rs                     # no layout-specific changes expected
            └── settings_dialog.rs          # Text adapter and normalized outcomes
```

**Structure Decision**: Use a standalone child settings component and a model
text adapter, matching Integer, Boolean, Choice, Number, Currency, and Date.
The existing attribute editor directory structure remains the parent owner.

## Phase 0: Research

See [research.md](./research.md). No unresolved `NEEDS CLARIFICATION` items
remain in the approved specification.

Key decisions:

- Reuse the complete-`AttributeDefinition` child contract.
- Add a dedicated Text domain adapter rather than validate directly in the
  Iced component.
- Use one `TextSettingsDraft` with string fields for temporarily invalid
  numeric input and Unicode text.
- Add a `Text` variant to `SettingsDialog` and one parent
  `Event::TextSettings(...)`.
- Keep parent Save responsible for existing work-package compatibility checks.

## Phase 1: Design

See:

- [data-model.md](./data-model.md)
- [contracts/text-settings-dialog.md](./contracts/text-settings-dialog.md)
- [quickstart.md](./quickstart.md)

Post-design Constitution Check: passed. The design preserves the complete
definition contract, isolates domain validation, uses explicit child routing,
adds focused tests, introduces no dependencies, and keeps each new source file
below the constitution's source-size guideline.

## Complexity Tracking

No constitution violations require justification.
