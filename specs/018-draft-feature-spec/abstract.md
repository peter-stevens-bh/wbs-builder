# Feature Abstract: Draft feature spec

**Feature Number**: 018

**Short Name**: `draft-feature-spec`

**Feature Branch**: `018-draft-feature-spec`

**Status**: Blocked

**Spec**: [spec.md](./spec.md)

## Abstract

Create a numbered draft feature specification from an abstract and later
promote it to a numbered feature branch while preserving its contents. Draft
promotion can start from any branch and a dirty worktree when Git can switch
safely; non-draft feature start remains unchanged.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] Plan created
- [x] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

## Acceptance Criteria Summary

- The specified phrase and abstract create a `DNNN` draft with the abstract
  and a common user-story template with placeholders.
- Draft numbers have exactly three digits, are never reused, and produce a
  clear failure when the range is exhausted.
- Starting from a referenced draft creates the next numbered feature branch
  from the current branch and renames the draft without changing its contents.
- Promotion permits any branch and a dirty worktree; an unsafe Git switch
  stops without overwriting existing work.
- Feature start without a draft and current initialization safeguards remain
  unchanged.
- Draft numbers remain unique across unmerged branches in the same repository.
- Drafts use Abstract, User story, Acceptance criteria, and Open questions
  sections and can be referenced by number or filename.
- If promotion fails after branch creation, preserve the draft and report
  recovery steps; do not overwrite existing work.

## Notes

- The user's any-branch/dirty-worktree decision concerns future draft
  promotion, not current initialization.
- Draft numbering starts at `D001` and advances without reusing issued numbers.
- The user approved `<word>-feature` and `draft-feature` as naming fallbacks
  on 2026-12-25, while retaining direct `--help` behavior.
- The user approved failing closed when concurrent replacement protection
  cannot be proven, including on unsupported platforms or filesystems.
