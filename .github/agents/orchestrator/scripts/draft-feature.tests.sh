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

# CLI convention for these fixtures: the sibling command is
# draft-feature.sh [--short-name <2-4-hyphenated-words>] <abstract>. This follows
# start-new-feature.sh's existing argument convention; the contract does not
# otherwise prescribe a shell CLI. Success output is checked against the
# contract's required number, filename, and relative path.
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
DRAFT_SCRIPT="$SCRIPT_DIR/draft-feature.sh"
AGENT_INSTRUCTIONS="$SCRIPT_DIR/../../orchestrator.agent.md"
SCENARIO=""
CREATE_STATUS=0
CREATE_OUTPUT=""

fail() {
    printf 'FAIL [%s]: %s\n' "${SCENARIO:-runner}" "$*" >&2
    exit 1
}

assert_file_contains_line() {
    local file="$1" expected="$2"
    if ! grep -Fqx -- "$expected" "$file"; then
        fail "Expected exact line [$expected] in $file."
    fi
}

assert_file_exists() {
    if [[ ! -f "$1" ]]; then
        fail "Expected file to exist: $1"
    fi
}

assert_output_mentions_number_and_path() {
    local output="$1" number="$2" path="$3"
    assert_output_contains "$output" "$number" || fail "Success output omitted number $number."
    assert_output_contains "$output" "$path" || fail "Success output omitted relative path $path."
}

run_create() {
    local fixture="$1"
    shift
    if [[ ! -f "$DRAFT_SCRIPT" ]]; then
        fail "Missing feature implementation: expected $DRAFT_SCRIPT; fixture setup completed before invocation."
    fi
    if CREATE_OUTPUT="$(cd -- "$fixture" && bash "$DRAFT_SCRIPT" "$@" 2>&1)"; then
        CREATE_STATUS=0
    else
        CREATE_STATUS=$?
    fi
}

expect_create_success() {
    if [[ "$CREATE_STATUS" -ne 0 ]]; then
        fail "Expected create command success (status $CREATE_STATUS); output: $CREATE_OUTPUT"
    fi
}

expect_create_failure_with() {
    local message="$1"
    if [[ "$CREATE_STATUS" -eq 0 ]]; then
        fail "Expected create command failure mentioning [$message], but it succeeded: $CREATE_OUTPUT"
    fi
    assert_output_contains "$CREATE_OUTPUT" "$message" ||
        fail "Failure did not explain [$message]; status $CREATE_STATUS; output: $CREATE_OUTPUT"
}

assert_issued_ref() {
    local fixture="$1" number="$2"
    if ! git -C "$fixture" show-ref --verify --quiet "refs/drafts/issued/$number"; then
        fail "Expected durable issued-number ref refs/drafts/issued/$number."
    fi
}

assert_issued_ref_target_unchanged() {
    local fixture="$1" number="$2" target="$3" actual
    actual="$(git -C "$fixture" rev-parse "refs/drafts/issued/$number")" ||
        fail "Could not read issued-number ref $number."
    if [[ "$actual" != "$target" ]]; then
        fail "Issued-number ref $number changed from $target to $actual."
    fi
}

assert_new_draft() {
    local fixture="$1" number="$2" short_name="$3" abstract="$4"
    local path="$fixture/featurespecs/$number-$short_name.md"
    assert_file_exists "$path"
    assert_file_contains_line "$path" "$abstract"
    assert_output_mentions_number_and_path "$CREATE_OUTPUT" "$number" "featurespecs/$number-$short_name.md"
    for heading in "Abstract" "User story" "Acceptance criteria" "Open questions"; do
        if ! grep -Fqx -- "# $heading" "$path"; then
            fail "Draft is missing required section heading: # $heading"
        fi
    done
    for heading in "User story" "Acceptance criteria" "Open questions"; do
        local first_body_line
        first_body_line="$(
            awk -v header="# $heading" '
                $0 == header { in_section = 1; next }
                in_section && /^# / { exit }
                in_section && NF { print; exit }
            ' "$path"
        )"
        if [[ -z "$first_body_line" ]]; then
            fail "Section # $heading has no template content."
        fi
    done
    assert_issued_ref "$fixture" "$number"
}

make_evidence_file() {
    local fixture="$1" path="$2" contents="${3:-previously issued draft}"
    mkdir -p -- "$(dirname -- "$fixture/$path")" || fail "Could not create evidence directory."
    printf '%s\n' "$contents" >"$fixture/$path" || fail "Could not write evidence file."
}

scenario_create_success() {
    local fixture abstract short_name
    fixture="$(new_fixture create-success)" || fail "Could not create isolated Git fixture."
    assert_fixture_path "$fixture" || fail "New fixture escaped the temporary directory."
    assert_branch "$fixture" master || fail "Fixture did not start on master."
    assert_worktree_status "$fixture" "" || fail "Fixture worktree was not clean."
    abstract="Capture a useful draft idea"
    short_name="draft-capture"
    run_create "$fixture" --short-name "$short_name" "$abstract"
    expect_create_success
    assert_new_draft "$fixture" D001 "$short_name" "$abstract"
}

# T007: Markdown is interpreted by an LLM, not a programmatic dispatcher.
# This checks instruction/command presence in the same Markdown section only.
# Manual verification remains required: ask the orchestrator to "create start
# of new feature spec" with an abstract, inspect its actual command and draft,
# and confirm it does not take the non-draft branch-first initiation path.
scenario_create_phrase_instructions() {
    local route
    assert_file_exists "$AGENT_INSTRUCTIONS"
    route="$(
        awk '
            function emit() {
                if (index(section, "create start of new feature spec")) print section
            }
            { sub(/\r$/, "") }
            /^#+ / { emit(); section = "" }
            { section = section $0 "\n" }
            END { emit() }
        ' "$AGENT_INSTRUCTIONS"
    )"
    [[ -n "$route" ]] ||
        fail "Missing route documentation for [create start of new feature spec] in orchestrator.agent.md."
    # Accept an optional end-of-options marker, but not a short-name override.
    route="${route//$'\\\n'/ }"
    if ! grep -Eq 'bash[[:space:]]+\.github/agents/orchestrator/scripts/draft-feature\.sh[[:space:]]+(--[[:space:]]+)?"[^"]+"' <<<"$route"; then
        fail "Create phrase section must document invoking draft-feature.sh with a quoted abstract without --short-name."
    fi
}

# Use a dirty, non-default branch to detect accidental branch or work changes.
new_preservation_fixture() {
    local fixture
    fixture="$(new_fixture "$1")" || return 1
    git -C "$fixture" switch -q -c draft-notes || return 1
    printf '%s\n' "existing unrelated work" >"$fixture/notes.txt" || return 1
    printf '%s\n' "$fixture"
}

assert_preserved_fixture() {
    local fixture="$1" head="$2" draft_path="${3:-}" expected_status expected_refs
    assert_branch "$fixture" draft-notes || fail "Command changed the current branch."
    [[ "$(git -C "$fixture" rev-parse HEAD)" == "$head" ]] ||
        fail "Command changed HEAD."
    expected_status="?? notes.txt"
    expected_refs=$'refs/heads/draft-notes\nrefs/heads/master'
    if [[ -n "$draft_path" ]]; then
        expected_status="$(printf '?? %s\n%s' "$draft_path" "$expected_status")"
        expected_refs="$(printf 'refs/drafts/issued/D001\n%s' "$expected_refs")"
        assert_issued_ref_target_unchanged "$fixture" D001 "$head"
    fi
    assert_worktree_status "$fixture" "$expected_status" ||
        fail "Command changed work outside the expected draft."
    [[ "$(git -C "$fixture" for-each-ref --format='%(refname)')" == "$expected_refs" ]] ||
        fail "Command created or changed unexpected refs or branches."
    printf '%s\n' "existing unrelated work" | cmp -s - "$fixture/notes.txt" ||
        fail "Command changed existing unrelated work."
}

