# 0016: Lay out the diff in rows

- Status: Accepted
- Date: 2026-12-23

## Context

At 1440 pixels each side showed 43 characters, and 29% of our Rust lines are longer. Unchanged code filled most of the view.

## Decision

**Rows.** Each side is a list of rows of the same height. A row shows a line, a part of a long line, or a fold. `uniform_list` needs one height for all items, and the curves need the position of rows that are not drawn, so a wrapped line cannot be one taller item. Alignment, curves and checkboxes count in rows. Rows are computed again only when the width, the text size, the folds or the file change.

**Long lines.** They wrap by default, because this view is for reading. The next rows are indented by two more columns. An unchanged line takes the same number of rows on both sides. Without wrapping, both sides scroll sideways together.

**Folds.** Unchanged code is hidden, except four lines around each change. A click shows 20 more lines and Alt+click shows all. Folds are remembered by the changes around them, so that a refresh keeps them.

**Room.** The chats are hidden while the list of changes is shown. Cmd+B shows them. New and deleted files take one column.

**Keeping the place.** When rows change, the visible current change stays at the same height. Without one, the line a third of the way down does.

**Selection and search.** GPUI has no text selection, so both are ours. Copying reads the original lines, because tabs are shown as spaces. Selected text, matches and changed words never overlap when drawn, because GPUI does not define which background wins. Unchanged lines are searched once, on the right side.

## Consequences

- Both sides must have the same width, so the split cannot be dragged.
- The search field accepts simple typing and pasting. It has no cursor movement and no dead keys or input methods.
- Text size, folds and wrapping are forgotten when the app closes.
