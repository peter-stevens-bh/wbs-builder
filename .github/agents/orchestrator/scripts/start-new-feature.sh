#!/usr/bin/env bash

set -euo pipefail

usage() {
    echo "Usage: $0 [--short-name <2-4-word-name>] <feature abstract>" >&2
    echo "       $0 --draft <DNNN|DNNN-short-name.md>" >&2
    exit 1
}

SHORT_NAME=""
ARGS=()
DRAFT_REFERENCE=""
while [ "$#" -gt 0 ]; do
    case "$1" in
        --short-name)
            [ "$#" -ge 2 ] || usage
            SHORT_NAME="$2"
            shift 2
            ;;
        --draft)
            [ "$#" -ge 2 ] || usage
            DRAFT_REFERENCE="$2"
            shift 2
            ;;
        D[0-9][0-9][0-9]|D[0-9][0-9][0-9]-*.md)
            [ -z "$DRAFT_REFERENCE" ] || usage
            DRAFT_REFERENCE="$1"
            shift
            ;;
        --help|-h)
            usage
            ;;
        *)
            ARGS+=("$1")
            shift
            ;;
    esac
done

if [ -n "$DRAFT_REFERENCE" ]; then
    exec bash "$(dirname -- "$0")/draft-feature.sh" --promote "$DRAFT_REFERENCE"
fi

DESCRIPTION="${ARGS[*]}"
[ -n "${DESCRIPTION//[[:space:]]/}" ] || usage

ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || {
    echo "Error: this command must run inside a Git repository." >&2
    exit 1
}
cd "$ROOT"

branch="$(git branch --show-current)"
if [ "$branch" != "master" ]; then
    echo "Error: new features require master; current branch is '$branch'." >&2
    exit 1
fi

pending="$(git status --porcelain --untracked-files=all)"
if [ -n "$pending" ]; then
    echo "Error: new features require a clean worktree:" >&2
    printf '%s\n' "$pending" >&2
    exit 1
fi

if [ -z "$SHORT_NAME" ]; then
    SHORT_NAME="$(
        printf '%s' "$DESCRIPTION" |
            tr '[:upper:]' '[:lower:]' |
            sed 's/[^[:alnum:]]\+/-/g; s/^-//; s/-$//'
    )"
    SHORT_NAME="$(
        printf '%s\n' "$SHORT_NAME" |
            awk -F- '{ limit = NF < 4 ? NF : 4; for (i = 1; i <= limit; i++) printf "%s%s", (i == 1 ? "" : "-"), $i; print "" }'
    )"
fi

if ! [[ "$SHORT_NAME" =~ ^[a-z0-9]+(-[a-z0-9]+){1,3}$ ]]; then
    echo "Error: short name must contain 2-4 hyphenated words: '$SHORT_NAME'." >&2
    exit 1
fi

highest=0
for input in "$ROOT"/specs/[0-9][0-9][0-9]* "$ROOT"/featurespecs/[0-9][0-9][0-9]*; do
    [ -e "$input" ] || continue
    name="$(basename "$input")"
    number="${name%%-*}"
    [[ "$number" =~ ^[0-9]+$ ]] || continue
    value=$((10#$number))
    [ "$value" -gt "$highest" ] && highest="$value"
done

feature_number="$(printf '%03d' "$((highest + 1))")"
branch_name="$feature_number-$SHORT_NAME"
feature_input="$ROOT/featurespecs/$branch_name.md"

if git show-ref --verify --quiet "refs/heads/$branch_name" ||
    git for-each-ref --format='%(refname)' refs/remotes |
        grep -qE "/$branch_name$"; then
    echo "Error: feature branch '$branch_name' already exists." >&2
    exit 1
fi
if [ -e "$feature_input" ]; then
    echo "Error: feature input already exists: $feature_input" >&2
    exit 1
fi

git switch -c "$branch_name" >/dev/null
mkdir -p "$ROOT/featurespecs"
: >"$feature_input"

printf '{"BRANCH_NAME":"%s","FEATURE_NUM":"%s","FEATURESPECS_FILE":"%s","PROVISIONAL":true}\n' \
    "$branch_name" "$feature_number" "$feature_input"
