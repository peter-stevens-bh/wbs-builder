# Implementation Plan: Native WBS import and export

**Branch**: `009-import-export` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

## Summary

Implement complete native WBS persistence through File > Open, Save, and Save
As for JSON, XML, YAML, and YML. Decode through one versioned serializer-neutral
document schema, validate the entire candidate, and atomically replace project
state only on success. Isolate native and browser file access from persistence
and workspace orchestration.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: Iced 0.14, existing `serde`, `rfd`, `web-sys`, and
`tokio`; add compatible Serde serializers for JSON, XML, and YAML

**Storage**: User-selected native files; in-memory `ProjectState`

**Testing**: `cargo test --bin wbs-builder`, format round-trip/invalid-file
tests, workspace transaction tests, browser bootstrap tests, rustdoc

**Target Platform**: Native Windows and WebAssembly/browser

**Project Type**: Single Rust Iced application with a core domain library

**Performance Goals**: Small dialogs and file operations remain interactive;
potentially expensive parse/write work is isolated in Tasks/worker boundaries
where required

**Constraints**: Atomic open/save behavior; no current-WBS change on failure or
cancel; current schema version only; equivalent JSON/XML/YAML schema; 1280 x 720
minimum viewport; browser download/File System Access adapter and native `rfd`
adapter

**Scale/Scope**: One complete WBS with ordered definitions and work packages;
new persistence subsystem plus File workflows

## Constitution Check

*GATE: Passed before research and rechecked after Phase 1.*

- **Rust 2024 / Windows + WASM**: Complies through separate platform adapters.
- **Strong identifiers**: DTO strings convert into typed UUID-backed IDs; raw
  strings do not leak through domain traits.
- **Iced state/message ownership**: file picker and completion events are routed
  through Workspace messages and Tasks.
- **Model placement**: portable document conversion/validation is built from
  domain model types and domain construction rules.
- **Atomic correctness**: candidate data is fully parsed and validated before
  project replacement.
- **Test-first**: round-trip, malformed input, transaction, cancellation, and
  dirty-workflow tests are required.
- **Minimal dependencies**: one compatible serializer per supported format is
  justified by the external contract.
- **File/method guidance**: split persistence format, validation, workspace
  orchestration, and platform access modules.

No constitution violation requires justification.

## Project Structure

### Documentation

```text
specs/009-import-export/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── native-file-contract.md
└── tasks.md
```

### Source Code

```text
src/
├── persistence/
│   ├── mod.rs
│   ├── document.rs
│   ├── validation.rs
│   ├── format.rs
│   ├── json.rs
│   ├── xml.rs
│   └── yaml.rs
├── app/
│   └── workspace/
│       └── native_file.rs
├── model/
└── startup.rs

web/
└── bootstrap.js
```

**Structure Decision**: Keep the portable document schema, format adapters, and
validation in `src/persistence`. Workspace orchestration and dirty/current-file
state live in `src/app/workspace`. Platform picker/save implementations remain
in `startup.rs` plus the browser bridge. Candidate construction remains in the
domain layer.

## Phase 0: Research

See [research.md](./research.md). The product and UX gates are resolved. Dirty Open prompts before the picker;
unnamed Save follows Save As; the post-save prompt retains Continue Opening /
Stop After Saving; and an unverifiable browser download is not treated as a
verified save.

## Phase 1: Design

See [data-model.md](./data-model.md),
[contracts/native-file-contract.md](./contracts/native-file-contract.md), and
[quickstart.md](./quickstart.md).

Post-design Constitution Check: passed.

## Architecture Gate

Use a workspace-owned native-file state machine with tagged Iced Tasks, one
serializer-neutral DTO graph, one validated domain restoration boundary, and
native/browser platform adapters returning typed completion outcomes. A full
`ProjectCandidate` is committed only after whole-file validation.

The browser fallback decision is resolved: the browser uses an application Save As dialog for
filename and JSON/XML/YAML selection. Blob handoff remains an unverified save
and keeps the project dirty.

## Architecture Summary

- Workspace owns dirty/current-file state and the native-file state machine.
- A tagged request ID isolates every picker, decode, and write completion.
- JSON, XML, and YAML adapters translate bytes to one `NativeDocument` DTO.
- One domain restoration boundary validates the complete DTO and creates a
  `ProjectCandidate`; only a complete candidate reaches atomic project commit.
- Native I/O uses `rfd` and worker Tasks. Browser I/O uses the JS bridge,
  File System Access when available, and Blob handoff otherwise.
