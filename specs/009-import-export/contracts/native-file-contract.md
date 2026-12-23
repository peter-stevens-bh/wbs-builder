# Contract: native WBS files

## Open

Input: selected bytes and detected/selected format.

Output:

```rust
Result<ProjectCandidate, NativeFileError>
```

The complete document is decoded and validated before any project mutation.
`ProjectCandidate` may represent a populated WBS, a definition-only project, or
the approved empty project because the domain's `WorkBreakdownStructure` alone
cannot represent every valid native-file state.

## Save

Input: current `ProjectState`, format, and destination association.

Output: serialized bytes plus explicit Save success/failure.

Serialization must include schema version, definitions, packages, ordering,
visibility, settings, defaults, UUIDs, hierarchy, and values.

Browser Blob fallback first collects a filename and JSON/XML/YAML format through
an application Save As dialog. Cancellation is not a save; a completed browser
download is reported as `HandedOff`, not `Verified`.

## Error categories

- `Format` — unsupported extension or malformed syntax.
- `Schema` — missing, malformed, or unsupported version/structure.
- `Identity` — missing, invalid, or duplicate UUID.
- `Hierarchy` — invalid codes or relationships.
- `Reference` — value references unknown definition.
- `Value` — value violates definition rules.
- `Io` — file read/write or picker failure.
- `Cancelled` — no project mutation and no error-shaped success.

## Workspace events

Events cover:

- Open, Save, Save As.
- Open/save picker completions.
- Save, Don't Save, Cancel before Open.
- Continue Opening and Stop After Saving.

File Tasks return local messages. Only successful candidate validation may
replace project state.
