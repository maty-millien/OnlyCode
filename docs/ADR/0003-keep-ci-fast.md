# 0003: Keep CI fast

- Status: Accepted
- Date: 2026-12-22

## Context

AI agents write code quickly, so waiting for CI can become the slowest part of development. Standard GitHub runners are free for a public repository, but macOS runners are scarce, and jobs can wait more than ten minutes to start.

We also have our own Linux runner, `onlycode-linux`, where the dependencies of `main` are already compiled.

## Decision

Pull requests only run checks that are fast and useful. Slow checks run every night.

| When | Checks | Runner |
|---|---|---|
| Pull request and `main` | Format, `cargo-machete`, `cargo-deny` | Linux |
| Pull request from this repository, and `main` | Clippy, tests with coverage | `onlycode-linux` |
| Pull request from a fork | Clippy, tests with coverage | macOS |
| Push to `main` | Release build, kept as an artifact | macOS |
| Every night, or by hand | Clippy, tests with coverage | macOS |
| Every night, or by hand | Mutation tests | `onlycode-linux` |

- `onlycode-linux` refuses pull requests from forks, because they could run any code on our machine.
- CI on `onlycode-linux` must use the same build options as its compiled dependencies, or everything is compiled again.

## Consequences

- An error that only happens on macOS, or a weak test, can be found up to a day after the merge.
- When `onlycode-linux` is offline, pull requests from this repository wait for it.
- Windows builds are not checked.
