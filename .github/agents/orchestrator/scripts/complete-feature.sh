#!/usr/bin/env bash

set -euo pipefail

usage() {
    echo "Usage: $0 --confirm-complete [--feature <NNN-short-name>] [--dry-run]" >&2
    exit 1
}

CONFIRM_COMPLETE=false
FEATURE=""
DRY_RUN=false

while [ "$#" -gt 0 ]; do
    case "$1" in
        --confirm-complete)
            CONFIRM_COMPLETE=true
            shift
            ;;
        --feature)
            [ "$#" -ge 2 ] || usage
            FEATURE="$2"
            shift 2
            ;;
        --dry-run)
            DRY_RUN=true
            shift
            ;;
        --help|-h)
            usage
            ;;
        *)
            usage
            ;;
    esac
done

[ "$CONFIRM_COMPLETE" = true ] || {
    echo "Error: explicit --confirm-complete is required." >&2
    exit 1
}

ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || {
    echo "Error: this command must run inside a Git repository." >&2
    exit 1
}
cd "$ROOT"

branch="$(git branch --show-current)"
if [ "$branch" = "master" ]; then
    echo "Error: feature completion must run from a feature branch, not master." >&2
    exit 1
fi
if [ -n "$FEATURE" ] && [ "$branch" != "$FEATURE" ]; then
    echo "Error: requested feature '$FEATURE' does not match branch '$branch'." >&2
    exit 1
fi

pending="$(git status --porcelain --untracked-files=all)"
if [ -n "$pending" ]; then
    echo "Error: feature worktree must be clean before completion:" >&2
    printf '%s\n' "$pending" >&2
    exit 1
fi

if [ "$(git rev-list --count "master..$branch")" -eq 0 ]; then
    echo "Error: feature branch '$branch' has no commits ahead of master." >&2
    exit 1
fi

abstract="$ROOT/specs/$branch/abstract.md"
brief="$ROOT/featurespecs/$branch.md"

if [ -f "$abstract" ]; then
    grep -Eq '^\*\*Status\*\*: (Complete|Completed)' "$abstract" || {
        echo "Error: $abstract does not declare Complete status." >&2
        exit 1
    }
    grep -Eq '^- \[[xX]\] Implementation completed' "$abstract" || {
        echo "Error: implementation completion is not checked in $abstract." >&2
        exit 1
    }
    grep -Eq '^- \[[xX]\] Integration verified' "$abstract" || {
        echo "Error: integration verification is not checked in $abstract." >&2
        exit 1
    }
    grep -Eq '^- \[[xX]\] Manual verification completed' "$abstract" || {
        echo "Error: manual verification is not checked in $abstract." >&2
        exit 1
    }
elif [ -f "$brief" ]; then
    grep -Eq '^Status: Complete\.?$' "$brief" || {
        echo "Error: $brief does not declare Status: Complete." >&2
        exit 1
    }
else
    echo "Error: no matching feature artifact found for '$branch'." >&2
    exit 1
fi

feature_tip="$(git rev-parse --verify "refs/heads/$branch^{commit}")"
master_tip="$(git rev-parse --verify 'refs/heads/master^{commit}')"
base="$(git merge-base --all "$master_tip" "$feature_tip")" || {
    echo "Error: master and '$branch' have no merge base." >&2
    exit 1
}
if [[ "$base" == *$'\n'* ]]; then
    echo "Error: master and '$branch' have multiple merge bases; squash cannot proceed safely." >&2
    exit 1
fi
if ! merge_preflight="$(git merge-tree --write-tree "$master_tip" "$feature_tip")"; then
    echo "Error: merge preflight failed; resolve conflicts before completing '$branch'." >&2
    printf '%s\n' "$merge_preflight" >&2
    exit 1
fi

if [ "$DRY_RUN" = true ]; then
    printf '{"BRANCH":"%s","TARGET":"master","READY":true}\n' "$branch"
    exit 0
fi

git switch master >/dev/null
master_pending="$(git status --porcelain --untracked-files=all)"
if [ -n "$master_pending" ]; then
    echo "Error: master became dirty; merge aborted:" >&2
    printf '%s\n' "$master_pending" >&2
    exit 1
fi

if [ "$(git rev-parse HEAD)" != "$master_tip" ]; then
    echo "Error: master changed during completion; retry before squashing." >&2
    exit 1
fi

subject="${branch//-/ } implemented"
squashed="$(
    printf '%s\n\n%s\n' "$subject" \
        "Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>" |
        git commit-tree "$feature_tip^{tree}" -p "$base"
)"
git update-ref -m "squash $branch for feature completion" \
    "refs/heads/$branch" "$squashed" "$feature_tip" || {
    echo "Error: '$branch' changed during completion; squash was not applied." >&2
    exit 1
}

if ! git merge --no-ff "$branch" -m "Merge $branch feature"$'\n\n'"Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>"; then
    if git update-ref -m "restore $branch after failed completion" \
        "refs/heads/$branch" "$feature_tip" "$squashed"; then
        echo "Error: merge failed; '$branch' was restored to its original tip. Inspect the master worktree before retrying." >&2
    else
        echo "Error: merge failed and '$branch' changed; its original tip was $feature_tip." >&2
    fi
    exit 1
fi

remaining="$(git status --porcelain --untracked-files=all)"
if [ -n "$remaining" ]; then
    echo "Error: master is not clean after merge:" >&2
    printf '%s\n' "$remaining" >&2
    exit 1
fi

printf '{"BRANCH":"%s","MERGED":"master","COMMIT":"%s","CLEAN":true}\n' \
    "$branch" "$(git rev-parse --short HEAD)"
