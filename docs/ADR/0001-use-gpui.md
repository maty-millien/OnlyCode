# 0001: Use GPUI for the interface

- Status: Accepted
- Date: 2026-12-22

## Context

OnlyCode combines an AI agent harness with a code editor, so that reviewing an agent's work and editing files happen in one window. The interface has to stay fast with large files, long conversations and streaming output.

We compared GPUI with Iced, Floem, Xilem and Slint.

## Decision

Use GPUI from its official repository, pinned to an exact version in the root `Cargo.toml`. We start with 0.3.0.

- GPUI is built for Zed, a code editor, which is close to what we are making.
- Iced would leave more of the editor for us to build.
- Floem has had no crates.io release since November 2024.
- Xilem is still young.
- Slint is aimed more at classic and embedded interfaces, and its licensing is more restrictive.

Enable the `runtime_shaders` feature so that building on macOS does not require the Metal Toolchain.

## Consequences

- GPUI is pre-1.0, so an upgrade can break our code. We upgrade on purpose, never automatically.
- Only the `ui` crate depends on GPUI, which limits what an upgrade can break.
- Shaders are compiled when the app starts instead of when it is built.