- File prompts are modal, mutually exclusive with editing dialogs, and route all
  child Tasks to Workspace and App explicitly.
- Implementation proceeds from persistence/validation, to domain restoration
  and atomic commit, then workflow state, native/browser adapters, and UI.

## Import and Save Ownership

There is no separate Export workflow. Existing Excel Import remains independent:

```text
File > Open
  -> platform picker
  -> JSON / XML / YAML decode
  -> NativeDocument validation
  -> validated ProjectCandidate
  -> atomic ProjectState replacement

File > Save / Save As
  -> ProjectState snapshot
  -> NativeDocument
  -> JSON / XML / YAML encode
  -> native or browser save adapter

File > Import
  -> existing Excel-only workflow
  -> existing workbook conversion and replacement
```

| Responsibility | Owner |
|---|---|
| Open, Save, Save As orchestration and prompts | `src/app/workspace/native_file.rs` |
| Serializer-neutral document graph | `src/persistence/document.rs` |
| Whole-file validation | `src/persistence/validation.rs` |
| JSON, XML, YAML adapters | `src/persistence/json.rs`, `xml.rs`, `yaml.rs` |
| Format/extension detection | `src/persistence/format.rs` |
| Domain identity restoration | domain model restoration boundary |
| Atomic project replacement | `src/app/project.rs` |
| Native picker and file I/O | `src/startup.rs` |
| Browser picker, FSA save, and Blob handoff | `src/startup.rs`, `web/bootstrap.js` |
| Excel Import | existing `src/app/workspace/import.rs` |

The dependency direction is intentionally one-way:

```text
platform adapter
  -> native-file workflow state machine
  -> persistence adapter
  -> NativeDocument
  -> domain validation and restoration
  -> ProjectCandidate
  -> ProjectState::replace_native()
```

Platform and serializer code never mutates project state. Excel Import is not
called by the native-file workflow.

## Implementation Sequence

Each step is independently testable and must be committed only after its
focused red-green-refactor cycle and relevant checks pass.

1. **Persistence types and format detection**
   - Add the versioned `NativeDocument` DTOs and typed persistence errors.
   - Detect JSON, XML, YAML, and YML case-insensitively.
   - First tests: required schema version, unsupported format, and empty
     document structure.

2. **Format adapters**
   - Implement JSON, XML, and YAML encode/decode to and from the same DTO.
   - First tests: populated and empty DTO round trips for every format.

3. **Domain identity restoration**
   - Add validated restoration constructors for persisted typed IDs and
     complete domain values without exposing private storage.
   - First tests: UUID preservation, invalid IDs, and same-kind duplicates.

4. **Whole-file candidate validation**
   - Validate definitions, defaults, hierarchy, references, and values before
     constructing a `ProjectCandidate`.
   - First tests: each AC-7 failure leaves no candidate.

5. **Atomic project replacement**
   - Add `ProjectState::replace_native`.
   - First tests: successful all-at-once replacement, empty replacement, and
     no mixed old/new state after failure.

6. **Native-file workflow state machine**
   - Add `native_file::State`, typed events, tagged request IDs, dirty state,
     prompt transitions, and explicit verified/handoff/cancel/failure outcomes.
   - First tests: dirty Open choices, verified Save continuation, cancellation,
     stale completions, and Blob handoff remaining dirty.

7. **Dirty-state integration**
   - Notify the native-file state only after successful edit, import, and undo
     transactions.
   - Ensure successful native Open or verified Save clears dirty state.
   - First tests cover every project mutation boundary.

8. **Native platform integration**
   - Add `rfd` Open and Save/Save As Tasks, read/write completions, destination
     association, and case-insensitive filters.
   - First native smoke tests cover picker cancellation and I/O failure.

9. **Browser platform integration**
   - Add separate browser native-file picker bridge and request IDs.
   - Implement File System Access verified writes.
   - Implement filename/format dialog plus Blob handoff without clearing dirty
     state.
   - First tests use scripted bridge outcomes.

10. **UI and modal integration**
    - Enable Open, Save, and Save As.
    - Add Save / Don't Save / Cancel, Continue Opening / Stop After Saving, and
      browser fallback Save As dialogs.
    - Add focus, Escape, modal isolation, error feedback, and announcements.
    - First tests verify routing and that no Task is dropped.

11. **Integration and manual verification**
    - Run format round trips, invalid-file atomicity, native/WASM builds,
      rustdoc, and the full test suite.
    - Manually verify native file pickers, browser FSA/Blob behavior, keyboard
      navigation, focus restoration, and cancellation.

## Complexity Tracking

No constitution violations require justification.
