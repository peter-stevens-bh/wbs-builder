---
name: iced-component-architecture
description: create and refactor reusable nested rust iced 0.14 gui components with local state, local message enums, view and update methods. use for new iced widgets, component extraction, nesting, and maintainable application structure.
---

# Iced 0.14 component architecture

Use this workflow when creating or refactoring Iced components.

1. Inspect `Cargo.toml`, existing `main.rs`, message enums, and component conventions. Target **iced 0.14**; do not silently upgrade or import APIs from 0.12/0.13.
2. Identify the owner of each state field. Prefer a component struct for persistent application data and an enum for messages emitted by its view. Framework-managed widget interaction state need not be duplicated.
3. Give a reusable component `view(&self) -> Element<'_, LocalMessage>` and `update(&mut self, LocalMessage) -> Task<LocalMessage>` when it has behavior or effects. Pure components may omit update and Task.
4. Compose child `Element`s using `.map(ParentMessage::Child)`; parent message enums contain typed child variants. Keep child code unaware of parent types.
5. In the root `update`, match parent variants and delegate to component `update`; map returned Tasks into the root message type.
6. Use the Iced 0.14 application entrypoint already used by the repository (`iced::application` or `iced::run`). Keep `view` read-only and do not mutate model state during rendering.
7. Keep cross-component coordination in the nearest shared state owner; expose semantic outcomes rather than coupling siblings.
8. Make the smallest coherent edit. Run `cargo fmt --check`, `cargo check`, and applicable tests when available; report failures accurately.

Read [component pattern](references/component-pattern.md) for a minimal skeleton and ownership trade-offs.

Deliver changed files, brief ownership/message-flow explanation, and checks performed. Never claim compilation without running it.
