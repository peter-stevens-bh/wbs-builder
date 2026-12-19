# Research: Common Table Component

## Decision: Extract shared table presentation and resizing into `src/ui/components`

**Rationale**: The existing WBS table mixes Iced table assembly, shared visual constants, border rendering, separator hit-testing, and WBS-specific cell rendering. Extracting the reusable mechanics into `src/ui/components/stdwidget_table.rs` centralizes styling and boilerplate while retaining feature-specific rendering in `src/view/wbs_table.rs`, matching the available componentize convention.

**Alternatives considered**:
- Keep the implementation in `src/view/wbs_table.rs`: rejected because it does not satisfy shared-widget reuse or centralize styling.
- Create a WBS-specific wrapper only: rejected because it would duplicate Iced boilerplate and cannot serve future tables.
- Replace Iced table widgets with a custom renderer: rejected because it is broad, risky, and unnecessary.
- Place the shared implementation under `src/ui/widgets`: rejected because it conflicts with the componentize skill's required `src/ui/components` module convention.

## Decision: Use generic rows and column definitions

**Rationale**: A domain-independent contract can accept row values and render each cell through caller-provided elements. This keeps hierarchy codes and work-package data outside the common widget.

**Alternatives considered**:
- Pass `WorkBreakdownStructure` into the common widget: rejected because it creates a reverse/domain dependency.
- Return only a configured Iced table element: insufficient for resizing and separator hit-testing because the wrapper also needs reusable geometry and state.

## Decision: Preserve existing state ownership

**Rationale**: Column widths, selection, active editing, and context menus remain feature state. The shared widget owns reusable presentation and geometry while existing application state continues to control behavior.

**Alternatives considered**:
- Move all table state into the common component: rejected because it would absorb WBS editing and application actions unrelated to widget presentation.
- Duplicate state in the common and feature widgets: rejected because it risks drift and inconsistent behavior.

## Decision: Use Iced widget-tree state for component-local interaction state

**Rationale**: Iced custom widgets can store interaction state such as drag/hover tracking in their child `Tree` state without leaking that state into application state. Persistent widths remain external because imports and view switches must preserve or reset them at the application level.

**Alternatives considered**:
- Store all interaction state in `App`: already used for widths, but an isolated component should not require applications to know Iced separator mechanics.
- Store persistent widths inside Iced state: rejected because the widths must survive component recreation and successful/failed import rules.
