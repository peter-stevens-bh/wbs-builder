# Feature Abstract: text-settings-dialog

**Feature Number**: 008

**Short Name**: text-settings-dialog

**Feature Branch**: `008-text-settings-dialog`

**Status**: Implemented

**Spec**: [spec.md](./spec.md)

## Abstract

Add a nested Text settings dialog to the Attribute Definitions editor. It opens from a selected Text row by Edit or F3, edits optional minimum and maximum lengths, validates those settings, and stages the complete updated definition only on valid Save. Text definitions have no default; saving clears any legacy Text default without changing existing work-package values. Cancel or Escape discards child-only changes while preserving the parent draft.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] UX behavior specified
- [x] Plan created
- [x] Tasks created
- [x] Implementation completed
- [x] Integration verified
- [x] Manual verification completed (user-reported)

## Acceptance Criteria Summary

- Existing settings display when the Text child opens from a row Edit control
  or F3 for the selected row.
- Valid Save stages the complete definition, closes the child, and does not persist until parent Save.
- Invalid lengths or length relationships show actionable field errors and keep the child open.
- Cancel or Escape discards all child-only changes and preserves the parent draft.
- Existing work-package values are preserved when Text defaults are cleared.
- Text definitions have an empty default after parent Save or a type change to Text.
- Parent-Save failure keeps the dialog open with the staged draft and leaves
  persisted definitions and work-package values unchanged.
- Existing modal keyboard, focus, and layout conventions are preserved.

## Notes

- In scope: nested Text settings for optional minimum and maximum lengths, including blur/Save validation and staged Save/cancel behavior; clearing any existing Text definition default.
- Existing behavior preserved: parent editor remains staged until parent Save; existing work-package values remain unchanged; existing value-compatibility validation still applies on parent Save.
- Out of scope: changing Text value editing, changing non-Text settings dialogs, persistence, and undo/redo.
- The child uses the same fixed-width settings pattern with two text fields and complete-`AttributeDefinition` input/output.
- No unresolved blocking product ambiguity remains.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | Original scope was approved on 2026-12-23; a follow-up explicitly removed Text defaults, directed clearing legacy definition defaults, and preserved existing work-package values. | pass |
| Specification clarified | [spec.md](./spec.md) records approved actors, trigger, scope, preserved behavior, states, acceptance criteria, assumption, and deferrals; [requirements checklist](./checklists/requirements.md) passes 16/16 quality checks and no blocking clarification markers remain. | pass |
| UX behavior specified | [plan.md](./plan.md), [research.md](./research.md), and [contracts/text-settings-dialog.md](./contracts/text-settings-dialog.md) record the child interaction and validation contract. | pass |
| Architecture planned | [plan.md](./plan.md) and [data-model.md](./data-model.md) define the domain adapter, child component, parent routing, and verification boundary. | pass |
| Tasks created | [tasks.md](./tasks.md) covers the Text model, child dialog, parent integration, focused tests, documentation, and platform verification with explicit prerequisites and data-model citations. | pass |
| Implementation completed | All 36 tasks in [tasks.md](./tasks.md) are complete; `cargo test --all-targets` passed 65 library, 210 application, and 2 integration tests; formatting, WebAssembly check, and rustdoc passed. | pass |
| Integration verified | Focused child and parent routing tests pass; application Save/Cancel staging is covered; `cargo check --target wasm32-unknown-unknown` passed. | pass |
| Manual verification completed | User reported checking all quickstart scenarios on both native and browser targets, including focus, modality, keyboard, overflow, and readability, with no issues. This is user-reported evidence and was not independently witnessed in this run; see [quickstart.md](./quickstart.md). | pass (user-reported) |

**Next Gate**: None for the agreed feature scope. Manual verification is
recorded from the user's report, not as an independently witnessed session.
Reopen the requirements gate if the portable maximum Text length is not agreed
before finalizing implementation behavior.

The maximum was explicitly agreed as 160 characters and is enforced in the
domain, UI validation, specification, and tests.

## Workflow retrospective

Feature 008 required the full Spec Kit route because it added a new domain
adapter, a new Iced dialog, parent/child state routing, persistence validation,
and a public type implementation. Under the newly added `workflow-triage`
skill, this remains a full-route feature; future dialogs that only vary an
established pattern may use the lightweight route.

Check milestones only with supporting evidence. Preserve feature identity.
Reopen affected milestones when scope or implementation changes invalidate
their evidence. Missing verification environments are not passes.
