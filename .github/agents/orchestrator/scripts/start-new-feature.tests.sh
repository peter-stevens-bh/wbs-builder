#!/usr/bin/env bash

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/../../../.." && pwd)"
TEMP="$(mktemp -d "${TMPDIR:-/tmp}/start-feature-tests.XXXXXX")"
trap 'rm -rf "$TEMP"' EXIT

assert() {
    if ! "$@"; then
        echo "Assertion failed: $*" >&2
        exit 1
    fi
}

new_fixture() {
    local name="$1"
    local path="$TEMP/$name"
    mkdir -p "$path"
    git -C "$path" init --initial-branch=master >/dev/null
    git -C "$path" config user.name "Feature Test"
    git -C "$path" config user.email "feature-test@example.invalid"
    git -C "$path" add .
    git -C "$path" commit -m Fixture >/dev/null
    printf '%s\n' "$path"
}

fixture="$(new_fixture clean)"
output="$(
    cd "$fixture"
    bash "$SCRIPT_DIR/start-new-feature.sh" --short-name "add-sibling" "Add sibling"
)"
assert test "$(git -C "$fixture" branch --show-current)" = "001-add-sibling"
assert test -f "$fixture/featurespecs/001-add-sibling.md"
assert test ! -s "$fixture/featurespecs/001-add-sibling.md"
assert test ! -e "$fixture/specs/001-add-sibling"
assert test ! -e "$fixture/.specify/feature.json"
assert grep -q '"FEATURE_NUM":"001"' <<<"$output"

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

fixture="$(new_fixture dirty)"
: >"$fixture/pending.txt"
if (
    cd "$fixture"
    bash "$SCRIPT_DIR/start-new-feature.sh" --short-name "dirty-check" "Dirty check"
) 2>/dev/null; then
    echo "Dirty worktree unexpectedly succeeded." >&2
    exit 1
fi
assert test "$(git -C "$fixture" branch --show-current)" = "master"
assert test -f "$fixture/pending.txt"

echo "All start-new-feature scenarios passed."
