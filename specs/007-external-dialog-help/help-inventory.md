# External Dialog Help Inventory

Status: inventory classification approved by the user on 2026-12-19.
Unavailable-help feedback and safe-fit geometry remain undecided. This
approval classifies existing copy only; it does not mean the help UI or text
has been moved.

## Method

The inventory was derived from the dialog component views and their local
state/tests. The scope is the application's modal views, including nested
settings and confirmation dialogs. Native file-picker dialogs and menu overlays
were checked only to the extent that they are not component dialogs.

## Dialog Inventory

| Dialog / state | Existing visible text | Approved classification | Conditions | Source location | Evidence / coverage |
|---|---|---|---|---|---|
| Attributes | Existing instructional text, including keyboard shortcuts and staged-save guidance. | **Move to external help**; preserve the existing wording and meaning. | Main Attributes dialog. | `src/ui/components/stdwidget_attribute_editor.rs:1160-1165` | Modal routing/focus tests exist; shortcut behavior has focused tests. No view-text inventory test exists. |
| Removal confirmation | Confirmation consequences and its keyboard navigation/cancellation instructions. | **Exclude the entire confirmation from help migration**. Keep all existing text visible, including consequences and cancellation instructions; show no help icon. | Only when `confirming_removal` is set. | `src/ui/components/stdwidget_attribute_editor.rs:1102-1124` | Removal staging and confirmation keyboard tests exist. |
| Yes/No settings | Accepted forms/default rule, Escape and staged-save text. | **Move all existing instructional text to external help**; preserve wording and meaning. Keep validation errors separate and visible. | Nested under Attributes. | `src/ui/components/stdwidget_boolean_settings.rs:76-106` | Staging, validation, route and Escape tests exist. Existing prose is not asserted through a view inventory test. |
| Choice settings | Comma-separated choice format, default rule, list/shortcut behavior and staged-save text. | **Move all existing instructional text to external help**; preserve wording and meaning. Keep validation errors separate and visible. | Nested under Attributes. | `src/ui/components/stdwidget_choice_settings.rs:138-188` | Nested validation, default and route tests exist. No external-help view test. |
| Integer settings | Inclusive/optional bounds; field movement, Save and Escape shortcuts; staged-save text. | **Move all existing instructional text to external help**; preserve wording and meaning. Keep validation errors separate and visible. | Nested under Attributes. | `src/ui/components/stdwidget_integer_settings.rs:124-175` | Open/save/cancel, blur, bound and navigation tests exist. No external-help view test. |
| Number settings | Precision, inclusive optional bounds, regional separators/default rule, movement/Save/Escape and staged-save text. | **Move all existing instructional text to external help**; preserve wording and meaning. Keep validation errors separate and visible. | Nested under Attributes. | `src/ui/components/stdwidget_number_settings.rs:211-273` | Regional input, validation, staged-save and route tests exist. No external-help view test. |
| Date settings | Locale/Gregorian presentation; Ctrl+Enter/Escape and staged-save instructions; custom-format pattern/example and component syntax; bounds/local-or-ISO/default rule. | **Move all existing instructional text to external help**; preserve wording and meaning. Preserve the existing conditional behavior of custom-format help. Keep validation errors separate and visible. | Custom pattern text/example appears only for `DateFormat::Custom`; base text appears in all Date settings. | `src/ui/components/stdwidget_date_settings.rs:260-335` | Date settings tests cover custom patterns, bounds, defaults, initial focus and application routing. No external-help view test. |
| Work-package/attribute value editor | Existing-attribute title and field label/placeholder; work-package hierarchy code, attribute labels/values and date “editing is not yet supported” status text. | **Exclude**; no help icon. Preserve labels, placeholders, status text and validation behavior. | Package mode has several field types; date field is conditional; existing-attribute mode is a separate target. | `src/ui/components/stdwidget_value_editor.rs:359-395`, `399-445` | State, blur, save/cancel and package validation tests exist; modal routing tests exist. |
| About | Product tagline and purpose text. | **Exclude**; keep all About content visible and show no help icon. | Open from Help menu. | `src/view.rs:243-257` | Modal and close-focus tests exist, plus menu route tests. |
| Currency settings (inline in Attributes) | No prose beyond table labels and validation; precision/currency/format/default are editable cells. | **Exclude**; preserve labels and validation; no help icon. | Inline by selected attribute kind; no separate dialog panel. | `src/ui/components/stdwidget_attribute_editor.rs:1540-1550` and currency column construction `1142-1150` | Currency validation and staged-save tests exist. No separate dialog view or help text exists. |
| Text settings | Optional bounds, Unicode scalar length counting, Save staging, and Escape/Cancel behavior. | Preserve the labels, help, and validation; no help icon unless the current type-dialog migration defines one. | Nested child dialog for selected Text attribute. | `src/ui/components/stdwidget_text_settings.rs` | Dialog, model, editor-routing, cancellation, staging, and parent-save tests cover this flow. |

## Approved Help Classification

Approved classification:

- Attributes instructional text, including shortcuts and staged-save guidance.
- All identified instructional text in Yes/No, Choice, Integer, Number and
  Date settings, including shortcuts and staged-save guidance.
- Date custom-format text, with its existing `DateFormat::Custom` condition
  preserved.

## Excluded from Help Migration

- Entire removal confirmation, including its confirmation consequences and
  existing cancellation instructions; all its current text remains visible.
- About content; it remains visible without a help icon.
- Existing-attribute and work-package value editors.
- Inline Currency settings.
- Native file-picker/import dialog, which is operating-system UI rather than
  an application `stdwidget_dialog::panel`.

Validation errors, labels, placeholders and confirmation consequences are
not help to migrate. Keep them visible and preserve their existing behavior.
This classification does not change existing wording, select unavailable-help
feedback, define safe-fit geometry, or establish fit at 1280 x 720.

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
- The source and visible UI are unchanged by this inventory; the approved
  migration has not yet been implemented. No unavailable-help behavior, help
  panel dimensions, keyboard/focus implementation or 1280x720 fit result was
  inferred.

## Approval

- On 2026-12-19, the user explicitly approved the classification recorded
  above: move the identified instructional text—including shortcuts and
  staged-save guidance—to external help; preserve conditional Date custom
  format help; exclude the removal confirmation in its entirety, About, value
  editors, inline Text/Currency settings and the native file picker. Preserve
  confirmation consequences, validation errors, About content, labels and
  other excluded content visibly and unchanged. Preserve existing help
  wording and conditional behavior.
- This approval does **not** approve showing or omitting unavailable-help
  feedback and does **not** approve safe-fit geometry. Neither status-feedback
  option is settled. No help UI/content migration is claimed complete.
