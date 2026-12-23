# Feature Abstract: initial-empty-attributes-draft

**Feature Number**: 006

**Short Name**: initial-empty-attributes-draft

**Feature Branch**: `006-initial-empty-attributes-draft`

**Status**: Complete

**Spec**: [spec.md](./spec.md)

## Abstract

Opening Edit > Attributes when no saved attribute definitions exist creates one staged initial attribute and places keyboard focus in its name field.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] UX behavior specified
- [x] Plan created
- [x] Tasks created
- [x] Implementation completed
- [x] Integration verified
- [x] Manual verification completed

## Acceptance Criteria Summary

- AC-1: Given project has no saved attribute definitions, when opens editor, one new staged attribute is displayed, name field has focus, not persisted.
- AC-2: Staged auto-created attribute canceled => no save, later opening with no saved defs creates fresh staged initial attr.
- AC-3: Existing saved attr => shown and no additional auto-created attr.
- AC-4: Initial staged attr empty project, valid name then save => persisted Text definition with no type-level default.
- AC-5: Cancel/Escape discards draft, Save required.

## Notes

- Assumption: Empty default name follows existing name validation.
- Assumption: Accessibility/focus failure follows existing dialog focus conventions.
- Deferred: Automatic naming and auto-save.
- Out of scope: Automatically naming, auto-saving, changing default behavior for other types, and changing normal Add attribute behavior beyond requested empty-state opening.
- Existing behavior preserved: If at least one saved definition exists, opening creates no extra row; existing Save/Cancel semantics remain unchanged.
- [UX interaction specification](./ux.md) resolves opening focus, validation timing, invalid Save behavior, navigation, cancellation/reopening, responsive layout, and platform/accessibility verification.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User said "looks good, please create it" on 2026-12-19. | pass |
| Specification clarified | [Specification quality checklist](./checklists/requirements.md) passes all 16 items; no blocking clarification markers remain. | pass |
| UX behavior specified | [UX specification](./ux.md) maps each approved criterion to observable states, feedback, focus, validation, and manual verification. | pass |
| Architecture planned | [Implementation plan](./plan.md) and [architecture](./architecture.md) identify state ownership, message/outcome routing, Task sequencing, validation/focus behavior, tests, and risks. | pass |
| Tasks created | [tasks.md](./tasks.md) is dependency-ordered by the single P1 user story, includes failure-first focused tests, explicit Task and focus-routing work, independent acceptance criteria, actual prerequisites, and no blocking design gaps. | pass |
| Implementation completed | T001-T020 implemented; focused failure-first tests passed after implementation; review finding for Add Attribute keyboard focus was corrected and covered by a regression test. | pass |
| Integration verified | `cargo test --locked` passed 60 library, 192 application, 2 integration, and 0-failure doctest phases; `cargo check --locked`, `cargo clippy --locked --all-targets`, `cargo check --locked --target wasm32-unknown-unknown`, and `trunk build --release --locked` all passed. | pass |
| Manual verification | Manual-tester report dated 2026-12-19 records browser visual pass evidence and user verification of all previously blocked native, browser, keyboard, resize, parity, and screen-reader scenarios; touch behavior remains untested. | pass |

**Next Gate**: T025 is complete. Touch behavior is explicitly excluded by user approval; no product defect or unmet in-scope verification is currently recorded.

Check milestones only with supporting evidence. Preserve feature identity.
Reopen affected milestones when scope or implementation changes invalidate
their evidence. Missing verification environments are not passes.
