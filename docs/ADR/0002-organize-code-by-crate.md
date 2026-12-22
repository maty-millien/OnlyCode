# 0002: Organize the code by crate

- Status: Accepted
- Date: 2026-12-22

## Context

OnlyCode will grow to cover an interface, AI agents, project files and a terminal. Without clear boundaries, these parts would end up depending on each other and on GPUI.

## Decision

Use a Cargo workspace with one crate per responsibility, under `crates/`. Create a crate only when there is code to put in it.

| Crate | Responsibility | State |
|---|---|---|
| `onlycode` | The binary. Starts the app and connects the other crates. | Exists |
| `ui` | Everything on screen: window, panels, chat, editor, diffs, file tree and terminal view. The only crate that depends on GPUI. | Exists |
| `project` | The open folder: files, unsaved edits, file watching, search and git. | Exists |
| `highlight` | Finding the keywords, strings and other parts to color in code. See ADR 0009. | Exists |
| `icons` | The icon packs, and finding the icon of a file. See ADR 0010. | Exists |
| `agent` | AI sessions: talking to agents, streaming their replies and asking for permissions. | Planned |
| `terminal` | Running shells and processes, and keeping their output. Drawing them belongs to `ui`. | Planned |

### Dependencies

- `onlycode` depends on `ui`.
- `ui` depends on `project`, `highlight`, `icons`, `agent` and `terminal`.
- `agent` can depend on `project` and `terminal`.
- `project`, `highlight`, `icons` and `terminal` depend on no other crate of ours.

### File edits

User edits and agent edits both go through `project`. An agent must never write over unsaved user changes, and diffs must always show the current state.

### Direction

1. `project`: open a folder, then edit and save a file.
2. `agent`: talk to an agent and review its changes as a diff.
3. `terminal`: run commands without leaving the window.

## Consequences

- `project`, `agent` and `terminal` can be tested without opening a window.
- Another interface, such as a command line, could reuse them.
- An agent that writes to disk by itself bypasses `project`, so we will have to detect and reconcile those changes.
- How `agent` connects to AI tools is not decided. It will have its own ADR.
- A part that grows too large, such as git or language servers, can become its own crate through a new ADR.
