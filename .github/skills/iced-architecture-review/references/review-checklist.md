# Review checklist

- [ ] `Cargo.toml` targets iced 0.14; no `Command` or legacy APIs copied from older versions.
- [ ] Child messages are local and do not import parent message types.
- [ ] Every child `Element` has appropriate `.map` conversion through all levels.
- [ ] Root update matches each app variant and deliberately handles/delegates it.
- [ ] Delegated updates operate on the correct component instance.
- [ ] Child `Task`s are returned and mapped all the way to app message type.
- [ ] Async success and error outcomes are represented and handled.
- [ ] State has a clear owner; sibling components do not directly manipulate each other's internals.
- [ ] `view` does not perform side effects; updates mutate state.
- [ ] Parent orchestration and cross-component communication use semantic outcomes.
- [ ] Child validation/staging and parent persistence are separate named commit boundaries.
- [ ] A failed parent commit retains the staged draft, reports an actionable error, and leaves persisted/domain state unchanged.
- [ ] Tests cover both successful and failed parent commits after a successful child Save.
- [ ] No claim of event bubbling; mapping and dispatch are distinct.
- [ ] `cargo fmt --check`, `cargo check`, and relevant tests are run or explicitly marked not run.

Report findings as `Severity | path:line | evidence | impact | recommended fix`. Never fabricate code evidence.
