# Contract: WBS Import and Hierarchical View

This feature has no external API. This document defines the internal user-facing UI contract.

## Import action

The application exposes an import control or enabled File-menu command for selecting a file.

Input:

- One local file
- File extension or MIME type must identify `.xls`
- File must contain exactly one worksheet
- Worksheet must contain the hierarchy code, abstract, and description columns

Success result:

- The previous in-memory collection is replaced atomically
- Hierarchy code `1` becomes the root
- The hierarchy view is selected or updated
- No success message is required if the root and tree are immediately visible

Failure result:

- No work packages are replaced
- A visible, user-readable error identifies the failed validation or read category
- The previous collection, if any, remains displayed

## Hierarchy view

Each work-package box displays:

- Hierarchy code
- Abstract

Each non-root work-package box is connected visually to its direct parent.

Navigation:

- The hierarchy starts at code `1`
- Child order follows numeric hierarchy-code segment order
- The view remains usable with scrolling for hierarchies larger than the viewport

## Browser behavior

- File selection must occur through the browser
- Unsupported file formats are rejected before parsing
- File-read errors are terminal for the attempted import
- Existing menu keyboard behavior and VS Code-inspired styling remain unchanged
