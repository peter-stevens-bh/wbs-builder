# Research: Draft feature specifications

## Draft-number uniqueness

**Decision**: Use repository-local Git refs under
`refs/drafts/issued/DNNN` as the allocation registry, and merge that state with
draft filenames reachable in local/remote branch refs and any working-tree
draft file. Treat a number as issued if its ref exists or its draft form exists
anywhere in the repository-visible evidence set.

**Rationale**: A registry file checked out on only one branch would be invisible
to unmerged branches and could be lost or overwritten during switching. Git
refs are repository-local, survive branch switches, are visible across local
branches, and can be claimed atomically with `git update-ref`.

**Alternatives considered**: A tracked registry file was rejected because it
would require merge/commit choreography and could diverge across unmerged
branches. A global in-memory counter was rejected because it is not durable
or cross-process safe.

## Allocation and exhaustion

**Decision**: Start at D001 and issue `D(highest issued + 1)`. Exclude no issued
number. Fail clearly when D999 is the highest and no new number is available.

**Rationale**: This matches the existing feature numbering convention and
preserves never-reuse semantics. Before writing, atomically claim the candidate
ref. Write the draft from a complete staged string; if file creation fails,
leave the allocation ref intact rather than silently recycling it.

**Alternatives considered**: Lowest-gap reuse was rejected by the never-reuse
requirement. Timestamp or random IDs were rejected because they do not satisfy
the DNNN contract.

## Promotion branch safety

**Decision**: Promotion is not blocked by the current branch or dirty worktree
at the orchestrator level. It performs collision preflight, then invokes
normal Git switch/branch creation semantics (`git switch -c`) and stops on any
Git error that indicates the switch cannot be performed safely.

**Rationale**: Git is the authority for overwrite/conflict safety. No
`--force`, checkout discard, stash, cleanup, or reset is allowed.

**Alternatives considered**: An explicit dirty-worktree check was rejected
because it would incorrectly block otherwise safe promotions. A pre-check
copy/stash strategy was rejected because it could alter or lose user work.

## Partial promotion failure

**Decision**: Preflight feature number and target filename first. Create the
branch through Git, preserve the draft, and only then attempt the no-clobber
rename. If branch creation succeeds and rename fails, leave both the branch
and draft unchanged and report the branch name, draft path, target path, exact
collision/failure reason, and a manual recovery command.

**Rationale**: This is the only safe behavior for a failure between branch
creation and draft renaming. It does not roll back user work or overwrite a
race-created file.

**Alternatives considered**: Automatic switch-back or rollback was rejected
because it could hide the partially created state or conflict with carried
dirty work.

## Draft reference resolution

**Decision**: Accept exactly a `DNNN` number or a filename matching
`DNNN-short-name.md`. Ambiguous filenames, unknown numbers, and missing
resolution fail before branch creation.

**Rationale**: Explicit resolution avoids guessing and protects the draft
from accidental promotion.

## Template

**Decision**: A draft contains four sections:

```markdown
# Abstract
# User story
# Acceptance criteria
# Open questions
```

The supplied abstract is inserted in Abstract. The remaining sections contain
small placeholders for details not supplied. No section from the template is
silently omitted.
