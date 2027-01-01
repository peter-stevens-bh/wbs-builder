# D021 post-automation human-review handoff

**Scope:** `D021-tooltips-for-attributes`, from `origin/master` (`1ad79dfdb36b71035b0cd3e76a1b272ba1057cea`) through `7950d02c0e84058ccf46b18e3c84b1d6713cef7e` (`Record reported D021 manual verification`). The worktree was clean at handoff. Latest feature commits include `3ee9001` (generic settings adapter), `6695a97` (Choice/Date tooltip help), and `43ee915` (Choice/Date root-routing test).

## Changed files

### Implementation and dependencies

- [Cargo.toml](../../Cargo.toml) — Adds test-only dependencies for the headless renderer used by the real Choice/Date view-to-root test.
- [Cargo.lock](../../Cargo.lock) — Records the test-only renderer dependency resolution; unrelated locked packages remain as before.
- [definitions_editor.rs](../../src/app/workspace/definitions_editor.rs) — Extends captured-key forwarding for help; the existing definitions-editor routing remains the host for key events.
- [help_tooltip.rs](../../src/ui/components/help_tooltip.rs) — Adds shared tooltip presentation/input behavior; dialog-specific help text remains supplied by the owning dialog.
- [components/mod.rs](../../src/ui/components/mod.rs) — Registers the shared tooltip component; existing component modules remain exported.
- [attribute editor mod.rs](../../src/ui/components/stdwidget_attribute_editor/mod.rs) — Adds Attributes help state/events and updates adapter/event routing; existing editor draft and save/cancel flow remain the editing context.
- [settings_dialog.rs](../../src/ui/components/stdwidget_attribute_editor/settings_dialog.rs) — Generalizes settings-child adaptation and routes help/key events through the active settings child; existing child ownership, staging, and dialog outcomes remain the framework.
- [attribute editor view.rs](../../src/ui/components/stdwidget_attribute_editor/view.rs) — Composes Attributes help into the shared dialog view; the existing editor controls remain present.
- [stdwidget_dialog.rs](../../src/ui/components/stdwidget_dialog.rs) — Adds optional help presentation and local interaction handling to the shared dialog; the regular dialog actions and modal presentation remain.
- [stdwidget_choice_settings.rs](../../src/ui/components/stdwidget_choice_settings.rs) — Moves Choice guidance into shared tooltip help; existing Choice fields and settings behavior remain.
- [stdwidget_currency_settings.rs](../../src/ui/components/stdwidget_currency_settings.rs) — Moves Currency guidance into shared tooltip help; existing Currency fields and settings behavior remain.
- [stdwidget_date_settings.rs](../../src/ui/components/stdwidget_date_settings.rs) — Moves Date guidance and draft-dependent pattern example into tooltip help; existing Date fields and validation remain.
- [stdwidget_emoticon_settings.rs](../../src/ui/components/stdwidget_emoticon_settings.rs) — Uses the shared dialog-key helper after Emoticon picker-specific handling; D021 help remains out of scope.
- [stdwidget_integer_settings.rs](../../src/ui/components/stdwidget_integer_settings.rs) — Moves Integer guidance into shared tooltip help; existing Integer fields and settings behavior remain.
- [stdwidget_number_settings.rs](../../src/ui/components/stdwidget_number_settings.rs) — Moves Number guidance into shared tooltip help; existing Number fields and settings behavior remain.
- [stdwidget_text_settings.rs](../../src/ui/components/stdwidget_text_settings.rs) — Moves Text guidance into shared tooltip help; existing Text fields and settings behavior remain.
- [style.rs](../../src/ui/style.rs) — Removes the old inline dialog-help styling extension after its D021 callers moved; other shared styles remain.

### Tests

- [src/app/tests.rs](../../src/app/tests.rs) — Registers/adds app-level help-routing tests; the existing app test module remains.
- [attributes_help_focus.rs](../../src/app/tests/attributes_help_focus.rs) — Adds help/focus/key-routing coverage, including the real Choice/Date adapter-to-root dispatch path; this is automated coverage, not a report of manual UI execution.

### Documentation and artifacts

- [architect.md](architect.md) — Adds the D021 architecture and implementation record; the approved feature scope remains the context.
- [design.md](design.md) — Adds D021 design decisions and interaction guidance; it does not replace the feature brief.
- [manual-tester.md](manual-tester.md) — Records the manual verification plan and aggregate user-reported result; scenario-level evidence remains absent.
- [product-owner.md](product-owner.md) — Records D021 product decisions/scope; the feature brief remains the acceptance reference.
- [ux-designer.md](ux-designer.md) — Records D021 UX guidance; it supplements the feature brief.

## Automated checks recorded

Implementation notes record these as passed: focused tooltip/component and settings-adapter tests; the headless app-level Choice/Date real-view routing test; the full test binary suite (**493 passed**); native and `wasm32-unknown-unknown` checks; formatting; and diff checks. Exact invocations and captured logs for those earlier checks were not retained in the handoff records.

- `git diff --check 1ad79dfdb36b71035b0cd3e76a1b272ba1057cea 7950d02c0e84058ccf46b18e3c84b1d6713cef7e` — **passed** (run for this handoff; no output).
- Strict Clippy — **failed** on existing, unrelated model warnings (as reported); command/output details were not supplied.

Manual verification is separate from automated checks: the user reported it as passing on 2026-12-31. No scenario-by-scenario results, platform/version details, or evidence were supplied. Screen-reader support was not independently confirmed.

## Diff / comparison

No hosted PR is linked; the feature branch is one commit ahead of
`origin/D021-tooltips-for-attributes`. To compare all D021 changes from the
base through the stated handoff commit, run:

```sh
git --no-pager diff 1ad79dfdb36b71035b0cd3e76a1b272ba1057cea 7950d02c0e84058ccf46b18e3c84b1d6713cef7e
```

**Human review is pending.**
