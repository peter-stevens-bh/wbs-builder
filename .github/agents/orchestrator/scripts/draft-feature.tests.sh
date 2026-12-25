#!/usr/bin/env bash

set -euo pipefail

# Do not let the caller's Git environment or configuration redirect fixture
# commands into another repository or install hooks into a fixture.
while IFS='=' read -r name _; do
    case "$name" in
        GIT_*) unset "$name" ;;
    esac
done < <(env)
export GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL=/dev/null

TEMP="$(mktemp -d "${TMPDIR:-/tmp}/draft-feature-tests.XXXXXX")"
TEMP="$(cd "$TEMP" && pwd -P)"
trap 'rm -rf -- "$TEMP"' EXIT
mkdir -- "$TEMP/git-template"
export GIT_TEMPLATE_DIR="$TEMP/git-template"

assert_fixture_path() {
    local path root
    path="$(cd -- "$1" && pwd -P)" || return 1
    case "$path" in
        "$TEMP"/*) ;;
        *) echo "Not a temporary fixture: $1" >&2; return 1 ;;
    esac
    root="$(git -C "$path" rev-parse --show-toplevel)" || return 1
    root="$(cd -- "$root" && pwd -P)" || return 1
    case "$root" in
        "$TEMP"/*) ;;
        *) echo "Not a temporary Git repository: $1" >&2; return 1 ;;
    esac
}

fixture_path() {
    case "$1" in
        ''|*[!a-zA-Z0-9_-]*)
            echo "Invalid fixture name: $1" >&2
            return 1
            ;;
    esac
    printf '%s/%s\n' "$TEMP" "$1"
}

new_fixture() {
    local path
    path="$(fixture_path "$1")" || return 1
    mkdir -- "$path" || return 1
    git -C "$path" init -q --initial-branch=master || return 1
    git -C "$path" config user.name "Feature Test" || return 1
    git -C "$path" config user.email "feature-test@example.invalid" || return 1
    git -C "$path" config commit.gpgsign false || return 1
    git -C "$path" commit -q --allow-empty -m Fixture || return 1
    printf '%s\n' "$path"
}

new_worktree() {
    local fixture="$1" path
    assert_fixture_path "$fixture" || return 1
    path="$(fixture_path "$2")" || return 1
    git -C "$fixture" worktree add -q -b "$3" "$path" HEAD || return 1
    printf '%s\n' "$path"
}

assert_branch() {
    local fixture="$1" expected="$2" actual
    assert_fixture_path "$fixture" || return 1
    actual="$(git -C "$fixture" symbolic-ref --quiet --short HEAD)" || return 1
    if [[ "$actual" != "$expected" ]]; then
        printf 'Expected branch %s, got %s\n' "$expected" "$actual" >&2
        return 1
    fi
}

assert_worktree_status() {
    local fixture="$1" expected="$2" actual
    assert_fixture_path "$fixture" || return 1
    actual="$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)" || return 1
    if [[ "$actual" != "$expected" ]]; then
        printf 'Expected worktree status [%s], got [%s]\n' "$expected" "$actual" >&2
        return 1
    fi
}

assert_output_contains() {
    if [[ "$1" != *"$2"* ]]; then
        printf 'Output does not contain [%s]: [%s]\n' "$2" "$1" >&2
        return 1
    fi
}

assert_file_bytes() {
    if ! cmp -s -- "$1" "$2"; then
        printf 'File bytes differ: %s and %s\n' "$1" "$2" >&2
        return 1
    fi
}
