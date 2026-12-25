# Feature Abstract: Draft feature spec

**Feature Number**: 018

**Short Name**: `draft-feature-spec`

**Feature Branch**: `018-draft-feature-spec`

**Status**: Requirements agreed

**Spec**: [spec.md](./spec.md)

## Abstract

Create a numbered draft feature specification from an abstract and later
promote it to a numbered feature branch while preserving its contents. Draft
promotion can start from any branch and a dirty worktree when Git can switch
safely; non-draft feature start remains unchanged.

## Progress

- [x] Requirements agreed
- [ ] Specification clarified
- [ ] Plan created
- [ ] Tasks created
- [ ] Implementation completed
- [ ] Integration verified
- [ ] Manual verification completed

## Acceptance Criteria Summary

- The specified phrase and abstract create a `DNNN` draft with the abstract
  and a common user-story template with placeholders.
- Draft numbers have exactly three digits, are never reused, and produce a
  clear failure when the range is exhausted.
- Starting from a referenced draft creates the next numbered feature branch
  from the current branch and renames the draft without changing its contents.
- Promotion permits any branch and a dirty worktree; an unsafe Git switch
  stops without overwriting existing work.
- Feature start without a draft and current initialization safeguards remain
  unchanged.

## Notes

- The user's any-branch/dirty-worktree decision concerns future draft
  promotion, not current initialization.
- Number allocation details, template sections, reference syntax, collision
  and other failure handling, and partial-promotion recovery are unspecified;
  material product decisions require clarification before design.
- No follow-up work was explicitly deferred.

## Evidence and Next Gate

| Milestone or criterion | Evidence | Outcome |
|------------------------|----------|---------|
| Requirements agreed | User supplied the approved scope verbatim, reported prior approval with “yup”, and instructed persistence on 2026-12-25. | pass |
| Specification clarified | Unspecified details are recorded in [spec.md](./spec.md). | not completed |
| Implementation and verification | No implementation or verification evidence supplied. | not completed |

**Next Gate**: Specification clarification; resolve material open product
decisions before design.
