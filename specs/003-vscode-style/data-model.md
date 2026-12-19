# Phase 1 Data Model: VS Code-Style Application Styling

This feature introduces no persisted entities or domain schema changes.

## Theme Palette

The presentation palette represents reusable visual values:

- Editor surface color
- Title/menu bar surface color
- Raised menu/dialog surface color
- Primary text color
- Muted text color
- Border/divider color
- Selection/hover surface color
- Focus/active accent color
- Disabled text color
- Modal overlay color
- Recovery warning color

Validation rules:

- Text and muted text remain readable against their intended surfaces.
- Disabled text is visually distinct from enabled text.
- Focus/selected/hover states differ from idle and disabled states.
- Palette values remain consistent across Iced widgets and static startup markup.

## Interactive State

The existing UI state supplies the following presentation inputs:

- Menu label idle, open, hover, and focused
- Menu item idle, hover, disabled, and keyboard highlighted
- About close idle, hover, and focused
- Loading/recovery status

No new persistent state is required. State transitions remain governed by `ShellState` and
`reduce` in the existing application model.

## Application Surfaces

- Shell/workspace
- Menu bar
- Dropdown menu
- About dialog
- Modal overlay
- Loading screen
- Recovery screen
