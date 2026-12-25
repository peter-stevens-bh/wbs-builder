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

git merge --no-ff "$branch" -m "Merge $branch feature"$'\n\n'"Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>"

remaining="$(git status --porcelain --untracked-files=all)"
if [ -n "$remaining" ]; then
    echo "Error: master is not clean after merge:" >&2
    printf '%s\n' "$remaining" >&2
    exit 1
fi

printf '{"BRANCH":"%s","MERGED":"master","COMMIT":"%s","CLEAN":true}\n' \
    "$branch" "$(git rev-parse --short HEAD)"