scenario_single_word_abstract() {
    local fixture head abstract="Roadmap"
    # A single usable word gains the required second slug word.
    fixture="$(new_preservation_fixture single-word)" || fail "Could not create isolated Git fixture."
    head="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    run_create "$fixture" "$abstract"
    if [[ "$CREATE_STATUS" -ne 0 ]]; then
        assert_preserved_fixture "$fixture" "$head"
    fi
    expect_create_success
    assert_new_draft "$fixture" D001 "roadmap-feature" "$abstract"
    assert_preserved_fixture "$fixture" "$head" "featurespecs/D001-roadmap-feature.md"
}

scenario_punctuation_only_abstract() {
    local fixture head abstract="!?."
    # Non-whitespace text without ASCII alphanumerics uses the fallback slug.
    fixture="$(new_preservation_fixture punctuation-only)" || fail "Could not create isolated Git fixture."
    head="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    run_create "$fixture" "$abstract"
    if [[ "$CREATE_STATUS" -ne 0 ]]; then
        assert_preserved_fixture "$fixture" "$head"
    fi
    expect_create_success
    assert_new_draft "$fixture" D001 "draft-feature" "$abstract"
    assert_preserved_fixture "$fixture" "$head" "featurespecs/D001-draft-feature.md"
}

scenario_option_shaped_abstract() {
    local fixture head abstract="--help"
    # After the standard marker, --help is data rather than a help request.
    fixture="$(new_preservation_fixture option-shaped)" || fail "Could not create isolated Git fixture."
    head="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    run_create "$fixture" -- "$abstract"
    if [[ "$CREATE_STATUS" -ne 0 ]]; then
        assert_preserved_fixture "$fixture" "$head"
    fi
    expect_create_success
    assert_new_draft "$fixture" D001 "help-feature" "$abstract"
    assert_preserved_fixture "$fixture" "$head" "featurespecs/D001-help-feature.md"
}

scenario_direct_help() {
    local fixture head
    # Without the marker, --help remains help and creates nothing.
    fixture="$(new_preservation_fixture direct-help)" || fail "Could not create isolated Git fixture."
    head="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    run_create "$fixture" --help
    assert_output_contains "$CREATE_OUTPUT" "Usage:" ||
        fail "Direct --help did not display usage; status $CREATE_STATUS; output: $CREATE_OUTPUT"
    assert_preserved_fixture "$fixture" "$head"
}

scenario_explicit_short_name_validation() {
    local fixture head short_name
    # Explicit invalid names must not be repaired by derived-name fallback.
    fixture="$(new_preservation_fixture explicit-validation)" || fail "Could not create isolated Git fixture."
    head="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    for short_name in one one-two-three-four-five; do
        run_create "$fixture" --short-name "$short_name" "A valid abstract"
        expect_create_failure_with "short name"
        assert_preserved_fixture "$fixture" "$head"
    done
}

scenario_exact_abstract_payload() {
    local fixture head abstract expected
    # Compare complete bytes, including embedded and trailing newlines and shell syntax.
    fixture="$(new_preservation_fixture exact-payload)" || fail "Could not create isolated Git fixture."
    head="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    abstract=$'  O\'Brien\'s $HOME $(touch injected) `touch injected-too` * [abc] ; | & \\\n--help\nlast line\n\n'
    expected="$TEMP/expected-payload.md"
    printf '# Abstract\n\n%s\n\n# User story\n' \
        "$abstract" >"$expected" || fail "Could not prepare expected payload."
    run_create "$fixture" --short-name exact-payload "$abstract"
    if [[ "$CREATE_STATUS" -ne 0 ]]; then
        assert_preserved_fixture "$fixture" "$head"
    fi
    expect_create_success
    assert_file_exists "$fixture/featurespecs/D001-exact-payload.md"
    head -c "$(wc -c <"$expected")" "$fixture/featurespecs/D001-exact-payload.md" | cmp -s "$expected" - ||
        fail "Draft did not preserve the exact abstract payload."
    assert_output_mentions_number_and_path "$CREATE_OUTPUT" D001 "featurespecs/D001-exact-payload.md"
    assert_preserved_fixture "$fixture" "$head" "featurespecs/D001-exact-payload.md"
}

scenario_create_derived_short_name() {
    local fixture abstract head
    fixture="$(new_fixture derived-short-name)" || fail "Could not create isolated Git fixture."
    git -C "$fixture" switch -q -c draft-notes || fail "Could not select the fixture branch."
    head="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    abstract="Capture Useful Draft Ideas for later"

    run_create "$fixture" "$abstract"

    expect_create_success
    assert_new_draft "$fixture" D001 "capture-useful-draft-ideas" "$abstract"
    assert_branch "$fixture" draft-notes || fail "Draft creation changed the current branch."
    [[ "$(git -C "$fixture" rev-parse HEAD)" == "$head" ]] ||
        fail "Draft creation changed HEAD."
    [[ "$(git -C "$fixture" for-each-ref --format='%(refname:short)' refs/heads/)" == $'draft-notes\nmaster' ]] ||
        fail "Draft creation changed the fixture branch list."
    assert_worktree_status "$fixture" "?? featurespecs/D001-capture-useful-draft-ideas.md" ||
        fail "Draft creation changed work outside its draft file."
}

scenario_non_draft_start_instructions() {
    local route required
    assert_file_exists "$AGENT_INSTRUCTIONS"
    # Guard only the existing non-draft initiation instructions (AC-7).
    # Actual clean-master/dirty/wrong-branch execution belongs to start tests;
    # this static guard cannot prove how an LLM will apply the safeguards.
    route="$(awk '
        /When the user.s initiating message says/ { active = 1 }
        active && /^For any other full-route/ { exit }
        active { print }
    ' "$AGENT_INSTRUCTIONS")"
    for required in \
        "let's start a new feature" \
        'git branch --show-current' \
        'If the branch is not exactly `master`' \
        'stop immediately' \
        'git status --porcelain --untracked-files=all' \
        'A dirty' \
        'worktree stops initialization' \
        'bash .github/agents/orchestrator/scripts/start-new-feature.sh' \
        '"Feature abstract"'; do
        assert_output_contains "$route" "$required" ||
            fail "Existing non-draft start instructions lost [$required]."
    done
}

scenario_empty_abstract() {
    local fixture
    fixture="$(new_fixture empty-abstract)" || fail "Could not create isolated Git fixture."
    assert_fixture_path "$fixture" || fail "New fixture escaped the temporary directory."
    assert_worktree_status "$fixture" "" || fail "Fixture worktree was not clean."
    run_create "$fixture" --short-name "draft-capture" "   "
    expect_create_failure_with "abstract"
}

scenario_invalid_short_name() {
    local fixture
    fixture="$(new_fixture invalid-short-name)" || fail "Could not create isolated Git fixture."
    assert_fixture_path "$fixture" || fail "New fixture escaped the temporary directory."
    assert_worktree_status "$fixture" "" || fail "Fixture worktree was not clean."
    run_create "$fixture" --short-name "one" "A nonempty abstract"
    expect_create_failure_with "short name"
}

