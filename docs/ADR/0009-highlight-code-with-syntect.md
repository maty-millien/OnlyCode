# 0009: Highlight code with syntect

- Status: Accepted
- Date: 2026-12-22

## Context

Highlighting should cover as many languages and config files as possible, without writing a grammar for each one.

## Decision

Use `syntect` to read code and `two-face` for its grammars: more than 200 of them, inside the binary.

Tree-sitter is more precise, but each language needs its own dependency and its own color rules. It can be reconsidered when the app edits files.

The `highlight` crate names what each part of a line is, such as a keyword or a string, and `ui` picks the colors.

## Consequences

- `syntect` uses Oniguruma, a library written in C, so building needs a C compiler.
- Changing a line will require highlighting the lines after it again, once files can be edited.
