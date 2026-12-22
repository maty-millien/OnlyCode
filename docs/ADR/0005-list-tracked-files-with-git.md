# 0005: List tracked files with the git command

- Status: Accepted
- Date: 2026-12-22

## Context

In a git repository, the sidebar must only show tracked files. Build output and other untracked files make it hard to read.

## Decision

Each time `project` reads a directory, it runs `git ls-files` there and keeps only the names git returns. If the command fails, because the folder is not in a repository or git is not installed, every file is shown.

We use the git command instead of a library. It needs no new dependency and follows the user's git setup.

Asking again for each directory avoids keeping a list that can go out of date. It also works inside submodules and linked directories.

## Consequences

- A new file stays hidden until `git add`.
- Directories already on screen are not refreshed. Closing and opening one, or opening the folder again, updates it.
- A repository with no tracked files shows an empty sidebar.
- Opening a directory starts a short git process.