scenario_deleted_number() {
    local fixture target
    fixture="$(new_fixture deleted-number)" || fail "Could not create isolated Git fixture."
    mkdir -p -- "$fixture/featurespecs" || fail "Could not create evidence directory."
    printf '%s\n' "Deleted draft D001" >"$fixture/featurespecs/D001-deleted-draft.md" ||
        fail "Could not create initial draft evidence."
    git -C "$fixture" add featurespecs/D001-deleted-draft.md &&
        git -C "$fixture" commit -q -m "Issue draft D001" ||
        fail "Could not commit initial draft evidence."
    git -C "$fixture" rm -q featurespecs/D001-deleted-draft.md &&
        git -C "$fixture" commit -q -m "Delete draft D001" ||
        fail "Could not commit draft deletion."
    target="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    git -C "$fixture" update-ref refs/drafts/issued/D001 "$target" ||
        fail "Could not seed the persistent D001 issuance record."
    [[ ! -e "$fixture/featurespecs/D001-deleted-draft.md" ]] ||
        fail "Deleted-draft fixture still contains its original file."
    assert_issued_ref "$fixture" D001

    run_create "$fixture" --short-name "new-draft" "Create after deletion"
    expect_create_success
    assert_new_draft "$fixture" D002 "new-draft" "Create after deletion"
}

scenario_promoted_number() {
    local fixture target
    fixture="$(new_fixture promoted-number)" || fail "Could not create isolated Git fixture."
    make_evidence_file "$fixture" "featurespecs/D001-promoted-draft.md" "Promoted draft D001"
    git -C "$fixture" add featurespecs/D001-promoted-draft.md &&
        git -C "$fixture" commit -q -m "Issue draft D001" ||
        fail "Could not commit initial draft evidence."
    mv -- "$fixture/featurespecs/D001-promoted-draft.md" "$fixture/featurespecs/019-promoted-draft.md" ||
        fail "Could not simulate promotion of D001."
    git -C "$fixture" add -A &&
        git -C "$fixture" commit -q -m "Promote draft D001" ||
        fail "Could not commit simulated promotion."
    target="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    git -C "$fixture" update-ref refs/drafts/issued/D001 "$target" ||
        fail "Could not seed the persistent D001 issuance record."
    [[ -e "$fixture/featurespecs/019-promoted-draft.md" && ! -e "$fixture/featurespecs/D001-promoted-draft.md" ]] ||
        fail "Promoted-draft fixture does not represent a completed rename."
    assert_issued_ref "$fixture" D001

    run_create "$fixture" --short-name "new-draft" "Create after promotion"
    expect_create_success
    assert_new_draft "$fixture" D002 "new-draft" "Create after promotion"
}

scenario_unmerged_local() {
    local fixture merge_status
    fixture="$(new_fixture unmerged-local)" || fail "Could not create isolated Git fixture."
    git -C "$fixture" switch -q -c draft-evidence || fail "Could not create evidence branch."
    make_evidence_file "$fixture" "featurespecs/D001-local-evidence.md"
    git -C "$fixture" add featurespecs/D001-local-evidence.md &&
        git -C "$fixture" commit -q -m "Unmerged local draft evidence" ||
        fail "Could not commit local branch evidence."
    git -C "$fixture" switch -q master || fail "Could not return to master."
    if git -C "$fixture" merge-base --is-ancestor draft-evidence master; then
        fail "Local draft-evidence branch is unexpectedly merged into master."
    else
        merge_status=$?
    fi
    [[ "$merge_status" -eq 1 ]] || fail "Could not verify local branch remains unmerged (git status $merge_status)."
    assert_branch "$fixture" master || fail "Fixture did not return to master."

    run_create "$fixture" --short-name "new-draft" "Create with local branch evidence"
    expect_create_success
    assert_new_draft "$fixture" D002 "new-draft" "Create with local branch evidence"
}

scenario_unmerged_remote() {
    local fixture remote merge_status
    fixture="$(new_fixture unmerged-remote)" || fail "Could not create isolated Git fixture."
    remote="$(fixture_path remote-evidence)" || fail "Could not allocate remote fixture path."
    git init -q --bare "$remote" || fail "Could not initialize bare remote fixture."
    git -C "$fixture" remote add origin "$remote" || fail "Could not add fixture remote."
    git -C "$fixture" switch -q -c draft-evidence || fail "Could not create remote evidence branch."
    make_evidence_file "$fixture" "featurespecs/D001-remote-evidence.md"
    git -C "$fixture" add featurespecs/D001-remote-evidence.md &&
        git -C "$fixture" commit -q -m "Unmerged remote draft evidence" ||
        fail "Could not commit remote branch evidence."
    git -C "$fixture" push -q -u origin draft-evidence ||
        fail "Could not push remote branch evidence."
    git -C "$fixture" switch -q master || fail "Could not return to master."
    git -C "$fixture" branch -D -q draft-evidence ||
        fail "Could not remove local branch to isolate remote-ref evidence."
    git -C "$fixture" fetch -q origin || fail "Could not fetch remote evidence."
    if ! git -C "$fixture" show-ref --verify --quiet refs/remotes/origin/draft-evidence; then
        fail "Remote evidence branch ref is absent from the fixture."
    fi
    if git -C "$fixture" merge-base --is-ancestor refs/remotes/origin/draft-evidence master; then
        fail "Remote draft-evidence branch is unexpectedly merged into master."
    else
        merge_status=$?
    fi
    [[ "$merge_status" -eq 1 ]] || fail "Could not verify remote branch remains unmerged (git status $merge_status)."
    assert_branch "$fixture" master || fail "Fixture did not return to master."

    run_create "$fixture" --short-name "new-draft" "Create with remote branch evidence"
    expect_create_success
    assert_new_draft "$fixture" D002 "new-draft" "Create with remote branch evidence"
}

scenario_working_tree_draft() {
    local fixture contents
    fixture="$(new_fixture working-tree-draft)" || fail "Could not create isolated Git fixture."
    mkdir -p -- "$fixture/featurespecs" || fail "Could not create evidence directory."
    contents="Uncommitted D001 draft evidence"
    printf '%s\n' "$contents" >"$fixture/featurespecs/D001-working-draft.md" ||
        fail "Could not write working-tree draft evidence."
    assert_fixture_path "$fixture" || fail "Fixture path validation failed."
    [[ -n "$(git -C "$fixture" status --porcelain --untracked-files=all)" ]] ||
        fail "Working-tree draft fixture is not dirty."

    run_create "$fixture" --short-name "new-draft" "Create with working tree evidence"
    expect_create_success
    assert_new_draft "$fixture" D002 "new-draft" "Create with working tree evidence"
    if [[ "$(cat "$fixture/featurespecs/D001-working-draft.md")" != "$contents" ]]; then
        fail "Working-tree evidence was changed."
    fi
}

