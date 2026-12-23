# 0008: Open files read-only first

- Status: Accepted. ADR 0010 replaces opening one file at a time.
- Date: 2026-12-22

## Context

ADR 0002 plans to open a folder, then edit and save a file. Reading a file is the first useful step, and it does not need to deal with unsaved changes.

## Decision

Clicking a file in the explorer opens it in the main area, one file at a time, without editing. `project` reads it and `ui` draws only the visible lines.

`project` refuses files over 5 MB, files that are not UTF-8 text and anything that is not a regular file. The file is read on the main thread, and the size limit keeps this short.

When a file cannot be opened, the error is shown and the previous file stays open.

## Consequences

- A file changed on disk is not updated on screen until it is clicked again.
- Editing will need its own way to hold text and unsaved changes, in `project`.
