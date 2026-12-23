# 0005: Read git with its command

- Status: Accepted
- Date: 2026-12-22

## Context

The app shows the tracked files, what changed since the last commit, and the committed version of a file. Agents and other programs change files at any time, and file watching does not exist yet.

## Decision

`project` runs the `git` command instead of using a library. It needs no new dependency and follows the user's git setup, including filters and line endings.

`ui` asks for the changes every two seconds, in the background. Optional git locks are turned off, so that reading never blocks a git command run by the user or an agent.

The list of files only shows tracked files, because build output makes it hard to read. Outside a repository, every file is shown.

## Consequences

- A change can take a little over two seconds to appear, and git runs even when nothing changes.
- File watching can replace the timer later without changing how git is read.
- A new file stays out of the list of files until `git add`. The list of changes does show it.
