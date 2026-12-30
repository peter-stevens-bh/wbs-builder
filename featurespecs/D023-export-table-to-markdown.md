# Abstract

export table to markdown

# User story

As a user I want to export the WBS as a Markdown table, so that I can share it with others who are using Markdown.

# Acceptance criteria

1. Given a non-empty WBS, selecting File > Export > Markdown > Table starts the Markdown table export.
2. The exported Markdown table includes every column configured for display and every WBS row, in the table's displayed order, regardless of what fits on screen.
3. On native platforms, the export opens a Save As dialog for a file with the .md extension. Confirming the destination saves the Markdown table to that file.
4. On native platforms, if the destination file already exists, the user is asked to confirm overwriting it. Confirmation replaces the file; declining leaves the existing file unchanged.
5. In the browser, the export uses the existing browser-download behavior for a .md file, with destination and overwrite handling managed by the browser rather than an application Save As dialog.

# Open questions

None for the three agreed decisions above. The user approved the menu path, export content, and platform behavior on 2026-12-30.
