# 0006: Read git status every two seconds

- Status: Accepted
- Date: 2026-12-22

## Context

The sidebar shows which files changed since the last commit. Files are often changed by agents or other programs, so the display must update without any action in OnlyCode. File watching does not exist yet.

## Decision

`project` reads the changes with `git status`. `ui` asks for them when a folder opens, then every two seconds, on a background thread.

- Optional git locks are turned off, so that reading the status never blocks a git command run by the user or an agent.
- A directory takes the most important status found inside it: conflicted, then modified, then added.
- A deleted file counts as a modification of its directory, because the file itself is no longer listed.
- The status is only shown by the color of the name, for files and for directories, open or closed. A letter or a dot next to it would repeat the same information.
- Untracked files are left out, as decided in 0005. A renamed file is shown as added.

## Consequences

- A change can take a little over two seconds to appear.
- Git runs regularly even when nothing changes. The next read only starts once the previous one is done.
- File watching can replace the timer later without changing how the status is read or shown.
