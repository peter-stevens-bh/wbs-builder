# External Dialog Help Inventory

Status: bounded product/UX discovery draft; no inventory classification or
unavailable-help decision is approved by this file.

## Method

The inventory was derived from the dialog component views and their local
state/tests. The scope is the application's modal views, including nested
settings and confirmation dialogs. Native file-picker dialogs and menu overlays
were checked only to the extent that they are not component dialogs.

## Dialog Inventory

| Dialog / state | Existing visible text that may be help | Classification | Conditions | Source location | Evidence / coverage |
|---|---|---|---|---|---|
| Attributes | One sentence lists keyboard navigation and staging/Save shortcuts. | Tentatively **candidate contextual help**. This is instructional rather than a validation/label/example; however, whether shortcut text that is also core operating instruction belongs in external help needs confirmation. | Main attributes dialog, all preconditions/states. | `src/ui/components/stdwidget_attribute_editor.rs:1160-1165` | Modal routing/focus tests exist; shortcut behavior has focused tests. No view-text inventory test exists. |
| Removal confirmation | “Remove '{name}'…” explains staged/removal consequences; a second sentence states keyboard navigation and cancellation. | **Not candidate help**: essential confirmation and cancellation instructions. Consequence text is contextual but is part of the confirmation decision, not optional help. | Only when `confirming_removal` is set. | `src/ui/components/stdwidget_attribute_editor.rs:1102-1124` | Removal staging and confirmation keyboard tests exist. No external-help text treatment is defined. |
| Yes/No settings | Accepted forms/default rule and Escape; staged-save sentence. | Tentatively **candidate contextual help**; validates separate from field error text. | Nested under Attributes. | `src/ui/components/stdwidget_boolean_settings.rs:76-106` | Staging, validation, route and Escape tests exist. Existing prose is not asserted through a view inventory test. |
| Choice settings | Comma-separated choice format, default rule, list/shortcut behavior, staged-save sentence. | Tentatively **candidate contextual help**; one or more lines also communicate keyboard/action semantics. | Nested under Attributes. | `src/ui/components/stdwidget_choice_settings.rs:138-188` | Nested validation, default and route tests exist. No external-help view test. |
| Integer settings | Inclusive/optional bounds; field movement, Save and Escape shortcuts; staged-save sentence. | Tentatively **candidate contextual help**. | Nested under Attributes. | `src/ui/components/stdwidget_integer_settings.rs:124-175` | Open/save/cancel, blur, bound and navigation tests exist. No external-help view test. |
| Number settings | 0–9 precision, inclusive optional bounds, regional separators/default rule, movement/Save/Escape, staged-save sentence. | Tentatively **candidate contextual help**. | Nested under Attributes. | `src/ui/components/stdwidget_number_settings.rs:211-273` | Regional input, validation, staged-save and route tests exist. No external-help view test. |
| Date settings | Locale/Gregorian presentation; Ctrl+Enter/Escape and staged-save instructions; custom-format pattern/example text and component syntax; bounds/local-or-ISO/default rule. | Tentatively **candidate contextual help**. Custom pattern example and syntax are clearly contextual and **conditional**. | Custom pattern text/example appears only for `DateFormat::Custom`; base text appears in all Date settings. | `src/ui/components/stdwidget_date_settings.rs:260-335` | Date settings tests cover custom patterns, bounds, defaults, initial focus and application routing. No external-help view inventory test. |
| Work-package/attribute value editor | The existing-attribute variant has only title and field label/placeholder. The work-package variant has hierarchy code and attribute labels, values, and date “editing is not yet supported” status text. | **No identified help**. A distinction is needed: value constraints/errors are validation, labels/placeholders are labels, and date unsupported text is status/limitation—not optional contextual help. | Package mode has several field types; date field is conditional; existing-attribute mode is a separate target. | `src/ui/components/stdwidget_value_editor.rs:359-395`, `399-445` | State, blur, save/cancel and package validation tests exist; modal routing tests exist. No help-copy classification test. |
| About | Product tagline and purpose text. | **No identified help**: informational dialog content, not instructions for an editing task. | Open from Help menu. | `src/view.rs:243-257` | Modal and close-focus tests exist, plus menu route tests. |
| Currency settings (inline in Attributes) | No prose beyond table labels and validation; precision/currency/format/default are editable cells. | **No identified help**. Labels and validation are not currently identifiable as help. | Inline by selected attribute kind; no separate dialog panel. | `src/ui/components/stdwidget_attribute_editor.rs:1540-1550` and currency column construction `1142-1150` | Currency validation and staged-save tests exist. No separate dialog view or help text exists. |
| Text settings (inline in Attributes) | Min/Max/Default table labels and validation text. | **No identified help**. There is no separate text-settings dialog and no current instructional prose. | Inline by selected Text attribute. | `src/ui/components/stdwidget_attribute_editor.rs:1147-1150`, `1440-1478`, `1547-1550` | Text constraints and save tests exist. No inventory or external-help view test. |

## Clearly Contextual Help Candidates

Tentative recommendations:

- Attributes shortcut sentence.
- Yes/No accepted values/default and staged-save/Escape text.
- Choice format/default/keyboard/staged-save text.
- Integer bounds/navigation/staged-save text.
- Number precision/separator/bounds/navigation/staged-save text.
- Date base and custom-format/bounds text, with custom-format content conditional.

## Dialogs Without Identified Help

Tentative recommendation:

- Removal confirmation.
- About.
- Existing-attribute and work-package value editors.
- Inline Currency and Text settings.
- Native file-picker/import dialog, which is an operating-system UI rather than
  an application `stdwidget_dialog::panel`.

## Ambiguities That Need Explicit Product/UX Decisions

1. **Shortcut/operating-instruction classification.** The Attributes sentence
   and several settings lines are clearly instructional. Are they optional
   “contextual help” to migrate externally, or are they essential operating
   instructions that must remain visible because users need them while
   editing? This is the main inventory scope ambiguity.
2. **Staged-save/Escape lines.** In settings dialogs, staging statements and
   Escape cancellation can be treated as essential state semantics or
   contextual help. The tentative recommendation is contextual help, but the
   product owner did not approve that classification.
3. **Conditional Date custom format.** The custom pattern example and syntax
   are clearly contextual; confirm whether they move as one conditional help
   block or remain inline as labels/examples.
4. **About and removal confirmation.** Tentatively no external help affordance.
   Confirming these exclusions would preserve the scope for all dialogs with
   help and avoid icons on information/decision dialogs.

These decisions do not change existing wording or select unavailable-help
feedback, geometry, or 1280x720 fit behavior.

## Evidence and Coverage Limitations

- Source evidence covers the actual Rust view constructors and nested state
  branches for all discovered modal scopes:
  `ABOUT_SCOPE`, `DEFINITIONS_SCOPE`, `CONFIRM_SCOPE`, `BOOLEAN_SCOPE`,
  `CHOICE_SCOPE`, `DATE_SCOPE`, `INTEGER_SCOPE`, `NUMBER_SCOPE`, and
  `PACKAGE_SCOPE`.
- Tests cover modal routing, nested settings, validation, staged drafts,
  cancel/save behavior, confirmation, focus and keyboard shortcuts in many
  cases. No automated test currently enumerates dialog help or asserts whether
  each dialog has a help affordance.
- No browser or native screenshot/view render was used for this inventory.
  Discovery is source-based only; it does not establish visual length,
  wrapping, fit, or 1280x720 safe geometry.
- No wording or code was changed. No unavailable-help behavior, help panel
  dimensions, keyboard/focus implementation or 1280x720 fit result was
  inferred.