scenario_concurrent_claims() {
    local fixture output_one output_two status_one status_two pid_one pid_two path
    fixture="$(new_fixture concurrent-claims)" || fail "Could not create isolated Git fixture."
    assert_fixture_path "$fixture" || fail "Fixture path validation failed."
    assert_worktree_status "$fixture" "" || fail "Fixture worktree was not clean."
    if [[ ! -f "$DRAFT_SCRIPT" ]]; then
        fail "Missing feature implementation: expected $DRAFT_SCRIPT; concurrency fixture was initialized before invocation."
    fi
    output_one="$TEMP/concurrent-one.out"
    output_two="$TEMP/concurrent-two.out"
    (
        cd -- "$fixture" || exit 125
        bash "$DRAFT_SCRIPT" --short-name "parallel-first" "First concurrent abstract"
    ) >"$output_one" 2>&1 &
    pid_one=$!
    (
        cd -- "$fixture" || exit 125
        bash "$DRAFT_SCRIPT" --short-name "parallel-second" "Second concurrent abstract"
    ) >"$output_two" 2>&1 &
    pid_two=$!
    if wait "$pid_one"; then status_one=0; else status_one=$?; fi
    if wait "$pid_two"; then status_two=0; else status_two=$?; fi
    if [[ "$status_one" -ne 0 || "$status_two" -ne 0 ]]; then
        fail "Both concurrent creates must succeed; statuses $status_one/$status_two; outputs: [$(cat "$output_one")] [$(cat "$output_two")]"
    fi
    local output
    output="$( { cat "$output_one"; cat "$output_two"; } )"
    local -a paths issued
    shopt -s nullglob
    paths=("$fixture"/featurespecs/D[0-9][0-9][0-9]-*.md)
    shopt -u nullglob
    issued=()
    for path in "${paths[@]}"; do
        issued+=("${path##*/}")
    done
    if [[ "${#issued[@]}" -eq 2 ]]; then
        if [[ "${issued[0]}" > "${issued[1]}" ]]; then
            local swap="${issued[0]}"
            issued[0]="${issued[1]}"
            issued[1]="$swap"
        fi
    fi
    if [[ "${#issued[@]}" -ne 2 ]]; then
        fail "Expected exactly two created drafts after concurrent claims; found ${#issued[@]}: ${issued[*]:-none}"
    fi
    if [[ "${issued[0]}" != D001-*.md || "${issued[1]}" != D002-*.md ]]; then
        fail "Concurrent claims did not issue unique sequential names: ${issued[*]}"
    fi
    assert_output_contains "$output" "D001" || fail "Concurrent success output omitted D001."
    assert_output_contains "$output" "D002" || fail "Concurrent success output omitted D002."
    assert_issued_ref "$fixture" D001
    assert_issued_ref "$fixture" D002
}

scenario_exhaustion() {
    local fixture target
    fixture="$(new_fixture exhaustion)" || fail "Could not create isolated Git fixture."
    target="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    git -C "$fixture" update-ref refs/drafts/issued/D999 "$target" ||
        fail "Could not seed D999 exhaustion evidence."
    assert_issued_ref "$fixture" D999
    run_create "$fixture" --short-name "range-exhausted" "Cannot allocate beyond D999"
    expect_create_failure_with "exhaust"
}

scenario_ref_collision() {
    local fixture target
    fixture="$(new_fixture ref-collision)" || fail "Could not create isolated Git fixture."
    target="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    git -C "$fixture" update-ref refs/drafts/issued/D001 "$target" ||
        fail "Could not seed D001 issuance ref."
    git -C "$fixture" update-ref refs/drafts/issued/D002 "$target" ||
        fail "Could not seed candidate D002 issuance ref."
    assert_issued_ref "$fixture" D001
    assert_issued_ref "$fixture" D002

    run_create "$fixture" --short-name "after-ref-collision" "Create after ref collision"
    expect_create_success
    assert_new_draft "$fixture" D003 "after-ref-collision" "Create after ref collision"
    assert_issued_ref_target_unchanged "$fixture" D001 "$target"
    assert_issued_ref_target_unchanged "$fixture" D002 "$target"
}

scenario_filename_collision() {
    local fixture target contents
    fixture="$(new_fixture filename-collision)" || fail "Could not create isolated Git fixture."
    target="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    git -C "$fixture" update-ref refs/drafts/issued/D001 "$target" ||
        fail "Could not seed D001 issuance ref."
    mkdir -p -- "$fixture/featurespecs" || fail "Could not create collision directory."
    contents="Do not overwrite this pre-existing D002 file."
    printf '%s\n' "$contents" >"$fixture/featurespecs/D002-draft-collision.md" ||
        fail "Could not create target filename collision."

    run_create "$fixture" --short-name "draft-collision" "Create around filename collision"
    expect_create_success
    assert_new_draft "$fixture" D003 "draft-collision" "Create around filename collision"
    if [[ "$(cat "$fixture/featurespecs/D002-draft-collision.md")" != "$contents" ]]; then
        fail "Pre-existing colliding filename was overwritten."
    fi
}

scenario_post_claim_write_failure() {
    local fixture target marker
    fixture="$(new_fixture post-claim-write-failure)" || fail "Could not create isolated Git fixture."
    target="$(git -C "$fixture" rev-parse HEAD)" || fail "Could not read fixture HEAD."
    marker="featurespecs is deliberately a file, not a directory"
    printf '%s\n' "$marker" >"$fixture/featurespecs" ||
        fail "Could not set up deterministic draft write failure."
    assert_fixture_path "$fixture" || fail "Fixture path validation failed."
    [[ -f "$fixture/featurespecs" ]] || fail "Write-failure fixture is not blocking the target directory."

    run_create "$fixture" --short-name "write-failure" "Abstract whose write will fail"
    if [[ "$CREATE_STATUS" -eq 0 ]]; then
        fail "Creation unexpectedly succeeded despite an impossible featurespecs directory; output: $CREATE_OUTPUT"
    fi
    if ! grep -qiE 'write|creat' <<<"$CREATE_OUTPUT"; then
        fail "Write failure was not reported clearly; status $CREATE_STATUS; output: $CREATE_OUTPUT"
    fi
    if ! grep -Fq "featurespecs" <<<"$CREATE_OUTPUT"; then
        fail "Write failure did not identify the affected draft path; output: $CREATE_OUTPUT"
    fi
    assert_issued_ref "$fixture" D001
    if [[ "$(cat "$fixture/featurespecs")" != "$marker" ]]; then
        fail "The blocking worktree file was overwritten."
    fi

    rm -- "$fixture/featurespecs" || fail "Could not remove deliberate write-failure blocker."
    mkdir -- "$fixture/featurespecs" || fail "Could not repair fixture directory."
    run_create "$fixture" --short-name "write-failure" "Abstract after failed write"
    expect_create_success
    assert_new_draft "$fixture" D002 "write-failure" "Abstract after failed write"
}

# Test-only CLI assumption: promotion is invoked as
# bash draft-feature.sh --promote D001 (or the draft's basename).
# The contract specifies references and outcomes, not an actual shell CLI.
PROMOTE_STATUS=0
PROMOTE_OUTPUT=""
PROMOTE_PATH="$PATH"

run_promotion() {
    local fixture="$1" reference="$2"
    assert_fixture_path "$fixture" || fail "Promotion fixture is not isolated."
    [[ -f "$DRAFT_SCRIPT" ]] || fail "Missing draft command: $DRAFT_SCRIPT"
    if PROMOTE_OUTPUT="$(cd -- "$fixture" && PATH="$PROMOTE_PATH" bash "$DRAFT_SCRIPT" --promote "$reference" 2>&1)"; then
        PROMOTE_STATUS=0
    else
        PROMOTE_STATUS=$?
    fi
    PROMOTE_PATH="$PATH"
}

# Commit an issued draft so that both its parent and its original bytes are
# independent of any later dirty-worktree changes.
promotion_fixture() {
    local fixture head
    fixture="$(new_fixture "$1")" || return 1
    mkdir -p "$fixture/featurespecs" || return 1
    printf 'Draft bytes\r\nNo final newline: \303\251' >"$fixture/featurespecs/D001-sample-draft.md" || return 1
    git -C "$fixture" add featurespecs/D001-sample-draft.md || return 1
    git -C "$fixture" commit -q -m "Issue draft" || return 1
    head="$(git -C "$fixture" rev-parse HEAD)" || return 1
    git -C "$fixture" update-ref refs/drafts/issued/D001 "$head" || return 1
    printf '%s\n' "$fixture"
}

expect_promotion_success() {
    [[ "$PROMOTE_STATUS" -eq 0 ]] ||
        fail "Expected promotion success, got status $PROMOTE_STATUS; output: $PROMOTE_OUTPUT"
}

expect_promotion_failure() {
    [[ "$PROMOTE_STATUS" -ne 0 ]] ||
        fail "Expected promotion failure, got success; output: $PROMOTE_OUTPUT"
}

