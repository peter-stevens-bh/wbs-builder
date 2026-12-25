# Implementation Plan: Draft feature spec

**Branch**: `018-draft-feature-spec` | **Date**: 2026-12-25 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/018-draft-feature-spec/spec.md`

## Summary

Add repository-level draft creation and promotion to the existing feature-start
workflow. Drafts are `DNNN` Markdown files in `featurespecs/`. Issued draft
numbers are recorded in repository-local Git refs so allocation remains unique
across unmerged local branches, not merely across the currently checked-out
tree. Promotion resolves a draft by number or filename, preflights all
collisions and the existing-work safety boundary, creates the next feature
branch from the current HEAD, and renames the draft in place only after switch
safety has been established.

## Technical Context

**Language/Version**: Bash 4-compatible Git workflow script and PowerShell
where repository feature initialization already uses PowerShell; Rust 2024
remains unchanged.

**Primary Dependencies**: Git refs/worktrees, existing Spec Kit scripts,
Markdown files, repository shell/PowerShell test harnesses.

**Storage**: Draft Markdown in `featurespecs/`; issued-number records in
repository-local `refs/drafts/issued/DNNN` Git refs. No database or new
application dependency.

**Testing**: Shell/PowerShell workflow fixture tests; existing feature
initializer tests; `git diff --check`; applicable cargo checks only if source
code changes.

**Target Platform**: Native Windows and repository automation environments;
browser application behavior is not changed.

**Project Type**: Repository workflow/CLI feature, with no Iced UI changes.

**Performance Goals**: Allocation and promotion are local operations; draft
creation and preflight should complete within normal interactive Git latency.

**Constraints**: Three-digit D001-D999 range; no draft-number reuse; no
overwrites of existing files or work; promotion may run from any branch and
dirty worktree only if Git itself permits a safe switch; a partial branch
creation must leave the draft and report recovery.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

### Pre-design gate

| Principle | Result | Reason |
|---|---|---|
| Rust edition/native + WASM baseline | Pass | No application runtime or package change |
| Iced conventions | Pass | No Iced component or message routing change |
| Correctness before convenience | Pass | Git safety and partial-failure preservation are primary constraints |
| Test-first | Pass | Fixture tests are required for allocation, promotion, and failure cases |
| Minimal maintainable design | Pass | Uses existing scripts and Git refs; no database or dependency |
| Clean architecture | Pass | Workflow orchestration remains isolated from application domain code |
| Commit size/source size | Pass | Implementation must use focused scripts/tests, not broad refactors |

No constitution exception or complexity justification is required.

### Post-design gate

| Principle | Result | Reason |
|---|---|---|
| Rust edition/native + WASM baseline | Pass | Design creates no application runtime or package change |
| Iced conventions | Pass | Design creates no Iced component, message, or Task |
| Correctness before convenience | Pass | Git refs provide durable cross-branch allocation; preflight and no-clobber rename protect work |
| Test-first | Pass | `quickstart.md` defines focused allocation, promotion, collision, dirty-worktree, and partial-failure cases |
| Minimal maintainable design | Pass | Reuses Git and existing workflow scripts; no new dependency or speculative subsystem |
| Clean architecture | Pass | External Git/file operations are workflow infrastructure, isolated from application domain code |
| Commit size/source size | Pass | Implementation is limited to focused workflow scripts and tests |

**Gate result**: Pass. No unresolved clarification or constitution violation
requires a blocking decision.

## Project Structure

### Documentation (this feature)

```text
specs/018-draft-feature-spec/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
└── tasks.md              # not created by /speckit-plan
```

### Source Code (repository root)

```text
.github/
├── agents/orchestrator/scripts/
│   └── start-new-feature.sh        # add draft-promotion entry point
└── skills/speckit-specify/scripts/
    └── initialize-feature.ps1      # preserve existing non-draft behavior

featurespecs/
└── DNNN-short-name.md              # created and promoted draft input

specs/018-draft-feature-spec/
├── contracts/draft-feature-spec.md
├── data-model.md
├── plan.md
├── quickstart.md
└── research.md
```

**Structure Decision**: Keep the change in repository workflow scripts and
fixtures. Do not add application runtime modules or Iced components. Reuse
the existing feature-identity calculation and initializer behavior where
possible, and isolate draft allocation/promotion in a narrowly named workflow
script plus tests.

## Complexity Tracking

No violations requiring justification.
