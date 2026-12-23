# Contract: native WBS files

## Finalized schema

The current schema version is `1`. JSON and YAML use the same field names and
types. XML uses the same semantic fields with wrapper elements for repeated
items. Unknown fields are rejected in every representation.

The top-level fields are:

```text
schema_version: 1
attribute_definitions: ordered definitions
work_packages: packages in authoritative WBS preorder
```

Each work package contains exactly one value for every definition. Definition
and package UUID uniqueness is checked within each kind; hierarchy IDs and
codes remain stable across Save and Open.

### JSON example

```json
{
  "schema_version": 1,
  "attribute_definitions": [{
    "id": "00000000-0000-4000-8000-000000000001",
    "name": "Complete",
    "kind": "yes_no",
    "settings": {},
    "visible": true,
    "default_value": "No"
  }],
  "work_packages": [{
    "id": "00000000-0000-4000-8000-000000000101",
    "hierarchy_code": "1",
    "attributes": [{
      "definition_id": "00000000-0000-4000-8000-000000000001",
      "value": "Yes"
    }]
  }]
}
```

### XML example

```xml
<NativeDocument>
  <schema_version>1</schema_version>
  <attribute_definitions>
    <attribute_definition>
      <id>00000000-0000-4000-8000-000000000001</id>
      <name>Complete</name>
      <kind>yes_no</kind>
      <settings/>
      <visible>true</visible>
      <default_value>No</default_value>
    </attribute_definition>
  </attribute_definitions>
  <work_packages>
    <work_package>
      <id>00000000-0000-4000-8000-000000000101</id>
      <hierarchy_code>1</hierarchy_code>
      <attributes>
        <attribute>
          <definition_id>00000000-0000-4000-8000-000000000001</definition_id>
          <value>Yes</value>
        </attribute>
      </attributes>
    </work_package>
  </work_packages>
</NativeDocument>
```

### YAML example

The `.yaml` and `.yml` extensions select the same representation.

```yaml
schema_version: 1
attribute_definitions:
- id: 00000000-0000-4000-8000-000000000001
  name: Complete
  kind: yes_no
  settings: {}
  visible: true
  default_value: No
work_packages:
- id: 00000000-0000-4000-8000-000000000101
  hierarchy_code: '1'
  attributes:
  - definition_id: 00000000-0000-4000-8000-000000000001
    value: Yes
```

### Attribute settings representation

The `kind` values are `text`, `yes_no`, `integer`, `number`, `currency`,
`choice`, and `date`. Their `settings` contain:

| Kind | Settings |
|---|---|
| `text` | nullable numeric `min_length`, `max_length` |
| `yes_no` | empty object / empty XML element |
| `integer` | nullable numeric `min`, `max` |
| `number` | numeric `precision`; nullable decimal-string `min`, `max` |
| `currency` | `currency` code, `format` (`symbol` or `code`), numeric `precision` |
| `choice` | ordered `choices` string list |
| `date` | `presentation` (`short`, `medium`, `long`, or custom); nullable date-string `min`, `max` |

Number and currency values, hierarchy codes, defaults, and persisted values
are strings where preserving textual scale or segmentation matters.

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

- `Format` - unsupported extension or malformed syntax.
- `Schema` - missing, malformed, or unsupported version/structure.
- `Identity` - missing, invalid, or duplicate UUID.
- `Hierarchy` - invalid codes or relationships.
- `Reference` - value references unknown definition.
- `Value` - value violates definition rules.
- `Io` - file read/write or picker failure.
- `Cancelled` - no project mutation and no error-shaped success.

## Workspace events

Events cover:

- Open, Save, Save As.
- Open/save picker completions.
- Save, Don't Save, Cancel before Open.
- Continue Opening and Stop After Saving.

File Tasks return local messages. Only successful candidate validation may
replace project state.
