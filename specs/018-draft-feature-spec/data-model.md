# Data model: Draft feature specifications

## Draft

**Identity**: `DNNN` where `NNN` is exactly three decimal digits.

**Fields**

- `number`: exactly `001` through `999`
- `short_name`: existing 2-4 hyphenated lowercase convention
- `filename`: `DNNN-short-name.md`
- `abstract`: user-supplied text
- `template_sections`: Abstract, User story, Acceptance criteria, Open questions

**Validation**

- Number is never reused after issuance, promotion, deletion, or range exhaustion.
- Filename is unique before creation.
- A referenced draft must resolve to exactly one existing file.
- The Abstract section is never empty.
- Placeholder text is allowed only for details not supplied.

**State transitions**

```text
Issued -> Available for promotion -> Promoted
Issued -> [file write failure] -> Issued-without-file
```

The issued-without-file state is intentionally still consumed; recycling would
violate never-reuse. It is reported as a recovery condition by creation tooling
if encountered.

## Issued draft record

**Storage**: Git ref `refs/drafts/issued/DNNN`

**Fields**

- `number`
- `target_commit`: current HEAD commit used as a non-semantic ref target

**Validation**

- Candidate ref must not exist.
- Existing draft files in local/remote branch trees also count as issued.
- D999 is consumed by the highest-number check; no D1000 or shorter value is
  emitted.

## Promoted feature

**Identity**: existing sequential feature number plus short name,
for example `019-draft-feature-spec`.

**Derived fields**

- `feature_number`
- `branch_name`
- `feature_filename`: `featurespecs/019-draft-feature-spec.md`

**Relationships**

- A promoted feature retains the complete byte content of its Draft.
- The Draft number remains issued and is not returned to the allocation pool.
- Existing non-draft feature identity allocation is preserved.