assert_promotion_success() {
    local fixture="$1" head="$2" issued="$3" expected="$4"
    local number="${5:-001}" branch="${5:-001}-sample-draft"
    expect_promotion_success
    assert_branch "$fixture" "$branch" || fail "Incorrect promoted branch."
    [[ "$(git -C "$fixture" rev-parse HEAD)" == "$head" ]] ||
        fail "Promoted branch did not start at the original HEAD."
    [[ ! -e "$fixture/featurespecs/D001-sample-draft.md" ]] ||
        fail "Promotion left the source draft in place."
    assert_file_exists "$fixture/featurespecs/$branch.md"
    assert_file_bytes "$expected" "$fixture/featurespecs/$branch.md" ||
        fail "Promotion changed the draft bytes."
    assert_issued_ref_target_unchanged "$fixture" D001 "$issued"
    local required
    for required in "$number" "$branch" D001-sample-draft.md "featurespecs/$branch.md"; do
        assert_output_contains "$PROMOTE_OUTPUT" "$required" ||
            fail "Promotion output omitted [$required]: $PROMOTE_OUTPUT"
    done
}

scenario_promote_number() {
    local fixture head issued expected
    # Number resolution must preserve all bytes and the durable allocation.
    fixture="$(promotion_fixture promote-number)" || fail "Could not set up promotion fixture."
    head="$(git -C "$fixture" rev-parse HEAD)"
    issued="$(git -C "$fixture" rev-parse refs/drafts/issued/D001)"
    expected="$TEMP/number-bytes"
    cp "$fixture/featurespecs/D001-sample-draft.md" "$expected"
    run_promotion "$fixture" D001
    assert_promotion_success "$fixture" "$head" "$issued" "$expected"
    git -C "$fixture" switch -q -c allocation-follow-up ||
        fail "Could not switch to a separate branch for the allocation check."
    run_create "$fixture" --short-name later-draft "Draft after promotion"
    expect_create_success
    assert_new_draft "$fixture" D002 later-draft "Draft after promotion"
}

scenario_promote_filename() {
    local fixture head issued expected
    # The basename reference resolves the same draft independently of DNNN.
    fixture="$(promotion_fixture promote-filename)" || fail "Could not set up promotion fixture."
    printf 'A different D001 draft\n' >"$fixture/featurespecs/D001-other-draft.md"
    head="$(git -C "$fixture" rev-parse HEAD)"
    issued="$(git -C "$fixture" rev-parse refs/drafts/issued/D001)"
    expected="$TEMP/filename-bytes"
    cp "$fixture/featurespecs/D001-sample-draft.md" "$expected"
    run_promotion "$fixture" D001-sample-draft.md
    assert_promotion_success "$fixture" "$head" "$issued" "$expected"
    printf 'A different D001 draft\n' | cmp -s - "$fixture/featurespecs/D001-other-draft.md" ||
        fail "Filename resolution changed the other draft."
}

scenario_promote_next_number() {
    local fixture head issued expected
    # Existing numbered feature input advances the feature identity.
    fixture="$(promotion_fixture promote-next-number)" || fail "Could not set up promotion fixture."
    printf 'Existing feature\n' >"$fixture/featurespecs/007-existing-feature.md"
    git -C "$fixture" add featurespecs/007-existing-feature.md &&
        git -C "$fixture" commit -q -m "Existing feature" || fail "Could not seed feature numbering."
    head="$(git -C "$fixture" rev-parse HEAD)"
    issued="$(git -C "$fixture" rev-parse refs/drafts/issued/D001)"
    expected="$TEMP/next-number-bytes"; cp "$fixture/featurespecs/D001-sample-draft.md" "$expected"
    run_promotion "$fixture" D001
    assert_promotion_success "$fixture" "$head" "$issued" "$expected" 008
    printf 'Existing feature\n' | cmp -s - "$fixture/featurespecs/007-existing-feature.md" ||
        fail "Promotion changed the existing feature."
}

# Check negative cases before checking their diagnostics: an unsupported
# --promote currently creates another draft and must never count as a pass.
assert_rejected_unchanged() {
    local fixture="$1" head="$2" status="$3" refs="$4" bytes="$5"
    expect_promotion_failure
    assert_branch "$fixture" master || fail "Rejected promotion changed the branch."
    [[ "$(git -C "$fixture" rev-parse HEAD)" == "$head" ]] || fail "Rejected promotion changed HEAD."
    [[ "$(git -C "$fixture" for-each-ref --format='%(refname) %(objectname)')" == "$refs" ]] ||
        fail "Rejected promotion changed refs."
    assert_worktree_status "$fixture" "$status" || fail "Rejected promotion changed the worktree."
    assert_file_bytes "$bytes" "$fixture/featurespecs/D001-sample-draft.md" ||
        fail "Rejected promotion changed the draft."
}

scenario_promote_missing() {
    local fixture head status refs bytes reference="${1:-D999}"
    # An unknown number cannot choose a different existing draft.
    fixture="$(promotion_fixture "$SCENARIO")" || fail "Could not set up promotion fixture."
    head="$(git -C "$fixture" rev-parse HEAD)"
    status="$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)"
    refs="$(git -C "$fixture" for-each-ref --format='%(refname) %(objectname)')"
    bytes="$TEMP/missing-bytes"; cp "$fixture/featurespecs/D001-sample-draft.md" "$bytes"
    run_promotion "$fixture" "$reference"
    assert_rejected_unchanged "$fixture" "$head" "$status" "$refs" "$bytes"
    grep -qiE 'not found|missing|no (matching|draft)' <<<"$PROMOTE_OUTPUT" ||
        fail "Missing-reference diagnostic absent: $PROMOTE_OUTPUT"
}

scenario_promote_missing_filename() {
    # An unknown filename must not resolve another file with that number.
    scenario_promote_missing D001-missing-draft.md
}

scenario_promote_ambiguous() {
    local fixture head status refs bytes other
    # Two filenames with one number require an explicit filename instead.
    fixture="$(promotion_fixture promote-ambiguous)" || fail "Could not set up promotion fixture."
    other="$fixture/featurespecs/D001-other-draft.md"
    printf 'Other draft\n' >"$other"
    head="$(git -C "$fixture" rev-parse HEAD)"
    status="$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)"
    refs="$(git -C "$fixture" for-each-ref --format='%(refname) %(objectname)')"
    bytes="$TEMP/ambiguous-bytes"; cp "$fixture/featurespecs/D001-sample-draft.md" "$bytes"
    run_promotion "$fixture" D001
    assert_rejected_unchanged "$fixture" "$head" "$status" "$refs" "$bytes"
    printf 'Other draft\n' | cmp -s - "$other" || fail "Ambiguous draft was changed."
    grep -qiE 'ambigu|multiple|more than one' <<<"$PROMOTE_OUTPUT" ||
        fail "Ambiguous-reference diagnostic absent: $PROMOTE_OUTPUT"
}

