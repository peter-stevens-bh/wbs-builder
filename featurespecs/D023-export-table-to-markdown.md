# Abstract

export table to markdown

# User story

As a user I want to export the WBS as a Markdown table, so that I can share it with others who are using Markdown.

# Acceptance criteria

1. Given a non-empty WBS, selecting File > Export > Table starts the table export.
2. The exported Markdown table includes every column configured for display and every WBS row, in the table's displayed order, regardless of what fits on screen.
3. On native platforms, the export opens a Save As dialog for a file with the .md extension. Confirming the destination saves the Markdown table to that file.
4. On native platforms, if the destination file already exists, the user is asked to confirm overwriting it. Confirmation replaces the file; declining leaves the existing file unchanged.
5. In the browser, the export uses the existing browser-download behavior for a .md file, with destination and overwrite handling managed by the browser rather than an application Save As dialog.

Note: All table export formats share File > Export > Table. Selecting .md determines Markdown output; there are no format-specific menu entries. The user approved this shared path and extension-driven format selection on 2026-12-30.

# Approval

The user approved this draft's scope and acceptance criteria on 2026-12-30 ("All approved"). This approval does not start implementation.

# Open questions

No blocking product questions remain for the approved scope.

