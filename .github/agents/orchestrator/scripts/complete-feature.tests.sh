#!/usr/bin/env bash

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TEMP="$(mktemp -d "${TMPDIR:-/tmp}/complete-feature-tests.XXXXXX")"
trap 'rm -rf "$TEMP"' EXIT

new_fixture() {
    local name="$1"
    local path="$TEMP/$name"
    mkdir -p "$path"
    git -C "$path" init --initial-branch=master >/dev/null
    git -C "$path" config user.name "Feature Test"
    git -C "$path" config user.email "feature-test@example.invalid"
    git -C "$path" config commit.gpgsign false
    mkdir -p "$path/featurespecs"
    : >"$path/featurespecs/existing.md"
    git -C "$path" add .
    git -C "$path" commit -m Base >/dev/null
    printf '%s\n' "$path"
}

fixture="$(new_fixture complete)"
git -C "$fixture" switch -c 001-complete >/dev/null
cat >"$fixture/featurespecs/001-complete.md" <<'EOF'
Approved feature

Status: Complete.
EOF
git -C "$fixture" add .
git -C "$fixture" commit -m Feature >/dev/null
output="$(
    cd "$fixture"
    bash "$SCRIPT_DIR/complete-feature.sh" --confirm-complete
)"
test "$(git -C "$fixture" branch --show-current)" = "master"
test -z "$(git -C "$fixture" status --porcelain --untracked-files=all)"
grep -q '"CLEAN":true' <<<"$output"

fixture="$(new_fixture dirty)"
git -C "$fixture" switch -c 001-dirty >/dev/null
cat >"$fixture/featurespecs/001-dirty.md" <<'EOF'
Status: Complete.
EOF
git -C "$fixture" add .
git -C "$fixture" commit -m Feature >/dev/null
: >"$fixture/pending.txt"
if (
    cd "$fixture"
    bash "$SCRIPT_DIR/complete-feature.sh" --confirm-complete
) 2>/dev/null; then
    echo "Dirty completion unexpectedly succeeded." >&2
    exit 1
fi
test "$(git -C "$fixture" branch --show-current)" = "001-dirty"

fixture="$(new_fixture incomplete)"
git -C "$fixture" switch -c 001-incomplete >/dev/null
cat >"$fixture/featurespecs/001-incomplete.md" <<'EOF'
Status: In Progress.
EOF
git -C "$fixture" add .
git -C "$fixture" commit -m Feature >/dev/null
if (
    cd "$fixture"
    bash "$SCRIPT_DIR/complete-feature.sh" --confirm-complete
) 2>/dev/null; then
    echo "Incomplete completion unexpectedly succeeded." >&2
    exit 1
fi
test "$(git -C "$fixture" branch --show-current)" = "001-incomplete"

echo "All complete-feature scenarios passed."