scenario_promote_dirty_non_master() {
    local fixture head issued expected staged unstaged
    # Staged, unstaged, and untracked work must survive a safe switch.
    fixture="$(promotion_fixture promote-dirty)" || fail "Could not set up promotion fixture."
    printf 'original\n' >"$fixture/tracked.txt"
    git -C "$fixture" add tracked.txt && git -C "$fixture" commit -q -m "Tracked work" ||
        fail "Could not commit tracked fixture work."
    git -C "$fixture" switch -q -c working-branch || fail "Could not create source branch."
    printf 'staged\n' >"$fixture/tracked.txt"
    git -C "$fixture" add tracked.txt
    printf 'unstaged\n' >>"$fixture/tracked.txt"
    printf 'untracked user work\n' >"$fixture/notes.txt"
    printf '\nDirty draft bytes\r\n' >>"$fixture/featurespecs/D001-sample-draft.md"
    head="$(git -C "$fixture" rev-parse HEAD)"
    issued="$(git -C "$fixture" rev-parse refs/drafts/issued/D001)"
    staged="$(git -C "$fixture" diff --cached --binary -- tracked.txt)"
    unstaged="$(git -C "$fixture" diff --binary -- tracked.txt)"
    expected="$TEMP/dirty-bytes"; cp "$fixture/featurespecs/D001-sample-draft.md" "$expected"
    run_promotion "$fixture" D001
    assert_promotion_success "$fixture" "$head" "$issued" "$expected"
    [[ "$(git -C "$fixture" diff --cached --binary -- tracked.txt)" == "$staged" ]] ||
        fail "Promotion changed staged work."
    [[ "$(git -C "$fixture" diff --binary -- tracked.txt)" == "$unstaged" ]] ||
        fail "Promotion changed unstaged work."
    printf 'untracked user work\n' | cmp -s - "$fixture/notes.txt" ||
        fail "Promotion changed untracked work."
}

scenario_promote_branch_collision() {
    local fixture head status refs bytes
    # A branch collision is not feature-number evidence in the existing CLI.
    fixture="$(promotion_fixture promote-branch-collision)" || fail "Could not set up promotion fixture."
    git -C "$fixture" branch 001-sample-draft || fail "Could not create colliding branch."
    head="$(git -C "$fixture" rev-parse HEAD)"
    status="$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)"
    refs="$(git -C "$fixture" for-each-ref --format='%(refname) %(objectname)')"
    bytes="$TEMP/branch-collision-bytes"; cp "$fixture/featurespecs/D001-sample-draft.md" "$bytes"
    run_promotion "$fixture" D001
    assert_rejected_unchanged "$fixture" "$head" "$status" "$refs" "$bytes"
    grep -qiE 'branch|exist|collision' <<<"$PROMOTE_OUTPUT" ||
        fail "Branch collision was not explained: $PROMOTE_OUTPUT"
}

# Wrap only Git's branch-creating switch, delegate every other command, and
# leave a marker proving the intended fault was actually reached. These shims
# and all files they touch live inside the isolated temporary directory.
make_switch_shim() {
    local mode="$1" dir="$TEMP/shim-$1" real_git
    real_git="$(command -v git)" || fail "Could not locate Git."
    mkdir -p "$dir"
    printf '%s\n' \
        '#!/usr/bin/env bash' \
        'if [[ "${1:-}" == switch && "${2:-}" == -c ]]; then' \
        '  printf reached >"$INJECT_MARKER"' \
        '  case "$INJECT_MODE" in' \
        '    refuse) echo "error: Your local changes would be overwritten by checkout" >&2; exit 1 ;;' \
        '    target) printf "concurrent user file\n" >"$INJECT_TARGET" ;;' \
        '  esac' \
        '  "$REAL_GIT" "$@" || exit $?' \
        '  if [[ "$INJECT_MODE" == rename-failure ]]; then' \
        '    mkdir "$INJECT_TARGET" || exit 1' \
        '    printf "concurrent user work\n" >"$INJECT_TARGET/keep.txt"' \
        '  fi' \
        '  exit 0' \
        'fi' \
        'exec "$REAL_GIT" "$@"' >"$dir/git"
    chmod +x "$dir/git"
    export REAL_GIT="$real_git" INJECT_MODE="$mode"
    export INJECT_MARKER="$TEMP/marker-$mode"
    PROMOTE_PATH="$dir:$PATH"
}

verify_switch_shim() {
    local mode="$1" fixture result output marker="$INJECT_MARKER" target="${INJECT_TARGET:-}"
    # Prove the fault works against a disposable control repository first;
    # a missing marker in the actual scenario then means promotion never tried.
    fixture="$(new_fixture "shim-control-$mode")" || fail "Could not set up injection control."
    export INJECT_MARKER="$TEMP/control-marker-$mode" INJECT_TARGET="$fixture/target"
    if output="$(cd "$fixture" && PATH="$PROMOTE_PATH" git switch -c shim-probe 2>&1)"; then
        result=0
    else
        result=$?
    fi
    [[ -f "$INJECT_MARKER" ]] || fail "Broken Git fault injection: shim was not called."
    case "$mode" in
        refuse)
            [[ "$result" -ne 0 && "$output" == *"would be overwritten"* ]] ||
                fail "Broken Git refusal injection: status $result; output: $output"
            assert_branch "$fixture" master || fail "Refusal control unexpectedly switched branches."
            ;;
        target)
            [[ "$result" -eq 0 ]] || fail "Broken target injection: $output"
            assert_branch "$fixture" shim-probe || fail "Target control did not switch."
            printf 'concurrent user file\n' | cmp -s - "$INJECT_TARGET" ||
                fail "Broken target collision injection."
            ;;
        rename-failure)
            [[ "$result" -eq 0 ]] || fail "Broken post-switch injection: $output"
            assert_branch "$fixture" shim-probe || fail "Post-switch control did not switch."
            printf 'concurrent user work\n' | cmp -s - "$INJECT_TARGET/keep.txt" ||
                fail "Broken post-switch failure injection."
            ;;
    esac
    export INJECT_MARKER="$marker" INJECT_TARGET="$target"
}

scenario_promote_git_refusal() {
    local fixture head status refs bytes
    # Faithfully inject Git's refusal without risking any real worktree.
    fixture="$(promotion_fixture promote-refusal)" || fail "Could not set up promotion fixture."
    printf 'user work\n' >"$fixture/notes.txt"
    head="$(git -C "$fixture" rev-parse HEAD)"
    status="$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)"
    refs="$(git -C "$fixture" for-each-ref --format='%(refname) %(objectname)')"
    bytes="$TEMP/refusal-bytes"; cp "$fixture/featurespecs/D001-sample-draft.md" "$bytes"
    make_switch_shim refuse
    verify_switch_shim refuse
    run_promotion "$fixture" D001
    [[ -f "$INJECT_MARKER" ]] || fail "Promotion never attempted Git switch; status $PROMOTE_STATUS; output: $PROMOTE_OUTPUT"
    assert_rejected_unchanged "$fixture" "$head" "$status" "$refs" "$bytes"
    printf 'user work\n' | cmp -s - "$fixture/notes.txt" || fail "Git refusal changed user work."
    grep -qiE 'overwrit|switch|checkout' <<<"$PROMOTE_OUTPUT" ||
        fail "Git refusal was not explained: $PROMOTE_OUTPUT"
}

scenario_promote_target_collision() {
    local fixture head bytes
    # Another process creates the selected target just as Git is invoked.
    fixture="$(promotion_fixture promote-target-collision)" || fail "Could not set up promotion fixture."
    printf 'untouched user work\n' >"$fixture/notes.txt"
    head="$(git -C "$fixture" rev-parse HEAD)"
    bytes="$TEMP/target-collision-bytes"; cp "$fixture/featurespecs/D001-sample-draft.md" "$bytes"
    export INJECT_TARGET="$fixture/featurespecs/001-sample-draft.md"
    make_switch_shim target
    verify_switch_shim target
    run_promotion "$fixture" D001
    [[ -f "$INJECT_MARKER" ]] || fail "Promotion never reached the target-collision injection; status $PROMOTE_STATUS; output: $PROMOTE_OUTPUT"
    expect_promotion_failure
    printf 'concurrent user file\n' | cmp -s - "$INJECT_TARGET" || fail "Promotion overwrote the colliding target."
    assert_file_bytes "$bytes" "$fixture/featurespecs/D001-sample-draft.md" ||
        fail "Target collision lost or changed the source draft."
    printf 'untouched user work\n' | cmp -s - "$fixture/notes.txt" || fail "Target collision changed user work."
    [[ "$(git -C "$fixture" rev-parse HEAD)" == "$head" ]] || fail "Target collision changed HEAD."
    assert_issued_ref_target_unchanged "$fixture" D001 "$head"
    grep -qiE 'exist|collision|clobber' <<<"$PROMOTE_OUTPUT" ||
        fail "Target collision was not explained: $PROMOTE_OUTPUT"
}

