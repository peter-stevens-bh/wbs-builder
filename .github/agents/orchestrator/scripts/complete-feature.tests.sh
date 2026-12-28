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
base="$(git -C "$fixture" rev-parse HEAD)"
git -C "$fixture" switch -c 001-complete >/dev/null
cat >"$fixture/featurespecs/001-complete.md" <<'EOF'
Approved feature

Status: Complete.
EOF
git -C "$fixture" add .
git -C "$fixture" commit -m "First change" >/dev/null
printf '%s\n' "second change" >"$fixture/implementation.txt"
git -C "$fixture" add implementation.txt
git -C "$fixture" commit -m "Second change" >/dev/null
feature_tree="$(git -C "$fixture" rev-parse 'HEAD^{tree}')"
output="$(
    cd "$fixture"
    bash "$SCRIPT_DIR/complete-feature.sh" --confirm-complete
)"
test "$(git -C "$fixture" branch --show-current)" = "master"
test -z "$(git -C "$fixture" status --porcelain --untracked-files=all)"
test "$(git -C "$fixture" rev-list --count "$base..001-complete")" = 1
test "$(git -C "$fixture" rev-parse '001-complete^{tree}')" = "$feature_tree"
test "$(git -C "$fixture" rev-parse '001-complete^')" = "$base"
test "$(git -C "$fixture" log -1 --format=%s 001-complete)" = "001 complete implemented"
git -C "$fixture" log -1 --format=%B 001-complete |
    grep -Fxq 'Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>'
grep -q '"CLEAN":true' <<<"$output"

fixture="$(new_fixture dry-run)"
git -C "$fixture" switch -c 002-dry-run >/dev/null
printf 'Status: Complete.\n' >"$fixture/featurespecs/002-dry-run.md"
git -C "$fixture" add .
git -C "$fixture" commit -m "First change" >/dev/null
printf '%s\n' "second change" >"$fixture/implementation.txt"
git -C "$fixture" add implementation.txt
git -C "$fixture" commit -m "Second change" >/dev/null
feature_before="$(git -C "$fixture" rev-parse HEAD)"
master_before="$(git -C "$fixture" rev-parse master)"
output="$(
    cd "$fixture"
    bash "$SCRIPT_DIR/complete-feature.sh" --confirm-complete --dry-run
)"
grep -q '"READY":true' <<<"$output"
test "$(git -C "$fixture" branch --show-current)" = "002-dry-run"
test "$(git -C "$fixture" rev-parse HEAD)" = "$feature_before"
test "$(git -C "$fixture" rev-parse master)" = "$master_before"
test -z "$(git -C "$fixture" status --porcelain --untracked-files=all)"

fixture="$(new_fixture conflict)"
git -C "$fixture" switch -c 003-conflict >/dev/null
printf 'Status: Complete.\n' >"$fixture/featurespecs/003-conflict.md"
printf 'feature\n' >"$fixture/featurespecs/existing.md"
git -C "$fixture" add .
git -C "$fixture" commit -m Feature >/dev/null
feature_before="$(git -C "$fixture" rev-parse HEAD)"
git -C "$fixture" switch master >/dev/null
printf 'master\n' >"$fixture/featurespecs/existing.md"
git -C "$fixture" add .
git -C "$fixture" commit -m "Conflicting change" >/dev/null
master_before="$(git -C "$fixture" rev-parse HEAD)"
git -C "$fixture" switch 003-conflict >/dev/null
if output="$(
    cd "$fixture"
    bash "$SCRIPT_DIR/complete-feature.sh" --confirm-complete 2>&1
)"; then
    echo "Conflicting completion unexpectedly succeeded." >&2
    exit 1
fi
grep -q 'featurespecs/existing.md' <<<"$output"
test "$(git -C "$fixture" branch --show-current)" = "003-conflict"
test "$(git -C "$fixture" rev-parse HEAD)" = "$feature_before"
test "$(git -C "$fixture" rev-parse master)" = "$master_before"
test -z "$(git -C "$fixture" status --porcelain --untracked-files=all)"

fixture="$(new_fixture diverged)"
base="$(git -C "$fixture" rev-parse HEAD)"
git -C "$fixture" switch -c 004-diverged >/dev/null
printf 'Status: Complete.\n' >"$fixture/featurespecs/004-diverged.md"
git -C "$fixture" add .
git -C "$fixture" commit -m "First change" >/dev/null
printf 'feature\n' >"$fixture/feature.txt"
git -C "$fixture" add feature.txt
git -C "$fixture" commit -m "Second change" >/dev/null
feature_tree="$(git -C "$fixture" rev-parse 'HEAD^{tree}')"
git -C "$fixture" switch master >/dev/null
printf 'master\n' >"$fixture/master.txt"
git -C "$fixture" add master.txt
git -C "$fixture" commit -m "Independent master change" >/dev/null
master_before="$(git -C "$fixture" rev-parse HEAD)"
git -C "$fixture" switch 004-diverged >/dev/null
(
    cd "$fixture"
    bash "$SCRIPT_DIR/complete-feature.sh" --confirm-complete
) >/dev/null
test "$(git -C "$fixture" rev-parse '004-diverged^')" = "$base"
test "$(git -C "$fixture" rev-parse '004-diverged^{tree}')" = "$feature_tree"
test "$(git -C "$fixture" rev-list --count "$base..004-diverged")" = 1
test "$(git -C "$fixture" rev-parse 'master^1')" = "$master_before"
test "$(git -C "$fixture" rev-parse 'master^2')" = "$(git -C "$fixture" rev-parse 004-diverged)"
test -f "$fixture/feature.txt"
test -f "$fixture/master.txt"
test -z "$(git -C "$fixture" status --porcelain --untracked-files=all)"

fixture="$(new_fixture merge-hook-failure)"
git -C "$fixture" switch -c 005-hook-failure >/dev/null
printf 'Status: Complete.\n' >"$fixture/featurespecs/005-hook-failure.md"
git -C "$fixture" add .
git -C "$fixture" commit -m "First change" >/dev/null
printf '%s\n' "second change" >"$fixture/implementation.txt"
git -C "$fixture" add implementation.txt
git -C "$fixture" commit -m "Second change" >/dev/null
feature_before="$(git -C "$fixture" rev-parse HEAD)"
master_before="$(git -C "$fixture" rev-parse master)"
printf '#!/bin/sh\nexit 1\n' >"$fixture/.git/hooks/pre-merge-commit"
chmod +x "$fixture/.git/hooks/pre-merge-commit"
if output="$(
    cd "$fixture"
    bash "$SCRIPT_DIR/complete-feature.sh" --confirm-complete 2>&1
)"; then
    echo "Completion unexpectedly succeeded despite a failing merge hook." >&2
    exit 1
fi
grep -q "restored to its original tip" <<<"$output"
test "$(git -C "$fixture" rev-parse 005-hook-failure)" = "$feature_before"
test "$(git -C "$fixture" rev-parse master)" = "$master_before"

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
