---
name: workflow-triage
description: Choose proportional lightweight-skill or full Spec Kit workflow using behavior novelty, blast radius, effects, requirement certainty, and failure impact.
---

# Workflow triage

Run triage before initializing a feature or beginning a substantial change.
Choose the lightest workflow that preserves explicit approval, TDD, review, and
integration verification.

## Score the work

Score each dimension 0, 1, or 2:

| Dimension | 0 | 1 | 2 |
|---|---|---|---|
| Behavior novelty | Existing behavior unchanged | Variant of a known pattern | New workflow or domain rule |
| Blast radius | One local responsibility | Several related components | Root, persistence, public contract, or many subsystems |
| State/effects | Synchronous/local | Typed child-parent routing | Tasks, subscriptions, concurrency, migration, undo |
| Requirement certainty | Fully established | Minor defaults needed | Material product, UX, policy, or security decisions |
| Failure impact | Easily reversible | Workflow regression possible | Data loss, corruption, security, or migration risk |

## Route

- **0-3: Lightweight** when a matching repository skill directly covers the
  work, one independently testable step is clear, and no material decision or
  hard-escalation trigger remains.
- **4-10: Full Spec Kit.**
- Standardized implementation with a score of 4-10 still uses the matching skill,
  but only inside the full Spec Kit route.

For a full-route new feature, the orchestrator creates the feature branch and
provisional selected-feature artifacts immediately after the clean-`master`
readiness check and before product discovery. This establishes identity only;
it does not imply Requirements agreed. After product approval, persist the
criteria into that existing feature directory without creating a second branch
or folder. Use the initializer's `-Provisional` switch for this early identity
creation; reserve `-RequirementsApproved` for approved full-route
initialization.

When the user explicitly says “let's start a new feature” (or equivalent) and
supplies an abstract, perform branch-first initiation before triage:

1. Check `git branch --show-current`.
2. If the branch is not exactly `master`, stop immediately and report the
   mismatch; do not hand off, edit, initialize, or switch branches.
3. On `master`, require a clean worktree and use the tracked initializer with
   `-Provisional`.
4. Use the returned sequential branch and `FEATURESPECS_FILE`. The input file
   is created as `featurespecs/NNN-short-name.md` with the supplied abstract.
5. Report the branch and input path, then apply the routing score.
6. For a lightweight result, retain the explicitly requested branch/input
   identity but do not continue unused Spec Kit planning stages.

Lightweight work does not create a branch or Spec Kit artifacts unless the
user explicitly requests one, including the initiation phrase above.

Direct skill coverage means the skill:

1. explicitly covers the change type;
2. gives repository-compatible implementation guidance;
3. defines verification and regression expectations;
4. leaves no consequential product or architecture choice unresolved.

## Hard escalation

Always use full Spec Kit for:

- new domain models, persistence, schema, or compatibility migrations;
- authentication, authorization, privacy, policy, compliance, or security;
- public API or externally consumed contract changes;
- cross-feature or new root-level routing;
- asynchronous effects with cancellation, stale results, or transaction risk;
- undo/redo ownership changes;
- materially new UX rather than an established pattern;
- work requiring more than one independently reviewable implementation step.

## Lightweight workflow

1. State the work item, preserved behavior, and 1-3 observable acceptance
   criteria.
2. Inventory matching skills and select one direct-cover skill.
3. Perform a quick behavior check:
   - action/result known;
   - cancel and failure behavior known;
   - focus, validation, accessibility, and platform effects known.
4. Stop if a material decision remains.
5. Define the smallest failing test.
6. Implement one bounded increment.
7. Require focused test evidence, review, integration verification, and manual
   UI/accessibility verification when automation cannot prove the result.
8. If scope or risk expands, stop and upgrade to full Spec Kit.

A concise approved work brief or issue context is sufficient for lightweight
work. Do not create `spec.md`, `plan.md`, `tasks.md`, `abstract.md`, or
`.specify/feature.json` for it.

## Skill application

Representative routes:

- Small patterned dialog: `dialog-rules` plus `iced-dialog-architecture`.
- Local refactor: the matching `refactor-*` skill.
- Bounded bug fix: the matching technical skill and a regression test.
- High-risk architecture: full route plus architecture/message-routing skills.
- Policy/security: full route plus the dedicated specialist gate.