scenario_promote_post_switch_failure() {
    local fixture head bytes
    # Inject a destination directory after a real successful Git switch.
    fixture="$(promotion_fixture promote-post-switch)" || fail "Could not set up promotion fixture."
    printf 'untouched user work\n' >"$fixture/notes.txt"
    head="$(git -C "$fixture" rev-parse HEAD)"
    bytes="$TEMP/post-switch-bytes"; cp "$fixture/featurespecs/D001-sample-draft.md" "$bytes"
    export INJECT_TARGET="$fixture/featurespecs/001-sample-draft.md"
    make_switch_shim rename-failure
    verify_switch_shim rename-failure
    run_promotion "$fixture" D001
    [[ -f "$INJECT_MARKER" ]] || fail "Promotion never reached the post-switch injection; status $PROMOTE_STATUS; output: $PROMOTE_OUTPUT"
    expect_promotion_failure
    assert_branch "$fixture" 001-sample-draft || fail "Partial failure did not retain the created branch."
    [[ "$(git -C "$fixture" rev-parse HEAD)" == "$head" ]] || fail "Partial failure changed HEAD."
    assert_file_bytes "$bytes" "$fixture/featurespecs/D001-sample-draft.md" ||
        fail "Partial failure lost or changed the draft."
    printf 'untouched user work\n' | cmp -s - "$fixture/notes.txt" || fail "Partial failure changed user work."
    printf 'concurrent user work\n' | cmp -s - "$INJECT_TARGET/keep.txt" || fail "Partial failure overwrote the blocker."
    [[ ! -e "$INJECT_TARGET/D001-sample-draft.md" ]] || fail "Draft was moved inside the blocking directory."
    assert_issued_ref_target_unchanged "$fixture" D001 "$head"
    assert_worktree_status "$fixture" $'?? featurespecs/001-sample-draft.md/keep.txt\n?? notes.txt' ||
        fail "Partial failure changed other work."
    for required in 001-sample-draft D001-sample-draft.md featurespecs/001-sample-draft.md; do
        assert_output_contains "$PROMOTE_OUTPUT" "$required" ||
            fail "Recovery output omitted [$required]: $PROMOTE_OUTPUT"
    done
    grep -qiE 'recover|manual|resolve' <<<"$PROMOTE_OUTPUT" ||
        fail "Partial failure did not report recovery steps: $PROMOTE_OUTPUT"
    grep -qiE 'exist|collision|directory|clobber|rename' <<<"$PROMOTE_OUTPUT" ||
        fail "Partial failure did not explain the rename failure: $PROMOTE_OUTPUT"
    grep -qiE 'git switch|git checkout|(^|[[:space:]])mv[[:space:]]' <<<"$PROMOTE_OUTPUT" ||
        fail "Partial failure did not provide a recovery command: $PROMOTE_OUTPUT"
}

scenario_promote_source_replacement() {
    local fixture head issued shim real_rm
    # Arrange a replacement exactly when promotion attempts to remove the source.
    fixture="$(promotion_fixture promote-source-replacement)" || fail "Could not set up promotion fixture."
    assert_fixture_path "$fixture" || fail "Replacement fixture is not isolated."
    head="$(git -C "$fixture" rev-parse HEAD)"
    issued="$(git -C "$fixture" rev-parse refs/drafts/issued/D001)"
    cp -- "$fixture/featurespecs/D001-sample-draft.md" "$fixture/original-bytes"
    real_rm="$(command -v rm)" || fail "Could not locate rm."
    shim="$fixture/race-bin"
    mkdir -- "$shim"
    printf '%s\n' \
        '#!/usr/bin/env bash' \
        'set -euo pipefail' \
        '[[ "$(pwd -P)" == "$RACE_FIXTURE" && "$#" -eq 2 && "$1" == -- && "$2" == featurespecs/D001-sample-draft.md ]] || { echo "Unexpected rm invocation" >&2; exit 1; }' \
        '[[ ! -L featurespecs && -d featurespecs && ! -L "$2" && -f "$2" && "$2" -ef featurespecs/001-sample-draft.md && ! -e original-draft && ! -L original-draft && ! -e race-reached && ! -L race-reached ]] || { echo "Unsafe race setup" >&2; exit 1; }' \
        'mv -- "$2" original-draft' \
        'printf "concurrent user content\n" >"$2"' \
        'printf reached >race-reached' \
        'exec "$RACE_REAL_RM" "$@"' >"$shim/rm"
    chmod +x "$shim/rm"
    export RACE_FIXTURE="$fixture" RACE_REAL_RM="$real_rm"
    PROMOTE_PATH="$shim:$PATH"

    # Act: the shim preserves the original, installs distinct work, and delegates.
    run_promotion "$fixture" D001

    # Assert the injection was reached, both versions survive, and recovery is honest.
    [[ -f "$fixture/race-reached" ]] ||
        fail "Source replacement injection was not reached; status $PROMOTE_STATUS; output: $PROMOTE_OUTPUT"
    assert_file_bytes "$fixture/original-bytes" "$fixture/original-draft" ||
        fail "Source replacement injection did not preserve the original draft."
    assert_file_bytes "$fixture/original-bytes" "$fixture/featurespecs/001-sample-draft.md" ||
        fail "Source replacement lost or changed the promoted target."
    printf 'concurrent user content\n' | cmp -s - "$fixture/featurespecs/D001-sample-draft.md" ||
        fail "Concurrent source replacement was deleted or overwritten; status $PROMOTE_STATUS; output: $PROMOTE_OUTPUT"
    expect_promotion_failure
    assert_branch "$fixture" 001-sample-draft || fail "Replacement failure did not retain the created branch."
    [[ "$(git -C "$fixture" rev-parse HEAD)" == "$head" ]] || fail "Replacement failure changed HEAD."
    assert_issued_ref_target_unchanged "$fixture" D001 "$issued"
    for required in 001-sample-draft D001-sample-draft.md featurespecs/001-sample-draft.md; do
        assert_output_contains "$PROMOTE_OUTPUT" "$required" ||
            fail "Replacement recovery output omitted [$required]: $PROMOTE_OUTPUT"
    done
    grep -qiE 'recover|manual|resolve' <<<"$PROMOTE_OUTPUT" ||
        fail "Replacement failure did not report recovery steps: $PROMOTE_OUTPUT"
    grep -qiE 'chang|replac|remov' <<<"$PROMOTE_OUTPUT" ||
        fail "Replacement failure did not explain the source conflict: $PROMOTE_OUTPUT"
    grep -qiE 'git switch|git checkout|(^|[[:space:]])mv[[:space:]]' <<<"$PROMOTE_OUTPUT" ||
        fail "Replacement failure did not provide a recovery command: $PROMOTE_OUTPUT"
}

