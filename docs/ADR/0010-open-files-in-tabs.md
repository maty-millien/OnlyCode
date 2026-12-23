# 0010: Open files in tabs

- Status: Accepted
- Date: 2026-12-22

## Context

ADR 0008 opens one file at a time. Moving between two files meant finding them again in the explorer, and lost the position in each file.

## Decision

Each open file has a tab above the code. `OpenFiles`, in `ui`, holds the list and which tab is active.

- Clicking a file in the explorer opens a tab just after the active one. If the file already has a tab, that tab becomes active and the file is read again.
- Clicking a tab does not read the file again.
- Each tab keeps its scroll position.
- Closing the active tab shows the one on its right, or on its left if it was the last.
- Tabs with the same file name also show enough parent folders to tell them apart, such as `ui/src`.
- Opening another folder closes all tabs.

| Action | macOS | Linux and Windows |
|---|---|---|
| Close the tab | Cmd+W, or middle click | Ctrl+W, or middle click |
| Next tab | Ctrl+Tab | Ctrl+Tab |
| Previous tab | Ctrl+Shift+Tab | Ctrl+Shift+Tab |

Highlighting of ADR 0009 continues in tabs that are not active. A path has only one tab, so the path tells which tab receives the colors. Closing a tab stops its work.

## Consequences

- Every open file stays in memory.
- Tabs are not restored when the app starts again.
- Closing a tab will need to ask about unsaved changes, once files can be edited.
