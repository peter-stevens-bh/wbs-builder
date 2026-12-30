# Abstract

export table to word

# User story

As a user I want to export the WBS as a Word table, so that I can share it with others.

# Acceptance criteria

1. Given a non-empty WBS, selecting File > Export > Table starts the table export.
2. The exported Word table includes every column configured for display and every WBS row, in the table's displayed order, regardless of what fits on screen.
3. On native platforms, the export opens a Save As dialog supporting .doc and .docx. Confirming the destination saves the Word table in the format corresponding to the selected extension.
4. On native platforms, if the destination file already exists, the user is asked to confirm overwriting it. Confirmation replaces the file; declining leaves the existing file unchanged.
5. In the browser, the export uses the existing browser-download behavior for a .doc or .docx file in the corresponding format, with destination and overwrite handling managed by the browser rather than an application Save As dialog.

Note: All table export formats share File > Export > Table. The selected extension determines the export type; there are no format-specific menu entries. The user approved this shared path and support for .doc and .docx on 2026-12-30.

# Approval

The user approved this draft's scope and acceptance criteria on 2026-12-30 ("All approved"). This approval does not start implementation.

# Open questions

No blocking product questions remain for the approved scope.