scenario_promote_unproven_fail_closed() {
    local fixture head refs status staged shim command
    # Arrange a valid promotion with existing staged, unstaged, and untracked work.
    # No platform or filesystem has yet proved concurrent replacement protection.
    fixture="$(promotion_fixture promote-unproven-fail-closed)" || fail "Could not set up promotion fixture."
    printf 'original\n' >"$fixture/tracked.txt"
    git -C "$fixture" add tracked.txt && git -C "$fixture" commit -q -m "Tracked work" ||
        fail "Could not commit tracked fixture work."
    git -C "$fixture" switch -q -c working-branch || fail "Could not create working branch."
    printf 'staged\r\n' >"$fixture/tracked.txt"
    git -C "$fixture" add tracked.txt || fail "Could not stage user work."
    printf 'unstaged without newline' >>"$fixture/tracked.txt"
    printf 'untracked user work\r\n' >"$fixture/notes.txt"
    printf '\nDirty draft bytes\r\n' >>"$fixture/featurespecs/D001-sample-draft.md"
    cp -- "$fixture/featurespecs/D001-sample-draft.md" "$TEMP/fail-closed-draft"
    cp -- "$fixture/tracked.txt" "$TEMP/fail-closed-tracked"
    cp -- "$fixture/notes.txt" "$TEMP/fail-closed-notes"
    head="$(git -C "$fixture" rev-parse HEAD)"
    refs="$(git -C "$fixture" for-each-ref --format='%(refname) %(objectname)')"
    status="$(git -C "$fixture" status --porcelain=v1 --untracked-files=all)"
    staged="$(git -C "$fixture" rev-parse :tracked.txt)"

    # Observe the current shell command paths without preventing their execution.
    # This catches a switch or source removal even if a later rollback hides it.
    shim="$TEMP/fail-closed-shim"
    mkdir -- "$shim"
    export FAIL_CLOSED_LOG="$TEMP/fail-closed-operations"
    export FAIL_CLOSED_GIT="$(command -v git)"
    export FAIL_CLOSED_RM="$(command -v rm)"
    export FAIL_CLOSED_MV="$(command -v mv)"
    export FAIL_CLOSED_UNLINK="$(command -v unlink)"
    printf '%s\n' \
        '#!/usr/bin/env bash' \
        'case "${1:-}" in switch|checkout|update-ref|branch) printf "git %s\n" "$*" >>"$FAIL_CLOSED_LOG" ;; esac' \
        'exec "$FAIL_CLOSED_GIT" "$@"' >"$shim/git"
    for command in rm mv unlink; do
        printf '%s\n' \
            '#!/usr/bin/env bash' \
            'for arg in "$@"; do' \
            '  case "$arg" in */D001-sample-draft.md) printf "%s %s\n" "${0##*/}" "$*" >>"$FAIL_CLOSED_LOG"; break ;; esac' \
            'done' \
            'case "${0##*/}" in rm) exec "$FAIL_CLOSED_RM" "$@" ;; mv) exec "$FAIL_CLOSED_MV" "$@" ;; unlink) exec "$FAIL_CLOSED_UNLINK" "$@" ;; esac' >"$shim/$command"
        chmod +x "$shim/$command"
    done
    chmod +x "$shim/git"
    PROMOTE_PATH="$shim:$PATH"

    # Act: an otherwise valid promotion must fail before any mutation.
    run_promotion "$fixture" D001

    # Assert failure explains the unavailable protection and leaves all work intact.
    expect_promotion_failure
    grep -qiE 'concurren|replac' <<<"$PROMOTE_OUTPUT" &&
        grep -qiE 'unavailable|unproven|not (proven|available|supported)|cannot (prove|guarantee)|unable to (prove|guarantee)' <<<"$PROMOTE_OUTPUT" ||
        fail "Failure did not explain unavailable proven concurrency protection: $PROMOTE_OUTPUT"
    [[ ! -e "$FAIL_CLOSED_LOG" ]] ||
        fail "Promotion attempted a branch/ref change or source removal before failing."
    assert_branch "$fixture" working-branch || fail "Fail-closed promotion changed the branch."
    [[ "$(git -C "$fixture" rev-parse HEAD)" == "$head" ]] || fail "Fail-closed promotion changed HEAD."
    [[ "$(git -C "$fixture" for-each-ref --format='%(refname) %(objectname)')" == "$refs" ]] ||
        fail "Fail-closed promotion changed refs."
    assert_worktree_status "$fixture" "$status" || fail "Fail-closed promotion changed the worktree."
    [[ "$(git -C "$fixture" rev-parse :tracked.txt)" == "$staged" ]] || fail "Staged work changed."
    assert_file_bytes "$TEMP/fail-closed-draft" "$fixture/featurespecs/D001-sample-draft.md" ||
        fail "Fail-closed promotion changed or removed the draft."
    assert_file_bytes "$TEMP/fail-closed-tracked" "$fixture/tracked.txt" || fail "Tracked user work changed."
    assert_file_bytes "$TEMP/fail-closed-notes" "$fixture/notes.txt" || fail "Untracked user work changed."
    [[ ! -e "$fixture/featurespecs/001-sample-draft.md" && ! -L "$fixture/featurespecs/001-sample-draft.md" ]] ||
        fail "Fail-closed promotion created the target."
}

declare -A SCENARIOS=(
    [create-success]=scenario_create_success
    [create-phrase-instructions]=scenario_create_phrase_instructions
    [create-derived-short-name]=scenario_create_derived_short_name
    [single-word-abstract]=scenario_single_word_abstract
    [punctuation-only-abstract]=scenario_punctuation_only_abstract
    [option-shaped-abstract]=scenario_option_shaped_abstract
    [direct-help]=scenario_direct_help
    [explicit-short-name-validation]=scenario_explicit_short_name_validation
    [exact-abstract-payload]=scenario_exact_abstract_payload
    [non-draft-start-instructions]=scenario_non_draft_start_instructions
    [empty-abstract]=scenario_empty_abstract
    [invalid-short-name]=scenario_invalid_short_name
    [deleted-number]=scenario_deleted_number
    [promoted-number]=scenario_promoted_number
    [unmerged-local]=scenario_unmerged_local
    [unmerged-remote]=scenario_unmerged_remote
    [working-tree-draft]=scenario_working_tree_draft
    [concurrent-claims]=scenario_concurrent_claims
    [exhaustion]=scenario_exhaustion
    [ref-collision]=scenario_ref_collision
    [filename-collision]=scenario_filename_collision
    [post-claim-write-failure]=scenario_post_claim_write_failure
    [promote-number]=scenario_promote_number
    [promote-filename]=scenario_promote_filename
    [promote-next-number]=scenario_promote_next_number
    [promote-missing]=scenario_promote_missing
    [promote-missing-filename]=scenario_promote_missing_filename
    [promote-ambiguous]=scenario_promote_ambiguous
    [promote-dirty-non-master]=scenario_promote_dirty_non_master
    [promote-branch-collision]=scenario_promote_branch_collision
    [promote-git-refusal]=scenario_promote_git_refusal
    [promote-target-collision]=scenario_promote_target_collision
    [promote-post-switch-failure]=scenario_promote_post_switch_failure
    [promote-source-replacement]=scenario_promote_source_replacement
    [promote-unproven-fail-closed]=scenario_promote_unproven_fail_closed
)

# Windows sort may emit CRLF even when its input uses LF.
if [[ "${1:-}" == "--list" || "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    printf '%s\n' "${!SCENARIOS[@]}" | sort | tr -d '\r'
    exit 0
fi

if [[ "$#" -gt 1 ]]; then
    echo "Usage: $0 [--list|scenario-name]" >&2
    exit 2
fi

if [[ "$#" -eq 1 ]]; then
    SCENARIO="$1"
    if [[ -z "${SCENARIOS[$SCENARIO]:-}" ]]; then
        echo "Unknown scenario: $SCENARIO" >&2
        echo "Run $0 --list to see available scenarios." >&2
        exit 2
    fi
    "${SCENARIOS[$SCENARIO]}"
    printf 'PASS [%s]\n' "$SCENARIO"
else
    for SCENARIO in $(printf '%s\n' "${!SCENARIOS[@]}" | sort | tr -d '\r'); do
        "${SCENARIOS[$SCENARIO]}"
        printf 'PASS [%s]\n' "$SCENARIO"
    done
fi
