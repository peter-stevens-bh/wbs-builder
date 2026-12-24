# Research: Open a new WBS

## Starting state

**Decision**: Build through `WorkBreakdownStructure::new` using one
`WorkPackageSeed` at hierarchy `1` and an empty definition list.

**Rationale**: it uses existing package UUID generation and validation instead
of exposing private fields or adding a parallel constructor path.

**Alternatives considered**: `ProjectState::default()` was rejected because it
represents no current WBS, while New represents an editable unsaved WBS.

## Protection flow

**Decision**: Reuse the existing Close save/discard state machine with a typed
replacement intent.

**Rationale**: Close and New share Save/Don't Save/Cancel and verified-save
semantics. A typed `Close | New` intent prevents a successful save from
performing the wrong replacement.

## Post-New identity

**Decision**: Clear file association, display name, and format; set dirty state
immediately.

**Rationale**: the user created a new document, but no file destination exists
yet.

## Root naming

**Decision**: no hidden Name definition or literal data title is added. The
root is structurally untitled and has no attributes.

**Rationale**: the approved schema starts with no definitions, and UI may show
an accessible empty-package label without persisting a synthetic attribute.
