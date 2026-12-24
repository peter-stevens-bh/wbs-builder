# Research: File Close

## Reuse existing file state

**Decision**: Extend `native_file::State` rather than create a Close service.

**Rationale**: it already owns dirty state, association, Save Tasks, stale
request IDs, modal prompts, and verified versus handoff completion.

**Alternatives considered**: A separate Close controller was rejected because
it would duplicate Save ownership and invite transaction races.

## Pending Close identity

**Decision**: Store one pending-close-after-save flag in native-file state.

**Rationale**: only a matching accepted `SaveCompletion::Verified` may clear
the project; cancellation, failure, stale completion, and `HandedOff` consume
the pending action without closing.

## Empty reset

**Decision**: Use one synchronous workspace update to install
`ProjectState::default()` and reset all dependent UI/file state.

**Rationale**: this guarantees observers never see partially cleared project
data and avoids adding a new domain persistence operation.

## Discard sequence

**Decision**: Don't Save changes the first prompt into a Yes/No discard
confirmation. No project state is cleared until Yes.

**Rationale**: it preserves the approved workflow and gives a second explicit
barrier before data loss.
