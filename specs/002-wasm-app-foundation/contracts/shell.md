# UI and Browser Host Contracts

**Scope**: FR-001 through FR-014 in [spec.md](../spec.md).
The external interface is a user interface plus static assets, not an HTTP API.

## Presentation and Commands

- Identify the application as WBS Builder; display an empty workspace, not sample data.
- Keep File, Edit, View, Help in that order at the top.
- Use consistent light styling and embedded font; enabled normal text contrast >=4.5:1.
- Keep labels, menu contents, and About unclipped at the specified sizes and zoom.
- Membership, enablement, focus identities, and transitions follow [data-model.md](../data-model.md).
- Toggle the same label; opening another menu closes the first.
- Outside press closes a menu and is consumed; menu content blocks click-through.
- About identifies name and foundation-stage status, blocks background interaction, and
  closes through its visible close control or Escape; both return focus to Help.

## Keyboard

| Input | Result |
|-------|--------|
| Tab / Shift+Tab | Normal entry/exit; dismiss dropdown; trap only within modal About |
| Left / Right | Move labels with wraparound; switch dropdown when already open |
| Enter / Space on label | Toggle selected menu |
| Down on closed label | Open menu and highlight first command |
| Up / Down in menu | Move commands with wraparound |
| Enter / Space on command | Execute only if enabled |
| Escape in menu | Close, return focus to originating label |
| Escape in About | Close, return focus to Help |

Prevent browser defaults only for keys actually handled while the application owns focus.
Do not install browser-reserved shortcuts. Visible logical focus must match actual event
routing; native state tests alone cannot prove canvas/browser focus behavior.

## Browser Startup

- Static HTML shows loading before wasm is available.
- The mount element is replaced; style the actual canvas and its stable container.
- Install minimal failure listeners before generated wasm startup.
- Detect unsupported capabilities, required resource failure, initialization error, rejected
  startup promise, and reported Rust panic; log details and show understandable recovery text.
- A 15-second watchdog reports failure if readiness is never acknowledged.
- Rust notifies the host only after a verified first usable frame, not canvas allocation.
- Readiness removes loading and cancels the watchdog. Failure cancels it, remains visible,
  and cannot be cleared by late readiness. Reload explicitly retries.
- Guidance: reload; for capability failures use an up-to-date supported browser with
  graphics acceleration enabled. Never fabricate successful fallback.
- HTML/JavaScript implement only platform loading, status, and errors; all application
  UI and behavior remain Rust/Iced.

## Build and Delivery

- `trunk serve` serves at `http://127.0.0.1:8080` using committed configuration.
- `trunk build --release --locked` produces `dist` with all required static assets.
- Validate the result with an independent static HTTP server; file URLs are unsupported.
- No account, secret, remote font, data service, or application backend is required.
- README documents tool versions, prerequisites, exact commands, support, and keyboard use.

## Evidence Mapping

| Criterion | Required evidence |
|-----------|-------------------|
| SC-001 | Ten ready-time measurements per supported browser after resources are local; each <=3 seconds |
| SC-002 | Transition/guard unit tests and pointer checks on every menu |
| SC-003 | Timed real-browser keyboard tour under 60 seconds |
| SC-004 | All specified sizes and actual 200% zoom; observations/screenshots |
| SC-005 | Clean-checkout execution of documented setup/build/serve/test procedure |
| SC-006 | Blocked wasm resource, unsupported capability, and watchdog failure checks |
