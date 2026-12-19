# Quickstart and Validation: Application Foundation

**Status**: Foundation source implemented; automated checks and static release serving pass.
Browser validation was explicitly skipped at the owner's request. Browser acceptance is
NOT established by the checks below.

## Prerequisites

- Windows PowerShell, Git, Rust/Cargo/rustup; planning observed Rust 1.99.1.
- `wasm32-unknown-unknown` target and Trunk 0.22.2.
- Latest stable desktop Edge, Chrome, Firefox; record exact versions during validation.
- Node.js for dependency-free bootstrap-logic tests, not for building the application.

Run from the repository root; install prerequisites only when missing.

```powershell
rustc --version
cargo --version
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.2 --locked
trunk --version
```

## Build and Logic Validation

```powershell
cargo fmt --all -- --check
cargo test --locked
cargo check --locked --target wasm32-unknown-unknown
cargo clippy --locked --all-targets
node --test web\bootstrap.test.js
trunk build --release --locked
```

Expected: all commands pass, existing tests remain, and `dist` contains HTML, wasm, loader,
and required host assets. Review lint output; introduce no new warnings.

**Baseline recheck (2026-12-08)**: The owner resolved the undefined `C4Picture`.
`cargo test --locked` passes its existing test, with six pre-existing unused/dead-code warnings.
The owner explicitly approved changing WorkPackage relationship signatures to
`Option<WorkPackageId>` and `Vec<WorkPackageId>` to comply with constitution 1.1.0.
Preserve all other domain contracts.

## Browser Run

```powershell
trunk serve --address 127.0.0.1 --port 8080
```

Verify `http://127.0.0.1:8080` responds, then inspect the shell in every supported browser.
Stop the server after checking. Also serve the already-built `dist` through an available
independent static HTTP server and record its exact command; do not rebuild or rely on
backend endpoints. The implementation README must provide a reproducible static-serve command.

## Pointer and Disabled Commands

1. Open each menu and compare labels/order/commands with [the contract](contracts/shell.md).
2. Toggle and switch menus; at most one remains open.
3. Click outside; confirm closure and no action behind the dismiss layer.
4. Attempt all disabled commands; no action, data change, or success notification.
5. Open About; verify name/status and blocked background interaction.
6. Close by button, reopen, close by Escape; both return focus to Help.

## Keyboard Tour

Use only the keyboard and finish within 60 seconds.

1. Tab into the bar and verify visible focus.
2. Traverse all labels with Left/Right including wraparound.
3. Open menus with Enter, Space, and Down; navigate commands with Up/Down.
4. Attempt disabled commands; confirm no execution.
5. Escape back to the originating label.
6. Activate/dismiss About; verify Help focus.
7. Tab and Shift+Tab across application boundaries; the browser can regain focus.

## Layout, Performance, and Failures

- Inspect all menus and About at 640 by 480, 1280 by 720, and 1920 by 1080 pixels:
  no overlap, clipping, or horizontal page scroll.
- Repeat at actual browser zoom 200% with effective viewport at least 640 by 480.
  Device scale factor alone is not equivalent to browser zoom.
- Measure enabled normal text/background contrast: >=4.5:1.
- Measure 10 launches per supported browser after resources are locally available.
  Record time origin, first usable frame, hardware, and cache conditions. Each must be
  <=3 seconds. Counting canvas elements is not a usability measurement.
- Block the wasm resource and reload; confirm actionable failure instead of endless loading.
- Disable required graphics capability in an isolated profile; confirm recovery guidance.
- Interrupt startup without a normal error notification; confirm failure by the 15-second
  deadline and that late readiness cannot hide it.
- Restore the environment and reload; verify normal startup again.

## Completion Evidence

Record command exits, exact browser versions, layout/zoom observations, launch measurements,
keyboard timing, and failure-path results in the implementation report. Follow
[the evidence mapping](contracts/shell.md#evidence-mapping).
Do not mark unexecuted browser checks as passed.

## Execution Results (2026-12-08)

The owner approved UUID-backed WorkPackage relationship signatures and then requested
"skip browser validation." No browser interaction, visual checks, or browser performance
measurements were performed after that request.

| Check | Result |
|-------|--------|
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo test --locked` | PASS, 9 tests, exit 0 |
| `cargo check --locked --target wasm32-unknown-unknown` | PASS, exit 0 |
| `cargo clippy --locked --all-targets` | PASS, exit 0; existing domain warnings remain |
| `node --test web\bootstrap.test.js` | PASS, 3 tests, exit 0 |
| `trunk build --release --locked` | PASS, exit 0 |
| Isolated 13-file source snapshot | Byte-identical copied source; native tests, Node tests, and locked release build passed using the shared Cargo build/dependency cache |
| Independent static serving | Python 3.14.6 HTTP server served every output asset with HTTP 200; wasm MIME type `application/wasm`; no application backend |
| Browser rendering, focus, layout, zoom, timing, failure injection | NOT RUN, explicitly skipped by owner |

Tools: Rust/Cargo 1.99.1, Trunk 0.22.2, Node 24.15.0, Python 3.14.6.
The release contains HTML, `bootstrap.js`, generated loader, and an 8,787,480-byte wasm
module. Generated filenames are content-hashed and may change with later builds.
The temporary static server and isolated validation snapshot were cleaned up.

### Test-First Evidence

The initial focus synchronization test failed with the no-op update implementation.
After introducing the final shell types, five menu-transition tests failed against the
no-op reducer before its implementation. The bootstrap test initially failed because
its implementation module did not yet exist. Final native and Node suites pass.

### Focus and Readiness Implementation

The menubar is a composite Iced control: the browser canvas owns real browser focus,
while typed active targets drive command routing and visible focus inside it.
A Rust capture-phase adapter lets browser-owned shortcuts and boundary Tab events bypass
winit's unconditional default prevention. Application keyboard logic remains in Rust;
no DOM menus or third-party menu widget were introduced.

The first Iced `window::frames()` notification is processed after the synchronous
redraw/presentation event turn; its injected readiness callback schedules the host update
on the next browser animation frame. This is stronger than canvas allocation but is
NOT verified proof of successful on-screen presentation. That browser check was skipped.
Resource failures, rejected promises, panic reporting, and the 15-second deadline feed the
terminal failure controller. A missing bootstrap script also has static HTML recovery text.

### Acceptance Evidence and Remaining Limits

- FR-001/FR-012: wasm/release compilation and independent static HTTP serving verified;
  actual browser execution was not checked.
- FR-002 through FR-010: UI and keyboard/pointer behavior implemented; reducer behavior
  covered by tests. Real rendering, focus, text contrast, layout, and zoom are unverified.
- FR-011: startup controller behavior is tested; browser event wiring and renderer failure
  recovery are unverified.
- FR-013: contributor prerequisites, commands, controls, and pending browser smoke checks
  are documented in the root README.
- FR-014: existing domain test and new transition/controller tests pass. Browser smoke
  checks remain explicitly unexecuted.
- SC-001/SC-003/SC-004/SC-006: browser measurements/checks NOT RUN.
- SC-002: logical menu/guard behavior passes tests; pointer/browser evidence NOT RUN.
- SC-005: clean source-snapshot build/test and static serving verified with shared caches;
  browser startup from that snapshot NOT RUN. No committed clean-checkout claim is made.

The baseline domain warnings (unused serde imports and currently unused domain declarations)
remain untouched. The only intentional domain contract change is the owner-approved use
of `WorkPackageId` in parent/child references.
