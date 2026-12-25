---
description: "Tasks for draft feature specifications"
---

# Tasks: Draft feature spec

**Input**: [spec.md](./spec.md), [plan.md](./plan.md),
[research.md](./research.md), [data-model.md](./data-model.md),
[contract](./contracts/draft-feature-spec.md), and [quickstart.md](./quickstart.md)

**Prerequisites**: Approved scope and design; implementation is subject to the
read-only checklist gate in `speckit-implement`.

**Format**: `- [ ] TNNN [P?] [USn?] action and path`

## Phase 1: Setup

- [X] T001 Verify the existing Bash fixture conventions and baseline behavior in `.github/agents/orchestrator/scripts/start-new-feature.tests.sh` and `.github/skills/speckit-specify/scripts/initialize-feature.tests.ps1`; record actual results in `specs/018-draft-feature-spec/abstract.md`.

## Phase 2: Foundational

- [X] T002 Create isolated temporary Git fixture helpers in `.github/agents/orchestrator/scripts/draft-feature.tests.sh`, preserving the real repository and supporting branch, worktree, output, and file-byte assertions.

## Phase 3: User Story 1 — Capture a draft (MVP)

**Goal**: Create a numbered, templated draft without reuse or overwrites.

**Independent test**: Create D001 and D002 in a fixture and inspect exact
abstract content, filenames, four sections, and issued-number records.

### Tests first

- [X] T003 [US1] Add initially failing creation contract tests in `.github/agents/orchestrator/scripts/draft-feature.tests.sh` for AC-1, nonempty abstract, short-name validation, output, and the four required sections.
- [X] T004 [US1] Add initially failing allocation tests in `.github/agents/orchestrator/scripts/draft-feature.tests.sh` for AC-2–AC-3: promoted/deleted drafts, unmerged local and remote branch evidence, working-tree drafts, concurrent claims, D999 exhaustion, ref/filename collisions, and a post-claim write failure without recycling.

### Implementation

- [X] T005 [US1] Implement atomic, durable sequential issued-number allocation in `.github/agents/orchestrator/scripts/draft-feature.sh`, including evidence scans and failure handling; implement [data-model.md](./data-model.md) `Issued draft record.number` and `Issued draft record.target_commit`, and `Draft.number`.
- [X] T006 [US1] Implement no-clobber draft creation and contract output in `.github/agents/orchestrator/scripts/draft-feature.sh`; implement [data-model.md](./data-model.md) `Draft.short_name`, `Draft.filename`, `Draft.abstract`, and `Draft.template_sections`.
- [X] T007 [US1] Connect the specified create phrase and abstract to the draft command in `.github/agents/orchestrator.agent.md`, documenting the command in `.github/agents/orchestrator/scripts/draft-feature.sh` without changing non-draft initiation.
- [X] T008 [US1] Run the creation fixtures in `.github/agents/orchestrator/scripts/draft-feature.tests.sh`; record red/green commands and results against AC-1–AC-3 in `specs/018-draft-feature-spec/abstract.md`.

## Phase 4: User Story 2 — Promote a draft

**Goal**: Promote a referenced draft from the current branch safely, preserving
its exact bytes and all pre-existing work.

**Independent test**: Promote a fixture draft by number and by filename in
separate repositories; verify branch parent, filename, and byte identity.

### Tests first

- [ ] T009 [US2] Add initially failing promotion contract tests in `.github/agents/orchestrator/scripts/draft-feature.tests.sh` for AC-4 and AC-8: number and filename resolution, missing/ambiguous references, exact bytes, output, and retained issued number.
- [ ] T010 [US2] Add initially failing safety tests in `.github/agents/orchestrator/scripts/draft-feature.tests.sh` for AC-5–AC-6 and AC-8: non-master branch, safe dirty worktree, unsafe Git switch, branch and destination collisions, and injected post-switch rename failure with recovery instructions and unchanged work.
- [X] T011 [P] [US2] Add non-draft regression coverage in `.github/agents/orchestrator/scripts/start-new-feature.tests.sh` for AC-7: clean-master success, wrong-branch rejection, and dirty-worktree rejection. These existing behaviors passed before promotion changes; no red result is claimed.

### Implementation

- [ ] T012 [US2] Implement exact draft reference resolution and existing feature identity/collision preflight in `.github/agents/orchestrator/scripts/draft-feature.sh`; implement [data-model.md](./data-model.md) `Promoted feature.feature_number`, `Promoted feature.branch_name`, and `Promoted feature.feature_filename`.
- [ ] T013 [US2] Implement safe Git branch creation, byte-preserving no-clobber promotion, and partial-failure recovery output in `.github/agents/orchestrator/scripts/draft-feature.sh`, without force, cleanup, rollback, or overwriting work.
- [ ] T014 [US2] Route explicit draft references through `.github/agents/orchestrator/scripts/start-new-feature.sh` and `.github/agents/orchestrator.agent.md`, leaving the existing no-draft route and its safeguards intact.
- [ ] T015 [US2] Run promotion and no-draft regression fixtures in `.github/agents/orchestrator/scripts/draft-feature.tests.sh`, `.github/agents/orchestrator/scripts/start-new-feature.tests.sh`, and `.github/skills/speckit-specify/scripts/initialize-feature.tests.ps1`; record actual AC-4–AC-8 results in `specs/018-draft-feature-spec/abstract.md`.

## Phase 5: Polish and cross-cutting verification

- [ ] T016 Document invocation, repository-local allocation limitations, failure recovery, and preserved non-draft safeguards in `.github/agents/orchestrator.agent.md` and `specs/018-draft-feature-spec/quickstart.md`.
- [ ] T017 Execute all applicable scenarios in `specs/018-draft-feature-spec/quickstart.md`, the prerequisite check, and `git diff --check`; record pass, fail, blocked, or not applicable with reasons in `specs/018-draft-feature-spec/abstract.md`.
- [ ] T018 Obtain integration verification and record required manual scenarios and their actual outcomes in `specs/018-draft-feature-spec/abstract.md`; do not mark unperformed human or environment-dependent checks as passed.
- [ ] T019 After required automation passes, prepare a changed-file and check summary for human review in `specs/018-draft-feature-spec/abstract.md`; leave human review pending until actually performed.

## Dependencies and execution order

- T001 → T002 → US1 (T003–T008) → US2 (T009–T015) → T016–T019.
- T003 and T004 define red tests before T005–T007; T009 and T010 define
  red tests before T012–T014. Each implementation increment must have its
  corresponding observed failing test before production changes.
- T011 is independent of T009–T010 and may run in parallel in its separate
  file; changes to a shared test or implementation file are sequential.
- US2 fixtures can construct draft inputs independently, but completion
  depends on US1 allocation semantics to verify promoted-number non-reuse.

### Parallel examples

- US1: after the fixture foundation, allocation and template scenarios may be
  designed independently, but edits to the shared test file are sequential.
- US2: T011 can proceed separately from T009–T010; integrate and execute
  both before changing the non-draft entry point.

## Implementation strategy

Deliver US1 as the MVP, verify it independently, then deliver US2 with failure
injection and regression coverage. Execute each focused red/green increment
separately. Completion requires actual integration and applicable manual
evidence, followed by human review; no merge is implied by task generation.
