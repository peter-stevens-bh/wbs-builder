# Contract: Draft feature specification workflow

## Create from abstract

**Trigger**

The orchestrator receives `create start of new feature spec` and a non-empty
abstract.

**Effect**

1. Scan local and remote repository-visible draft evidence and issued refs.
2. Calculate the next DNNN number sequentially.
3. Reject with a clear exhausted-range error when D999 is consumed.
4. Claim the issued-ref candidate.
5. Create `featurespecs/DNNN-short-name.md` with:
   - Abstract containing the supplied abstract
   - User story placeholder
   - Acceptance criteria placeholders
   - Open questions placeholders

**Success output**: created DNNN number, filename, and relative path.

**Failure output**: no reuse of an allocated number, no overwrite, and a clear
reason for collision, range exhaustion, or file-write failure.

## Promote from reference

**References**

- `DNNN`
- `DNNN-short-name.md`

**Effect**

1. Resolve exactly one draft.
2. Compute the next numbered feature identity using existing feature
   numbering rules.
3. Preflight all feature branch and target filename collisions.
4. Invoke Git switch/branch creation from the current branch/HEAD. Dirty
   worktrees are allowed; Git decides whether switching is safe.
5. Rename the draft to `featurespecs/NNN-short-name.md` with no-clobber
   semantics, preserving exact content.

**Success output**: feature number, branch name, source draft, target file,
and current branch.

**Failure output**

- Unsafe Git switch: report that no files or work were overwritten and leave
  the original branch/worktree as Git reports it.
- Collision: report existing branch or file and leave existing work unchanged.
- Partial rename failure after branch creation: leave the created branch
  intact, leave the draft at its original path, do not overwrite the target,
  and print recovery steps.

## Non-draft behavior

Starting a feature without a draft reference must follow the existing
`initialize-feature.ps1`/Spec Kit behavior. The promotion-only any-branch and
dirty-worktree rules do not weaken existing clean-master initialization
safeguards.
