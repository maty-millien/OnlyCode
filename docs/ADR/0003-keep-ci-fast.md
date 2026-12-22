# 0003: Keep CI fast

- Status: Accepted
- Date: 2026-12-22

## Context

AI agents write code quickly, so waiting for CI can become the slowest part of development. The repository is public, so standard GitHub runners are free, but the number of jobs running at once is limited, especially on macOS.

## Decision

Only run checks on pull requests that are fast and useful.

| When | Checks | Runner |
|---|---|---|
| Pull request and `main` | Format, `cargo-machete`, `cargo-deny` | Linux |
| Pull request and `main` | Clippy, tests with coverage | macOS |
| Push to `main` | Release build, kept as an artifact | macOS |
| Every night, or by hand | Mutation tests | macOS |

- The two pull request jobs run in parallel.
- Dependencies are cached. Only `main` writes the cache, and pull requests read it.
- A new push to a pull request cancels its previous run.
- Tools are downloaded already compiled.
- Actions are pinned to a commit, because a tag can be changed later.

## Consequences

- Linux and Windows builds are not checked.
- Changing `Cargo.lock` makes a run slower, because the changed dependencies are compiled again.
- Mutation tests can report a weak test up to a day after it was merged. Startup and purely visual code is excluded in `.cargo/mutants.toml`.
- The release build is not signed.
