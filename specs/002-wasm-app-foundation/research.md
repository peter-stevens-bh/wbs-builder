# Research: WebAssembly Application Foundation

**Date**: 2026-12-08
**Scope**: Source/documentation research only; no application dependencies installed.

## Browser Framework and Renderer

**Decision**: Use stable Iced 0.14 with Rust 2024, targeting `wasm32-unknown-unknown`.
Enable WebGL support and an embedded font; verify the smallest viable feature set in
the first implementation build and record resolution in Cargo.lock.

**Rationale**: The constitution mandates Iced. Its 0.14 todos example provides a browser
manifest with `webgl` and `fira-sans`. Do not assume browser system fonts or WebGPU.

**Alternatives considered**: Development Iced adds breaking-change risk. A DOM-first
framework conflicts with the constitution. Software-renderer browser fallback is not verified.

**Sources**:
- [Stable release](https://github.com/iced-rs/iced/releases/tag/0.14.0)
- [Browser example manifest](https://github.com/iced-rs/iced/blob/0.14.0/examples/todos/Cargo.toml)
- [Iced features](https://github.com/iced-rs/iced/blob/0.14.0/Cargo.toml)

## Browser Build and Static Serving

**Decision**: Use Trunk 0.22.2, root HTML entry, and Trunk.toml; produce static `dist` output.

**Rationale**: Upstream Iced uses Trunk. It supplies the required wasm-bindgen loader without
introducing a JavaScript application framework or backend. Pin its contributor-tool version.

**Alternatives considered**: Manual wasm-bindgen scripts require more glue. wasm-pack is
unnecessary for a standalone application.

**Sources**:
- [Upstream HTML entry](https://github.com/iced-rs/iced/blob/0.14.0/examples/todos/index.html)
- [Trunk repository](https://github.com/trunk-rs/trunk)
- [Trunk documentation](https://trunk-rs.github.io/trunk/)

## Menu Composition and Focus

**Decision**: State-driven Iced buttons and layered panels, using focus operations when
supported. Prove real focus capability before adopting the final widget implementation.
Use a narrow advanced widget only if standard composition cannot meet the contract.

**Rationale**: Iced provides `widget::operation::focus`, `focus_next`, and `focus_previous`,
but that does not prove every button supports the required focus behavior.
`keyboard::listen` observes ignored events; widget-captured events require deliberate routing.
Keep command enablement guards independent of appearance.

**Alternatives considered**: Pick lists are not menubars. Third-party menus add compatibility
risk. DOM menus would split UI ownership. Browser-reserved shortcuts are not necessary.

**Sources**:
- [Focus operations](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/widget/operation.rs)
- [Keyboard subscriptions](https://github.com/iced-rs/iced/blob/0.14.0/futures/src/keyboard.rs)
- [Stack and input helpers](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/helpers.rs)

## Readiness and Failure Reporting

**Decision**: Minimal static loading/error host, failure listeners installed before wasm
startup, explicit Rust-to-host post-render acknowledgement, and a 15-second boot watchdog.
Late readiness cannot clear a failure.

**Rationale**: On wasm, Iced's run call can return before asynchronous compositor creation.
Canvas creation and first update/view invocation are not proof of a displayed frame.
Use a verified frame-presentation event or equivalent post-render signal in the first
implementation slice; do not treat an unverified callback as successful startup.

Iced replaces the configured mount element with its canvas. Style the resulting canvas
and stable host container; the selector `#iced canvas` incorrectly assumes nesting.

**Alternatives considered**: Trusting run success or canvas existence hides async graphics
failures. An indefinite spinner violates FR-011. DOM application controls are out of scope.

**Sources**:
- [Async event loop/compositor](https://github.com/iced-rs/iced/blob/0.14.0/winit/src/lib.rs)
- [Wasm mount settings](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/settings/wasm.rs)

## UUID Compatibility and Domain Preservation

**Decision**: Preserve existing identifiers and domain traits. Inspect the wasm dependency
tree and enable browser support on the resolved uuid version if target compilation requires it.
Do not add direct getrandom configuration unless the actual graph requires it.

**Rationale**: Existing tests create UUID v4 values; browser randomness differs from native.
The existing lockfile includes getrandom 0.4.4. Avoid speculative flags from another major.

**Alternatives considered**: Replacing identifiers with counters changes unrelated behavior.
Blindly adding transitive features may not fix the dependency actually failing.

**Sources**:
- [UUID features](https://docs.rs/uuid/latest/uuid/)
- [getrandom wasm support](https://docs.rs/getrandom/latest/getrandom/#webassembly-support)

## Result

No unresolved product or architecture choices. Integration risks remain explicit implementation
acceptance gates, not claimed validation. The native baseline already fails with E0425 in
the user-modified model; obtain resolution before claiming green validation.
