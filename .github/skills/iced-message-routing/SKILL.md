---
name: iced-message-routing
description: implement and troubleshoot nested rust iced 0.14 message propagation using element map, explicit update delegation, task map and asynchronous results. use when wiring child components to parents, tracing messages, or fixing lost messages and task completions.
---

# Iced 0.14 message routing

1. Trace the event origin (`on_press`, `on_input`, etc.) and its local message enum.
2. Follow each `.map(ParentMessage::Child)` outward from the child view until the final `Element<'_, AppMessage>` is reached. Every level must have a matching enum variant.
3. Remember: `Element::map` transforms emitted message types. It does **not** execute intermediate parent `update` handlers or provide DOM-like bubbling.
4. Trace `App::update` inward via explicit matches and calls to child `update`. Ensure the correct component instance is updated.
5. If child update returns `Task<ChildMessage>`, translate it with `.map(ParentMessage::Child)` at each parent boundary; use `Task::none()` when no work is needed.
6. Model asynchronous completion as a message variant and handle success/error. Do not discard a Task returned from a child.
7. For messages requiring parent orchestration, have the child emit an outcome variant and let the parent decide. Avoid child references to parent enums.
8. Inspect `Cargo.toml` and verify code against Iced **0.14**, not older `Command` APIs. Test with `cargo check` when possible.

Read [message flow](references/message-flow.md) and [asynchronous tasks](references/asynchronous-tasks.md) for examples and trace procedure.

Output the exact emission -> mapping -> root dispatch -> delegated update path, modified code, and any validation results.
