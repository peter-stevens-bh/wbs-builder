# Quickstart: Draft feature specifications

## Automated

Run the existing workflow initializer tests after implementation:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .github\skills\speckit-specify\scripts\initialize-feature.tests.ps1
```

Add and run focused Bash/PowerShell fixture scenarios for draft creation and
promotion. Also run:

```powershell
bash .specify/scripts/bash/check-prerequisites.sh --json
git diff --check
```

Run Rust commands only if implementation changes repository application source.

## Required creation scenarios

1. Create D001 from an abstract; inspect exact Abstract text and all four
   template sections.
2. Create D002 and verify D001 is not reused.
3. Simulate D999 issued; verify the next request fails with exhaustion.
4. Exercise allocation refs and draft files on separate unmerged branches.
5. Verify a creation write failure does not recycle the allocated number.
6. Verify a filename or ref collision stops without overwriting.

## Required promotion scenarios

1. Promote `D001` and `D001-short-name.md` successfully.
2. Start from a feature branch and from a dirty worktree while Git permits a
   safe switch.
3. Reject an unsafe switch and verify existing files/work remain unchanged.
4. Verify branch collision and target-file collision fail before switch.
5. Simulate rename failure after branch creation; verify the draft remains,
   the target is untouched, the branch remains, and recovery steps are emitted.
6. Verify successful promotion preserves the draft contents byte-for-byte.
7. Verify the promoted draft number is never reused on another branch.

Promotion routing is available with either:

```powershell
bash .github/agents/orchestrator/scripts/start-new-feature.sh --draft D001
bash .github/agents/orchestrator/scripts/start-new-feature.sh D001-short-name.md
```

The promotion command fails closed on a platform or filesystem without proven
concurrent source-replacement protection. In that case, it must not switch
branches, claim refs, or remove the source draft.

## Existing behavior scenarios

1. Start a feature without a draft on master with a clean worktree.
2. Confirm wrong-branch and dirty-worktree safeguards remain unchanged.
