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
