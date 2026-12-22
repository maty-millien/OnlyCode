# 0007: Start the chat sidebar with sample data

- Status: Accepted
- Date: 2026-12-22

## Context

The window needs a list of conversations on the left, but the `agent` crate does not exist yet. We want to settle the layout first.

## Decision

The chat sidebar shows fixed titles, kept in `mock_chats.rs` in `ui`. Selecting a conversation only changes the highlighted row. "New chat", "Search", "Plugins" and "Settings" do nothing yet.

Both sidebars and the main area share the same panel, defined in `island.rs`. The window has a minimum size, so that both sidebars and the main area always fit.

## Consequences

- Release builds show the sample data until it is replaced.
- When `agent` provides conversations, `mock_chats.rs` is deleted and the sidebar reads them from there.
