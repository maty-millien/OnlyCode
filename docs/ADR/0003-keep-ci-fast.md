# 0003: Keep CI fast

- Status: Accepted
- Date: 2026-12-22

## Context

AI agents write code quickly, so waiting for CI can become the slowest part of development. The repository is public, so standard GitHub runners are free, but the number of jobs running at once is limited, especially on macOS.

We also have our own Linux runner, `onlycode-linux`. Each job gets a new virtual machine where the dependencies of `main` are already compiled.

## Decision

Only run checks on pull requests that are fast and useful.

| When | Checks | Runner |
|---|---|---|
| Pull request and `main` | Format, `cargo-machete`, `cargo-deny` | Linux |
| Pull request from this repository | Clippy, tests with coverage | `onlycode-linux` |
| Pull request from a fork, and `main` | Clippy, tests with coverage | macOS |
| Push to `main` | Release build, kept as an artifact | macOS |
| Every night, or by hand | Mutation tests | `onlycode-linux` |

- The two pull request jobs run in parallel.
- `main` is tested on macOS, the platform the app is made for.
- `onlycode-linux` refuses pull requests from forks, because they could run any code on our machine.
- On macOS, dependencies are cached. Only `main` writes the cache, and pull requests from forks read it.
- `onlycode-linux` needs no cache. CI must use the same build options as its compiled dependencies, or everything is compiled again.
- Mutation tests check four mutants at a time. Each worker compiles into its own folder, because sharing one would make them wait for each other. Six workers were slower.
- A new push to a pull request cancels its previous run.
- Tools are downloaded already compiled.
- Actions are pinned to a commit, because a tag can be changed later.

## Consequences

- An error that only happens on macOS is found after the merge, not on the pull request.
- When `onlycode-linux` is offline, pull requests from this repository and mutation tests wait for it.
- Windows builds are not checked.
- Changing `Cargo.lock` makes a run slower, because the changed dependencies are compiled again.
- Mutation tests can report a weak test up to a day after it was merged. Startup and purely visual code is excluded in `.cargo/mutants.toml`.
- The release build is not signed.