- No follow-up work was explicitly deferred.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User approved the proposed scope and criteria with “yup” on 2026-12-25. | pass |
| Specification clarified | User agreed to the proposed clarifications on 2026-12-25; see [spec.md](./spec.md). | pass |
| Plan created | Speckit plan and Phase 0/1 design artifacts completed; constitution pre/post-design gates pass. | pass |
| Tasks created | [tasks.md](./tasks.md) maps AC-1–AC-8 to test-first workflow tasks. | pass |
| Implementation checklist gate | [requirements.md](./checklists/requirements.md) has four unchecked items; the user explicitly authorized proceeding despite them. Markers remain unchanged; the checklist has not passed. | proceed authorized |
| T001 baseline | `bash .github/agents/orchestrator/scripts/start-new-feature.tests.sh` passed; `powershell -NoProfile -ExecutionPolicy Bypass -File .github\skills\speckit-specify\scripts\initialize-feature.tests.ps1` passed 14 scenarios. Both use temporary Git fixtures. | pass |
| T002 fixture foundation | `bash -n .github/agents/orchestrator/scripts/draft-feature.tests.sh` and a Bash helper smoke check passed; the latter exercised fixture and linked-worktree creation, branch and clean-status assertions, output and byte assertions, and rejection of the real repository as a fixture. No feature behavior was tested. | pass |
| T003–T004 test-first | `bash .github/agents/orchestrator/scripts/draft-feature.tests.sh --list` enumerated 13 scenarios. Running each individually returned the expected missing-implementation failure after fixture setup; no production contract assertions have run yet. `bash -n` and `git diff --check` passed. The concurrent scenario does not force both processes to reach the claim simultaneously. | red, expected |
| T005–T006 creation increment | `bash .github/agents/orchestrator/scripts/draft-feature.tests.sh` passed the original 13 creation and allocation scenarios, but subsequent edge cases required the fix recorded below. Concurrent claims were exercised but not synchronized at the claim point; Bash 4 specifically was not verified. | superseded by T006–T008 |
| T006–T008 / AC-1–AC-3 | Focused `single-word-abstract`, `punctuation-only-abstract`, and `option-shaped-abstract` cases were red before the fix. `bash .github/agents/orchestrator/scripts/draft-feature.tests.sh` then passed 22 scenarios, including those cases, direct help, and exact special-character payload. `bash -n` passed for the creation scripts; `git diff --check` passed. Actual orchestration interpretation, synchronized simultaneous claims, and Bash 4 remain unverified. | pass, scoped |
| T007 / AC-7 | Static phrase/command instructions and derived-name checks passed; `bash .github/agents/orchestrator/scripts/start-new-feature.tests.sh` passed, as did 14 initializer scenarios via `powershell -NoProfile -ExecutionPolicy Bypass -File .github\skills\speckit-specify\scripts\initialize-feature.tests.ps1`. Static checks do not prove actual agent routing. | pass, scoped |
| Implementation prerequisites | `bash .specify/scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks` returned this feature and required documents. No `.specify/extensions.yml` was present. | pass |
| T009–T013 promotion work | Eleven promotion cases were observed red before the uncommitted core implementation and passed individually afterward. The full suite exposed a duplicate fixture name; after correcting it, 33 cases passed. A subsequently added `promote-source-replacement` test fails: a concurrent replacement can be deleted while promotion reports success. Its current `rm` shim targets the existing implementation and must be reconsidered if a safe implementation avoids `rm`. | blocked |
| Promotion transaction architecture | Architect assessment: the existing check-then-remove is unsafe; an atomic no-clobber rename alone also cannot verify a pathname's previously observed identity and bytes against noncooperating concurrent replacement or in-place writes. A platform-specific exclusion mechanism and its filesystem limitations are not yet proven. The user explicitly requested the stronger preservation guarantee. | blocked |
| Promotion fail-closed gate | `bash .github/agents/orchestrator/scripts/draft-feature.tests.sh promote-unproven-fail-closed` passed; `bash .github/agents/orchestrator/scripts/start-new-feature.tests.sh` passed four scenarios; `bash -n .github/agents/orchestrator/scripts/draft-feature.sh` and `git diff --check` passed. The full draft suite failed at `promote-dirty-non-master`: promotion is unavailable because protection is unproven. Current Windows Git Bash is not shown to provide the required protection; the uncommitted safety gate rejects promotion before switching or changing refs/files. The engineer reports all 22 creation scenarios passed individually. | safety gate pass; promotion blocked |
| T011 independent non-draft regressions | `bash .github/agents/orchestrator/scripts/start-new-feature.tests.sh` passed clean-master, sequential, dirty-worktree, and wrong-branch scenarios. `powershell -NoProfile -ExecutionPolicy Bypass -File .github\skills\speckit-specify\scripts\initialize-feature.tests.ps1` passed 14 scenarios; the expected missing-template error was exercised. The existing behavior was already green, not initially failing. | pass |
| Current prerequisite and hooks check | `bash .specify/scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks` returned feature 018 and its required documents; `.specify/extensions.yml` is absent. | pass |
| Windows promotion capability investigation | On a temporary NTFS fixture, a PowerShell `FileShare.None` open blocked competing write, delete, file rename and directory rename; pre-existing writable handles and a writable mapping blocked the exclusive open. These probes do not establish safe handle-based no-replace rename across Git switch, hooks, reparse points, or other filesystems. No protected transaction has been implemented or proven. | limited evidence; promotion blocked |
| Full fixture pass | Each of 35 draft fixtures was run individually: 27 passed and 8 failed because the fail-closed gate prevented promotion and fault injection. `start-new-feature.tests.sh` passed four scenarios; `initialize-feature.tests.ps1` passed 14; `complete-feature.tests.sh` passed. Bash syntax, prerequisites, and `git diff --check` passed. Manual agent routing was not performed. | draft suite fail; regressions pass |
| Feature implementation and verification | Creation has scoped fixture coverage; promotion has an unresolved preservation failure. Complete acceptance criteria, integration, and manual verification remain outstanding. | not completed |
| Draft promotion routing (T014/T016) | `start-new-feature.sh` now routes `--draft DNNN` and positional `DNNN-short-name.md` references to `draft-feature.sh --promote`; orchestrator and quickstart documentation describe promotion and fail-closed behavior. Automated routing evidence and remaining fixture verification are not yet recorded as passing. | implementation added; verification pending |

**Next Gate**: Prove and implement a promotion transaction for a supported
platform/filesystem, with synchronization tests independent of `rm`. Retain
fail-closed behavior elsewhere; successful promotion, integration, and human
verification remain incomplete.
