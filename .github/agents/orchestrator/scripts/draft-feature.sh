#!/usr/bin/env bash

set -euo pipefail

# Create a draft: bash .github/agents/orchestrator/scripts/draft-feature.sh -- "Feature abstract"
# Pass the abstract as one safely shell-quoted argument. Supply
# --short-name <2-4-word-name> before -- only when explicitly requested.
usage() {
    echo "Usage: $0 [--short-name <2-4-word-name>] [--] <feature abstract>" >&2
    echo "       $0 --promote <DNNN|DNNN-short-name.md>" >&2
    exit 1
}

promote_draft() {
    local reference="$1" root source name suffix number branch target input base value
    local highest=0 ref remote current original_head link_error claim_error path
    local -a matches=()

    if [[ "$reference" =~ ^D[0-9]{3}$ && "$reference" != D000 ]]; then
        :
    elif [[ "$reference" =~ ^D[0-9]{3}-[a-z0-9]+(-[a-z0-9]+){1,3}\.md$ &&
            "$reference" != D000-* ]]; then
        :
    else
        echo "Error: invalid draft reference: $reference." >&2
        return 1
    fi

    root="$(git rev-parse --show-toplevel)" || return 1
    cd -- "$root" || return 1
    if [[ -L featurespecs || ! -d featurespecs ]]; then
        echo "Error: featurespecs must be an existing directory, not a symlink." >&2
        return 1
    fi

    shopt -s nullglob
    if [[ "$reference" =~ ^D[0-9]{3}$ ]]; then
        for path in featurespecs/"$reference"-*.md; do
            matches+=("$path")
        done
    elif [[ -e "featurespecs/$reference" || -L "featurespecs/$reference" ]]; then
        matches+=("featurespecs/$reference")
    fi
    shopt -u nullglob
    if [ "${#matches[@]}" -eq 0 ]; then
        echo "Error: draft not found: $reference." >&2
        return 1
    fi
    if [ "${#matches[@]}" -ne 1 ]; then
        echo "Error: ambiguous draft reference: $reference matches multiple files." >&2
        return 1
    fi
    source="${matches[0]}"
    name="${source##*/}"
    if [[ ! "$name" =~ ^D[0-9]{3}-[a-z0-9]+(-[a-z0-9]+){1,3}\.md$ ||
          -L "$source" || ! -f "$source" ]]; then
        echo "Error: draft is not a valid regular file: $source." >&2
        return 1
    fi
    suffix="${name:5}"

    # Match start-new-feature.sh: only numbered worktree inputs, not branches,
    # determine the next identity.
    for input in specs/[0-9][0-9][0-9]* featurespecs/[0-9][0-9][0-9]*; do
        [[ -e "$input" || -L "$input" ]] || continue
        base="${input##*/}"
        number="${base%%-*}"
        [[ "$number" =~ ^[0-9]+$ ]] || continue
        value=$((10#$number))
        if [ "$value" -gt "$highest" ]; then
            highest="$value"
        fi
    done
    number="$(printf '%03d' "$((highest + 1))")"
    branch="$number-${suffix%.md}"
    target="featurespecs/$number-$suffix"
    ref="refs/drafts/issued/${name:0:4}"

    if git show-ref --verify --quiet "refs/heads/$branch"; then
        echo "Error: feature branch already exists: $branch." >&2
        return 1
    fi
    remote="$(git for-each-ref --format='%(refname)' refs/remotes/)" || {
        echo "Error: could not check remote branch collisions." >&2
        return 1
    }
    while IFS= read -r path; do
        case "$path" in
            */"$branch")
                echo "Error: feature branch already exists: $path." >&2
                return 1
                ;;
        esac
    done <<< "$remote"
    if [[ -e "$target" || -L "$target" ]]; then
        echo "Error: feature target already exists: $target." >&2
        return 1
    fi

    # No platform or filesystem currently proves protection against concurrent
    # source replacement; fail before switching branches or changing refs.
    echo "Error: promotion unavailable: protection against concurrent source replacement is unproven." >&2
    return 1

    current="$(git symbolic-ref --quiet --short HEAD || :)"
    original_head="$(git rev-parse --verify 'HEAD^{commit}')" || return 1

    promotion_recovery() {
        echo "Recovery: inspect branch $branch, draft $source, and target $target." >&2
        echo "Resolve the reported failure manually; do not overwrite either file." >&2
        echo "Inspect the worktree with: git status --short" >&2
        if [ -n "$current" ]; then
            printf 'If safe, return to the original branch with: git switch -- %q\n' "$current" >&2
        else
            printf 'If safe, return to the original commit with: git switch --detach %q\n' "$original_head" >&2
        fi
    }

    if ! git switch -c "$branch"; then
        echo "Error: Git switch failed; no files were intentionally overwritten." >&2
        # A failing post-checkout hook can return failure after Git switched.
        if [[ "$(git symbolic-ref --quiet --short HEAD || :)" == "$branch" ]] ||
            git show-ref --verify --quiet "refs/heads/$branch"; then
            promotion_recovery
        fi
        return 1
    fi

    # Legacy drafts may predate the allocation registry. Preserve an existing
    # ref unchanged, or claim it before removing the last draft filename.
    if ! git show-ref --verify --quiet "$ref"; then
        if ! claim_error="$(git update-ref "$ref" "$original_head" "" 2>&1)"; then
            if ! git show-ref --verify --quiet "$ref"; then
                echo "Error: could not retain issued draft ref $ref: $claim_error" >&2
                promotion_recovery
                return 1
            fi
        fi
    fi

    # Hard-link creation fails atomically if any target exists, including a
    # dangling symlink or directory. -T prevents linking inside a directory.
    # Never remove the link on failure: it might have been changed by a user.
    if [[ -L featurespecs || -L "$source" || ! -f "$source" ]]; then
        echo "Error: draft or directory changed before promotion: $source." >&2
        promotion_recovery
        return 1
    fi
    if ! link_error="$(ln -T -- "$source" "$target" 2>&1)"; then
        echo "Error: no-clobber rename failed (target may exist): $link_error" >&2
        promotion_recovery
        return 1
    fi
    if [[ -L "$source" || -L "$target" || ! -f "$source" || ! -f "$target" ||
          ! "$source" -ef "$target" ]]; then
        echo "Error: draft or target changed during rename; both paths were retained." >&2
        promotion_recovery
        return 1
    fi
    if ! rm -- "$source"; then
        echo "Error: could not remove source after linking; target and draft remain." >&2
        promotion_recovery
        return 1
    fi
    printf 'Promoted %s to feature %s on branch %s: %s -> %s (current branch: %s)\n' \
        "${name:0:4}" "$number" "$branch" "$source" "$target" "$branch"
}

if [[ "${1:-}" == --promote ]]; then
    [ "$#" -eq 2 ] || usage
    promote_draft "$2"
    exit $?
fi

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
