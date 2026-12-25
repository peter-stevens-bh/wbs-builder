# Feature Specification: Draft feature spec

**Feature Branch**: `018-draft-feature-spec`

**Feature Number**: `018`

**Abstract**: [abstract.md](./abstract.md)

**Created**: 2026-12-25

**Status**: Requirements agreed; specification clarified

**Input**: Scope approved by the user; the provisional
[numbered feature input](../../featurespecs/018-draft-feature-spec.md) is empty.

## Outcome

A user can capture an abstract in a numbered draft feature specification and
later start a feature from that draft without losing its contents.

## Scope

### In scope

- The phrase `create start of new feature spec` with an abstract creates
  `featurespecs/DNNN-short-name.md`, containing the supplied abstract and a
  common user-story template with placeholders for details not supplied.
- Draft numbers have exactly three digits and are never reused, including
  after promotion. Exhaustion of the three-digit range produces a clear failure.
- Starting a feature by referring to a draft creates the next numbered feature
  branch from the current branch and renames the draft to the numbered feature
  filename, preserving its contents.
- Draft promotion can start from any branch and a dirty worktree. If Git cannot
  switch safely, it stops without overwriting existing work.

### Out of scope

- No additional exclusions were specified.

### Existing behavior preserved

- Starting a feature without a draft retains existing behavior.
- The any-branch and dirty-worktree decision applies to future draft promotion,
  not to the current initialization safeguards.

## User Scenarios & Testing

### User Story 1 - Capture a draft

A user supplies an abstract with `create start of new feature spec` to capture
an idea for later feature work.

**Independent test**: Request a draft with an abstract and inspect the created
file's name and contents.

### User Story 2 - Promote a draft

A user refers to an existing draft when starting a feature, so that the feature
continues from the current branch with the draft's contents intact.

**Independent test**: Start a feature from a draft and inspect the new branch,
renamed file, and preserved contents.

### Edge Cases

- Previously issued draft numbers, including numbers of promoted drafts, must
  not be reused.
- Numbers remain unique across unmerged branches in the same repository.
- The three-digit range may be exhausted.
- A draft promotion may be requested from any branch with a dirty worktree.
- Git may be unable to switch safely without overwriting existing work.
- A promotion may fail after the feature branch has been created.

## Acceptance criteria

### AC-1: Create a draft from an abstract

**Given** a user has an abstract and a draft number is available,
**When** they use `create start of new feature spec` with that abstract,
**Then** `featurespecs/DNNN-short-name.md` is created with exactly three digits
in its draft number, the supplied abstract, and a common user-story template
with placeholders for details not supplied.

### AC-2: Do not reuse draft numbers

**Given** a draft number has previously been issued, including for a draft
that has since been promoted,
**When** a later draft is created,
**Then** that previously issued draft number is not reused.

### AC-3: Report exhaustion

**Given** the three-digit draft number range is exhausted,
**When** a user requests another draft,
**Then** the request fails with a clear indication that the range is exhausted.

### AC-4: Promote the referenced draft

**Given** an existing draft and a current branch,
**When** a user starts a feature by referring to the draft and Git can switch
safely,
**Then** the next numbered feature branch is created from the current branch,
and the draft is renamed to the numbered feature filename with its contents
preserved.

### AC-5: Allow any branch and a dirty worktree for promotion

**Given** a draft, any current branch, and a dirty worktree,
**When** a user starts a feature by referring to that draft and Git can switch
safely,
**Then** neither the current branch choice nor the dirty worktree alone blocks
promotion, and the result satisfies AC-4.

### AC-6: Stop on an unsafe Git switch

**Given** a user starts a feature by referring to a draft and Git cannot switch
safely,
**When** promotion is attempted,
**Then** the operation stops without overwriting existing work.

### AC-7: Preserve feature start without a draft

**Given** a user starts a feature without referring to a draft,
**When** the existing feature-start workflow runs,
**Then** its existing behavior remains unchanged; the draft-promotion
any-branch and dirty-worktree decision does not change current initialization
safeguards.

### AC-8: Resolve draft references and preserve work on failure

**Given** a draft identified by its `DNNN` number or filename,
**When** promotion fails after the feature branch has been created,
**Then** the draft is preserved and the failure reports recovery steps.
Existing files and work must not be overwritten on a collision or failure.

## Requirements

### Functional Requirements

- **FR-001**: Create the named draft file, containing the supplied abstract and
  common user-story template with placeholders, on the specified phrase and
  abstract (AC-1).
- **FR-002**: Use exactly three digits for draft numbers, never reuse an issued
  number, and clearly fail on exhaustion (AC-1–AC-3).
- **FR-003**: Promote a referenced draft to the next numbered feature branch
  from the current branch, renaming the draft without changing its contents
  (AC-4).
- **FR-004**: Permit promotion from any branch and a dirty worktree, but stop
  without overwriting existing work if Git cannot switch safely (AC-5–AC-6).
- **FR-005**: Preserve existing non-draft feature-start behavior and current
  initialization safeguards (AC-7).
- **FR-006**: Include Abstract, User story, Acceptance criteria, and Open
  questions sections in the draft; use placeholders for unspecified details.
- **FR-007**: Keep issued draft numbers unique across unmerged branches within
  the same repository (AC-2).
- **FR-008**: Accept a draft number or filename as a reference. If promotion
  fails after branch creation, preserve the draft and report recovery steps;
  never overwrite existing work on a collision or failure (AC-8).

### Key Entities

- **Draft**: A `DNNN`-numbered feature specification containing an abstract
  and a user-story template.
- **Promoted feature**: The next numbered feature branch and renamed feature
  input derived from the referenced draft.

## Success Criteria

### Measurable Outcomes

- **SC-001**: All applicable AC-1–AC-8 scenarios pass when verified, including
  number reuse, exhaustion, safe promotion, and unsafe-switch cases.
- **SC-002**: Each successful draft promotion preserves the draft contents
  exactly in the renamed feature file.

## Open assumptions

- Draft numbering starts at `D001` and advances sequentially without reusing
  issued numbers. The short name is derived from the abstract using the
  existing feature-start naming convention. One usable word becomes
  `<word>-feature`; an abstract with no usable alphanumeric words uses
  `draft-feature`.
- The existing feature numbering and non-draft start workflow are dependencies;
  no change to them is approved except as stated for draft promotion.

## Deferred

- No specific follow-up work was agreed.

## Approval

- [x] The user agreed to the scope and acceptance criteria represented here.
- **Evidence**: The user approved the proposed scope and criteria with “yup” on
  2026-12-25.
- **Clarifications approved**: On 2026-12-25 the user agreed to uniqueness
  across unmerged branches in the same repository, preservation and recovery
  guidance after partial promotion failure, the four template sections, and
  draft references by `DNNN` or filename.
- **Naming clarification**: On 2026-12-25 the user approved the one-word and
  no-usable-word fallbacks above, and preserving direct `--help` behavior.
- **Concurrency clarification**: On 2026-12-25 the user approved failing
  closed on platforms or filesystems where protection against concurrent
  draft replacement cannot be proven.
