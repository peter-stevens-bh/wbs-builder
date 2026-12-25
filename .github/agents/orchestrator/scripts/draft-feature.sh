#!/usr/bin/env bash

set -euo pipefail

# Create a draft: bash .github/agents/orchestrator/scripts/draft-feature.sh -- "Feature abstract"
# Pass the abstract as one safely shell-quoted argument. Supply
# --short-name <2-4-word-name> before -- only when explicitly requested.
usage() {
    echo "Usage: $0 [--short-name <2-4-word-name>] [--] <feature abstract>" >&2
    exit 1
}

short_name=""
short_name_supplied=false
args=()
while [ "$#" -gt 0 ]; do
    case "$1" in
        --short-name)
            [ "$#" -ge 2 ] || usage
            short_name="$2"
            short_name_supplied=true
            shift 2
            ;;
        --help|-h) usage ;;
        --)
            shift
            args+=("$@")
            break
            ;;
        *)
            args+=("$1")
            shift
            ;;
    esac
done

abstract="${args[*]}"
if [ -z "${abstract//[[:space:]]/}" ]; then
    echo "Error: a nonempty abstract is required." >&2
    exit 1
fi

if [ "$short_name_supplied" = false ]; then
    short_name="$(
        printf '%s' "$abstract" |
            LC_ALL=C tr '[:upper:]' '[:lower:]' |
            LC_ALL=C tr -cs '[:alnum:]' '-' |
            sed 's/^-//; s/-$//' |
            awk -F- '{ limit = NF < 4 ? NF : 4; for (i = 1; i <= limit; i++) printf "%s%s", (i == 1 ? "" : "-"), $i; print "" }'
    )"
    if [ -z "$short_name" ]; then
        short_name="draft-feature"
    elif [[ "$short_name" != *-* ]]; then
        short_name="$short_name-feature"
    fi
fi
if ! [[ "$short_name" =~ ^[a-z0-9]+(-[a-z0-9]+){1,3}$ ]]; then
    echo "Error: short name must contain 2-4 hyphenated words: '$short_name'." >&2
    exit 1
fi

root="$(git rev-parse --show-toplevel)" || {
    echo "Error: could not find the Git worktree." >&2
    exit 1
}
cd -- "$root"
head_commit="$(git rev-parse --verify 'HEAD^{commit}')" || {
    echo "Error: could not resolve the current HEAD commit." >&2
    exit 1
}

highest=0
consider_number() {
    local value=$((10#$1))
    if [ "$value" -gt "$highest" ]; then
        highest="$value"
    fi
}

# Git quotes paths containing unusual characters; the fixed ASCII prefix and
# suffix still identify direct draft entries without splitting on whitespace.
tree_pattern='^"?featurespecs/D([0-9]{3})-[^/]*\.md"?$'
scan_evidence() {
    local refs ref entries entry path name
    highest=0
    refs="$(git for-each-ref --format='%(refname)' refs/heads/ refs/remotes/ refs/drafts/issued/)" || {
        echo "Error: could not scan Git refs for draft evidence." >&2
        return 1
    }
    while IFS= read -r ref; do
        case "$ref" in
            refs/drafts/issued/*)
                if [[ "$ref" =~ ^refs/drafts/issued/D([0-9]{3})$ ]]; then
                    consider_number "${BASH_REMATCH[1]}"
                fi
                ;;
            refs/heads/*|refs/remotes/*)
                entries="$(git -c core.quotePath=true ls-tree -r --name-only "$ref" -- featurespecs/)" || {
                    echo "Error: could not scan draft evidence in $ref." >&2
                    return 1
                }
                while IFS= read -r entry; do
                    if [[ "$entry" =~ $tree_pattern ]]; then
                        consider_number "${BASH_REMATCH[1]}"
                    fi
                done <<< "$entries"
                ;;
        esac
    done <<< "$refs"

    shopt -s nullglob
    for path in featurespecs/D[0-9][0-9][0-9]-*.md; do
        name="${path##*/}"
        consider_number "${name:1:3}"
    done
    shopt -u nullglob
}

# A failed compare-and-create is retried only when another process has
# claimed the candidate, or when Git reports a transient ref lock. The latter
# is bounded so a stale lock or permanent error cannot cause an endless loop.
lock_retries=0
while :; do
    scan_evidence || exit 1
    if [ "$highest" -ge 999 ]; then
        echo "Error: draft number range exhausted (D999 has been issued)." >&2
        exit 1
    fi
    number="$(printf 'D%03d' "$((highest + 1))")"
    ref="refs/drafts/issued/$number"
    if claim_error="$(git update-ref "$ref" "$head_commit" "" 2>&1)"; then
        break
    fi
    candidate_refs="$(git for-each-ref --format='%(refname)' "$ref")" || {
        echo "Error: could not check the failed claim for $ref." >&2
        printf '%s\n' "$claim_error" >&2
        exit 1
    }
    if [[ "$candidate_refs" == "$ref" ]]; then
        lock_retries=0
        continue
    fi
    if [[ "$claim_error" == *".lock"* && "$claim_error" == *"File exists"* ]] &&
        [ "$lock_retries" -lt 20 ]; then
        lock_retries=$((lock_retries + 1))
        sleep 0.1
        continue
    fi
    echo "Error: could not claim draft number $number." >&2
    printf '%s\n' "$claim_error" >&2
    exit 1
done

filename="$number-$short_name.md"
path="featurespecs/$filename"
if ! mkdir -p -- featurespecs; then
    echo "Error: could not create $path; $number remains issued." >&2
    exit 1
fi
if ! (
    set -o noclobber
    printf '# Abstract\n\n%s\n\n# User story\n\n[Describe the user story.]\n\n# Acceptance criteria\n\n[Define acceptance criteria.]\n\n# Open questions\n\n[List open questions.]\n' \
        "$abstract" > "$path"
); then
    echo "Error: could not create or write $path without clobbering; $number remains issued." >&2
    exit 1
fi

printf 'Created %s: %s (%s)\n' "$number" "$filename" "$path"
