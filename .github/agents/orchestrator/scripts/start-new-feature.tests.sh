#!/usr/bin/env bash

set -euo pipefail

# Keep fixture Git commands independent of the caller's repository and hooks.
while IFS='=' read -r name _; do
    case "$name" in GIT_*) unset "$name" ;; esac
done < <(env)
export GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL=/dev/null

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/../../../.." && pwd)"
TEMP="$(mktemp -d "${TMPDIR:-/tmp}/start-feature-tests.XXXXXX")"
trap 'rm -rf "$TEMP"' EXIT
mkdir "$TEMP/git-template"
export GIT_TEMPLATE_DIR="$TEMP/git-template"

assert() {
    if ! "$@"; then
        echo "Assertion failed: $*" >&2
        exit 1
    fi
}

new_fixture() {
    local name="$1"
    local path="$TEMP/$name"
    mkdir -p "$path" || return 1
    git -C "$path" init --initial-branch=master >/dev/null || return 1
    git -C "$path" config user.name "Feature Test" || return 1
    git -C "$path" config user.email "feature-test@example.invalid" || return 1
    git -C "$path" config commit.gpgsign false || return 1
    git -C "$path" add . || return 1
    git -C "$path" commit --allow-empty -m Fixture >/dev/null || return 1
    printf '%s\n' "$path"
}

scenario_clean_master() {
    local fixture head output
    # Clean master retains the existing feature-start behavior and parent commit.
    fixture="$(new_fixture clean)"
    head="$(git -C "$fixture" rev-parse HEAD)"
    output="$(
        cd "$fixture"
        bash "$SCRIPT_DIR/start-new-feature.sh" --short-name "add-sibling" "Add sibling"
    )"
    assert test "$(git -C "$fixture" branch --show-current)" = "001-add-sibling"
    assert test "$(git -C "$fixture" rev-parse HEAD)" = "$head"
    assert test -f "$fixture/featurespecs/001-add-sibling.md"
    assert test ! -s "$fixture/featurespecs/001-add-sibling.md"
    assert test ! -e "$fixture/specs/001-add-sibling"
    assert test ! -e "$fixture/.specify/feature.json"
    assert grep -q '"FEATURE_NUM":"001"' <<<"$output"
}

scenario_sequential() {
    local fixture output
    # Existing inputs continue to select the next feature number.
    fixture="$(new_fixture sequential)"
    mkdir -p "$fixture/specs/007-existing" "$fixture/featurespecs"
    : >"$fixture/featurespecs/013-existing-feature.md"
    git -C "$fixture" add .
    git -C "$fixture" commit -m "Existing features" >/dev/null
    output="$(
        cd "$fixture"
        bash "$SCRIPT_DIR/start-new-feature.sh" --short-name "display-name" "Display name"
    )"
    assert test "$(git -C "$fixture" branch --show-current)" = "014-display-name"
    assert test -f "$fixture/featurespecs/014-display-name.md"
    assert grep -q '"FEATURE_NUM":"014"' <<<"$output"
}

scenario_dirty() {
    local fixture head status
    # A dirty master remains rejected, without changing its work or refs.
    fixture="$(new_fixture dirty)"
    printf 'existing user work\n' >"$fixture/pending.txt"
    head="$(git -C "$fixture" rev-parse HEAD)"
    status="$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)"
    if (
        cd "$fixture"
        bash "$SCRIPT_DIR/start-new-feature.sh" --short-name "dirty-check" "Dirty check"
    ) 2>/dev/null; then
        echo "Dirty worktree unexpectedly succeeded." >&2
        exit 1
    fi
    assert test "$(git -C "$fixture" branch --show-current)" = "master"
    assert test "$(git -C "$fixture" rev-parse HEAD)" = "$head"
    assert test "$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)" = "$status"
    assert test "$(cat "$fixture/pending.txt")" = "existing user work"
    assert test "$(git -C "$fixture" for-each-ref --format='%(refname)' refs/heads/)" = "refs/heads/master"
}

scenario_wrong_branch() {
    local fixture head output
    # A clean non-master branch is rejected before creating a feature.
    fixture="$(new_fixture wrong-branch)"
    git -C "$fixture" switch -q -c existing-work
    head="$(git -C "$fixture" rev-parse HEAD)"
    if output="$(
        cd "$fixture"
        bash "$SCRIPT_DIR/start-new-feature.sh" --short-name "wrong-branch" "Wrong branch" 2>&1
    )"; then
        echo "Non-master feature start unexpectedly succeeded." >&2
        exit 1
    fi
    assert grep -qi 'master' <<<"$output"
    assert test "$(git -C "$fixture" branch --show-current)" = "existing-work"
    assert test "$(git -C "$fixture" rev-parse HEAD)" = "$head"
    assert test -z "$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)"
    assert test "$(git -C "$fixture" for-each-ref --format='%(refname)' refs/heads/)" = $'refs/heads/existing-work\nrefs/heads/master'
    assert test ! -e "$fixture/featurespecs/001-wrong-branch.md"
}

scenario_draft_reference_routing() {
    local fixture head status draft
    fixture="$(new_fixture draft-reference)"
    git -C "$fixture" switch -q -c working-branch
    mkdir -p "$fixture/featurespecs"
    draft="$fixture/featurespecs/D001-routing-draft.md"
    printf 'Routing draft bytes\r\n' >"$draft"
    head="$(git -C "$fixture" rev-parse HEAD)"
    status="$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)"

    if (
        cd "$fixture"
        bash "$SCRIPT_DIR/start-new-feature.sh" --draft D001
    ) >/dev/null 2>&1; then
        echo "Draft promotion unexpectedly succeeded on unproven protection." >&2
        exit 1
    fi

    assert test "$(git -C "$fixture" branch --show-current)" = "working-branch"
    assert test "$(git -C "$fixture" rev-parse HEAD)" = "$head"
    assert test "$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)" = "$status"
    assert test "$(cat "$draft")" = "Routing draft bytes"

    if (
        cd "$fixture"
        bash "$SCRIPT_DIR/start-new-feature.sh" D001-routing-draft.md
    ) >/dev/null 2>&1; then
        echo "Filename draft promotion unexpectedly succeeded on unproven protection." >&2
        exit 1
    fi
    assert test "$(git -C "$fixture" branch --show-current)" = "working-branch"
}

if [[ "$#" -gt 1 ]]; then
    echo "Usage: $0 [--list|scenario-name]" >&2
    exit 2
fi
if [[ "${1:-}" == "--list" ]]; then
    printf '%s\n' clean-master sequential dirty wrong-branch draft-reference-routing
    exit 0
fi
scenarios=("${1:-clean-master}")
if [[ "$#" -eq 0 ]]; then
    scenarios=(clean-master sequential dirty wrong-branch draft-reference-routing)
fi
for scenario in "${scenarios[@]}"; do
    case "$scenario" in
        clean-master) scenario_clean_master ;;
        sequential) scenario_sequential ;;
        dirty) scenario_dirty ;;
        wrong-branch) scenario_wrong_branch ;;
        draft-reference-routing) scenario_draft_reference_routing ;;
        *) echo "Unknown scenario: $scenario" >&2; exit 2 ;;
    esac
    printf 'PASS [%s]\n' "$scenario"
done
