# 0004: Open the OnlyCode repository by default

- Status: Accepted
- Date: 2026-12-22

## Context

For now, OnlyCode is mostly used to work on OnlyCode itself. Choosing the same folder at every start is slow. The current directory is not reliable, because it depends on how the app was started.

## Decision

Without a folder argument, open the repository the app was built from. Its path is saved in the binary at build time. A folder argument still comes first.

## Consequences

- The default works from any directory.
- If the repository was moved, or the app was built on another machine, the folder does not exist. The app then starts with the "Open Folder" button.
- The build path is visible in the binary.
