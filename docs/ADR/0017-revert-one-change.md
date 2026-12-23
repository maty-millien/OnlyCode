# 0017: Revert one change

- Status: Accepted
- Date: 2026-12-23

## Context

While reviewing, the user wants to refuse one change of an agent. The file may be edited by that agent at the same moment.

## Decision

"Revert Change" in the right-click menu puts back the lines of the last commit for the change under the pointer. The shortcut does the same for the current change, which has a blue outline. There is no button in the diff: an arrow next to each checkbox was tried first, but it did not say what it does and was clicked by mistake. It writes the file on disk and never touches the index or the history of Git.

Before writing, the file and the commit are read again. If they are not what the diff shows, nothing is written. The other lines are kept byte for byte, and the restored lines take the line endings of the file.

No dialog asks for confirmation. The previous content is kept instead, and "Undo" or Cmd+Z puts it back, unless the file changed since.

A new file cannot be reverted, because reverting it would delete it. A deleted file can be restored.

The workspace runs the revert, not the diff, so that it can still be undone when another file is opened before it ends.

## Consequences

- An agent that writes between the check and our write can still lose its edit. The time between both is very short.
- Reverts can be undone until the app closes or another folder opens.
