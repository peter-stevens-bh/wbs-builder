---
name: iced-elm-mvvm-architecture
description: design, implement, review, and refactor rust iced 0.14 applications using elm-style message flow and mvvm-inspired separation of concerns. use for nested iced components, message routing, state ownership, tasks, subscriptions, modularization, and architecture reviews in vs code or github copilot.
---
# Iced 0.14 architecture guidance

Use Elm-style unidirectional event flow as the interaction model, and MVVM-inspired separation of concerns to keep domain logic independent of UI. Do not introduce WPF-style bindings, observable ViewModels, or implicit event buses as if Iced provided them.

## Design workflow
1. Identify use cases, domain entities, UI features, asynchronous effects, and cross-feature coordination.
2. Propose a feature/component tree. For each component define owned state, message enum, `update(&mut self, Message) -> Task<Message>`, and `view(&self) -> Element<'_, Message>` where appropriate. Small presentational components may be stateless functions.
3. Keep domain models/services independent of `iced`; put UI-specific state in feature modules. A state object may contain both domain and presentation data, but separate them when doing so reduces coupling.
4. Route child messages explicitly using parent enum variants and `Element::map` / `Task::map`. Parent owns cross-child orchestration; avoid child-to-sibling coupling.
5. Keep effects explicit with `Task<Message>` and external event streams with `Subscription<Message>`. Avoid blocking `update` and do not put I/O in `view`.
6. Specify invariants, loading/error states, cancellation or stale-response handling, and tests for transitions.
7. Produce an implementable module layout and a short decision record explaining ownership and trade-offs.

## Refactoring workflow
1. Inventory existing state, messages, widget construction, update branches, effects, and dependencies. Preserve behavior and public contracts unless change is requested.
2. Identify oversized update functions, shared mutable state, duplicated domain logic, circular feature references, and implicit cross-component communication.
3. Propose incremental changes: extract pure domain logic, extract one feature state/message/update/view, introduce parent routing, migrate effects, then repeat.
4. For each step provide a before/after example or patch, changed files, behavior-preservation notes, and tests. Prefer compiling and testing after each step when tools are available.
5. Flag migration risks: message enum changes, borrow/lifetime constraints, widget state, asynchronous race conditions, subscription identity, and task message mapping.
6. Distinguish confirmed findings from hypotheses; do not claim code compiles without running checks.

## Code review checklist
- Single clear owner for each mutable state value.
- Messages describe events/intent, not arbitrary cross-component mutation.
- Child-to-parent propagation is explicit; parent-to-child inputs are clear.
- Domain code is UI-framework independent where practical.
- `view` is declarative and side-effect free.
- Tasks/subscriptions handle results and errors as messages.
- Async responses cannot silently overwrite newer state.
- Feature transitions and domain invariants have tests.
- Avoid needless boilerplate: do not force a separate ViewModel type for every widget.

## Output format
For design: assumptions, component tree, state/message ownership table, message flow example, module layout, code skeleton, risks/tests.
For refactoring: findings prioritized by severity, target architecture, incremental migration plan, concrete changes, verification checklist.
Use idiomatic Rust and target Iced 0.14; check exact APIs against the project's lockfile and locally available docs before asserting compatibility. See `references/patterns.md` for examples.
