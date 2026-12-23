# 0013: Compare files side by side

- Status: Accepted
- Date: 2026-12-22

## Context

Agents change files, and the user needs to review what they did, in two columns joined by curves, as in JetBrains.

## Decision

The left side is the last commit and the right side is the file on disk. Comparing with the index would show nothing for a file that is fully staged.

Each side is a list of rows of the same height. A row is a line, a part of a long line, or a fold. GPUI's `uniform_list` needs one height for all items, and the curves need the position of rows that are not drawn, so a wrapped line cannot be one taller item.

No empty lines are added to align the sides. One position drives both columns: where one side has more rows, the other one waits.

## Consequences

- Alignment, curves, folds and checkboxes all count in rows, not in lines.
- Both sides must have the same width, so the split cannot be dragged.
- GPUI has no text selection or text field, so the ones in the diff are ours and are basic.
