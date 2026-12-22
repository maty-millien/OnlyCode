# 0011: Animate folders in the file list

- Status: Accepted
- Date: 2026-12-22

## Context

When a folder opened or closed, the rows below it jumped to their new place at once. It was hard to see where the new rows came from. Folders are opened many times a day, so an animation must be short and must never make the user wait.

## Decision

The rows inside the folder unroll from under it and push the following rows down. They fade in and the chevron turns at the same time. A single value, the number of visible rows, drives everything.

- Opening takes 200 ms and closing 150 ms, with a strong ease-out: the movement starts at once.
- A second click on the folder reverses the animation from its current position. A click on another row ends it and is handled normally.
- Only the distance that fits in the window is animated, so a large folder does not move faster than a small one.
- When the list is scrolled to the end, the scroll position follows the content while a folder closes.
- If macOS asks for reduced motion, folders open and close at once. The setting is read when the app starts.

The file list stays a `uniform_list`, which only draws visible rows. `reveal.rs` tells which row goes in each slot of the list and by how much it is shifted. It knows nothing about drawing, so it is tested without a window.

A closing folder stays open in `project` until the animation ends. The indexes of the rows therefore always match the entries of the project.

## Consequences

- All rows must have the same fixed height, `ROW_HEIGHT`.
- Only one folder is animated at a time.
- The window is drawn again on each frame of the animation, and only then.
- Reduced motion is only detected on macOS.
