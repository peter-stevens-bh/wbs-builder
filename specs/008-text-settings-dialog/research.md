# Research: Text settings dialog

## Domain ownership

**Decision**: Introduce `TextSettings`, `TextSettingsDraft`, and `TextType` in
`src/model/attribute_definition/text.rs`.

**Rationale**: The constitution requires type behavior in the model. The
current Text behavior is in the shared `attribute_definition.rs`, while
Integer, Boolean, Choice, and Number already use type-specific adapters. This
feature should not add a new exception to the shared-file pattern.

**Alternatives considered**:

- Validate directly inside `stdwidget_text_settings.rs`: rejected because it
  duplicates domain rules and couples validation to Iced.
- Keep all Text logic in the shared file: rejected because it prevents this
  type from following the established type-adapter organization.

## Draft representation

**Decision**: Store minimum and maximum as `String`; Text has no configurable
default.

**Rationale**: Length inputs may temporarily be empty or invalid, and those
states must remain editable after blur or failed Save. Converting too early
would discard user input or create silent coercion. Defaults remain supported
for other attribute types, but existing Text defaults are cleared.

**Alternatives considered**:

- `Option<String>`: rejected because an empty field already represents
  unconfigured input and does not need a second absence state.
- `Option<usize>`: rejected because it cannot represent temporarily invalid
  decimal/negative input.

## Validation

**Decision**: Validation returns normalized `TextSettings`:

- blank minimum/maximum become `None`;
- parsed minimum/maximum are `usize`;
- minimum must not exceed maximum;
- configured bounds cannot exceed 160;
- Text definition defaults are always empty.

**Rationale**: This matches existing Text value semantics and the approved
acceptance criteria.

## Child contract

**Decision**: `State::new(AttributeDefinition)` and
`DialogOutcome<AttributeDefinition>`.

**Rationale**: This preserves ID, name, visibility, type, and unchanged fields.
Save returns a complete definition; Cancel returns no definition. It also
matches every other current type-settings child.

## Parent integration

**Decision**: Add `SettingsDialog::Text(usize, text_settings::State)`,
`Event::TextSettings(text_settings::Event)`, and use the existing normalized
settings update path.

**Rationale**: The six existing child variants already share one normalized
outcome. Text should participate in that adapter rather than add a parallel
mechanism.

## Text row settings action

**Decision**: Show the row's Edit/Settings control for Text as for other
configured types.

**Rationale**: Text was the only type with `OpenTypeSettings` disabled while
its settings existed. The approved trigger requires Edit and F3 for Text.

## Persistence and compatibility

**Decision**: Child Save stages only. Parent Save continues to validate existing
work-package values against the updated definition.

**Rationale**: This is already the parent editor's transaction boundary and is
explicitly preserved by the specification.

## UX and focus

**Decision**: Follow existing two-field settings dialogs and `dialog-rules`.

- Initial focus: minimum length.
- Navigation: Enter/Tab/Shift+Tab/arrow behavior from existing child dialogs.
- Fields: Minimum, Maximum.
- Save left of Cancel.
- Blur and Save validation with field-level errors.
- Escape maps to child Cancel.

**Rationale**: No new interaction model is needed; consistency reduces risk
and keeps automated and manual verification aligned.
