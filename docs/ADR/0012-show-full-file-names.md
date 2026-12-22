# 0012: Show full file names

- Status: Accepted
- Date: 2026-12-22

## Context

Long names are cut in the file list. Files that start with the same words, such as a date, can become impossible to tell apart. No way of cutting them leaves enough room for a name that needs twice the width of the sidebar.

## Decision

Names are still cut at the end. Cutting in the middle was tested: with GPUI, it keeps the date and the extension but loses the subject.

Two ways show the whole name:

- **Hover.** After 500 ms on a cut name, the full name appears on the same line. The sidebar is on the right edge of the window, so the name extends to the left, over the main area. The next cut name appears at once if the previous one was hidden less than 200 ms ago. The name stays while the pointer is on it, as asked by WCAG 1.4.13. Escape hides it, and so does scrolling or clicking. Scrolling also restarts the delay, so names do not flash as rows pass under the pointer.
- **Double-click on the edge of the sidebar.** Its width changes to fit the longest visible name, within the usual limits.

There is no animation, because the name appears many times a day.

GPUI tooltips were not used, because they always appear next to the pointer instead of on the line.

The width of a name is the sum of the widths of its characters. This is how GPUI decides where to cut, so both always agree.

## Consequences

- The full name covers the icon of its row.
- It is only available with a mouse, until the list can be used with the keyboard.
- `fitting_width` in `entry_list.rs` must follow any change to the layout of a row.
