# VS Code-Style Validation Guide

## Prerequisites

- Rust toolchain and `wasm32-unknown-unknown` target
- Trunk 0.22.2
- Node.js 24 LTS

## Build and Run

```powershell
trunk serve --locked --address 127.0.0.1 --port 8080
```

Open `http://127.0.0.1:8080`.

## Automated Validation

Run from the repository root:

```powershell
cargo fmt --all -- --check
cargo test --locked
cargo check --locked --target wasm32-unknown-unknown
cargo clippy --locked --all-targets
node --test web\bootstrap.test.js
trunk build --release --locked
```

Expected result: formatting, tests, wasm compilation, linting, startup-controller tests, and the
release build complete without regressions.

## Browser Acceptance

1. Open the application and confirm the shell, menu bar, workspace, loading/recovery surfaces,
   menus, and About dialog share the same dark VS Code-inspired visual language.
2. Toggle and switch menus. Confirm pointer hover, open, focus, disabled, and selected states
   remain distinct.
3. Use only the keyboard to visit menu labels, open About, dismiss it, and leave the application
   at its boundaries.
4. Verify 640x480, 1280x720, 1920x1080, and 200 percent effective zoom. Confirm no horizontal
   page scroll, clipping, overlapping, or unreachable close/dismiss action.
5. Block startup assets or delay startup beyond 15 seconds. Confirm the loading and recovery
   surfaces preserve their guidance and dark styled presentation.
6. Confirm no enabled command behavior or disabled command behavior changed.
