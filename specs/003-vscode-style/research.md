# Phase 0 Research: VS Code-Style Application Styling

## Decision: Use a cohesive dark palette within Iced

**Decision**: Replace the existing light Iced colors with a VS Code-inspired dark palette:
editor-like charcoal surfaces, a slightly raised menu surface, muted text, a restrained blue
selection/focus accent, and a distinct recovery warning color.

**Rationale**: A single palette can cover the shell, menus, About dialog, hover/selected states,
disabled states, and startup surfaces while keeping visual hierarchy consistent.

**Alternatives considered**:
- Exact VS Code theme synchronization: rejected because VS Code settings and extension themes
  are not available to the standalone web application.
- A light palette with VS Code-like structure: rejected because it does not provide the requested
  recognizable dark VS Code workspace appearance.
- CSS-only restyling of the Iced canvas: rejected because Iced widgets render in the canvas
  and need direct Iced style configuration.

## Decision: Centralize reusable visual values

**Decision**: Add named palette constants and reuse one control style helper for menu labels,
menu items, and the About close control.

**Rationale**: Centralization prevents inconsistent states and makes focus, hover, open,
disabled, and modal presentation easier to review and test.

**Alternatives considered**:
- Separate style implementations for every widget: rejected as difficult to maintain.
- One generic theme only: rejected because Iced widget status styling still needs explicit
  disabled, hover, and focus treatment.

## Decision: Preserve behavior and add presentation validation

**Decision**: Keep `ShellState`, `reduce`, message handling, startup controller logic, and
keyboard policy unchanged except for tests or view code required to verify the theme.

**Rationale**: The specification requires styling rather than behavior changes. The existing
state-machine tests and startup-controller tests already protect the relevant behavior.

**Alternatives considered**:
- Rewrite menu or startup state for styling reasons: rejected due to unnecessary risk.
- Replace browser startup markup with a second application implementation: rejected because
  the static loading/recovery layer must remain independent from Iced startup.

## Decision: Extend browser validation coverage

**Decision**: Use manual viewport checks plus automated build/test commands. Add deterministic
view style tests where practical; otherwise document manual browser acceptance and retain the
existing behavior tests.

**Rationale**: Unit tests can verify behavior and pure style decisions, while browser-only
characteristics such as clipping, zoom, graphics fallback, and actual focus rendering require
manual verification.

**Alternatives considered**:
- Automated screenshot testing as a dependency: rejected for this phase because it adds a
  browser test framework and infrastructure not justified by the existing foundation.
