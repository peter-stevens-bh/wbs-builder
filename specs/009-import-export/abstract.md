# Feature Abstract: import-export

**Feature Number**: `009`

**Short Name**: `import-export`

**Feature Branch**: `009-import-export`

**Status**: Ready for Implementation

**Spec**: [spec.md](./spec.md)

## Abstract

Open and save complete, versioned WBS data in JSON, XML, and YAML formats.
Native files are opened and saved through the File menu with whole-file
validation, UUID and consistency checks, all-or-nothing replacement, and
unsaved-current-WBS protection. Excel Import remains a separate, Excel-only
workflow.

## Progress

- [x] Requirements agreed
- [x] Specification clarified
- [x] Plan created
- [x] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

## Acceptance Criteria Summary

- File > Open accepts native JSON, XML, YAML, and YML files; File > Import
  remains Excel-only.
- File > Save and File > Save As save complete versioned WBS data in native
  formats; no separate Export workflow is introduced.
- Each native file is fully read, parsed, and validated before replacement.
  Invalid, unreadable, or inconsistent files leave the current WBS unchanged.
- Valid files replace work packages and attribute definitions together.
- Missing, invalid, or same-kind duplicate UUIDs are rejected; UUID identities
  are preserved and cross-kind equality alone is not rejected.
- Unsupported or invalid schema versions are rejected without changing current
  data.
- Empty WBS files are valid for both Save and Open.
- An unsaved WBS triggers Save/Don't Save/Cancel before Open. After a
  successful save, the user explicitly chooses Continue Opening or Stop After
  Saving. Save cancellation or failure stops Open and preserves the unsaved WBS.

## Notes

- The user explicitly approved the full scope and acceptance criteria on
  2026-12-23.
- The full Spec Kit route is required because the feature covers
  persistence/schema versioning, three native formats, file I/O, consistency
  validation and replacement, and native/browser workflows. Workflow-triage
  hard escalation applies.
- Migration of older schema versions, Excel save/export, and automatic repair
  of invalid files are deferred.
- The plan now documents import/save ownership, one-way dependency flow, and
  the eleven-step independently testable implementation sequence.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User explicitly approved the complete proposed scope and acceptance criteria on 2026-12-23 | pass |
| Specification clarified | [spec.md](./spec.md), [legacy-input.md](./legacy-input.md), and the approved decisions establish complete product scope with no unresolved blocking ambiguity. | pass |
| UX behavior | Dirty Open prompts before the picker; unnamed Save follows Save As; the continuation prompt uses Continue Opening / Stop After Saving; browser Blob handoff remains dirty and cannot continue Open. | pass |
| Plan created | [plan.md](./plan.md), [research.md](./research.md), [data-model.md](./data-model.md), [native-file-contract.md](./contracts/native-file-contract.md), and [quickstart.md](./quickstart.md) now cover the approved UX and architecture, including browser Blob filename/format selection. | pass |
| Tasks created | [tasks.md](./tasks.md) covers all three user stories, each acceptance criterion, focused red-green increments, dependencies, and native/browser verification. | pass |

**Next Gate**: Begin T001 and the focused test-first persistence foundation.

Check milestones only with supporting evidence. Preserve feature identity.
Reopen affected milestones when scope or implementation changes invalidate
their evidence. Missing verification environments are not passes.
